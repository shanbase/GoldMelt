/*
 * Gold managed-memory runtime.
 *
 * Melt gives every heap value (str and the four array types) a single owner.
 * Ownership moves on assignment, calls, and returns; the compiler nulls the
 * source slot so each object is freed exactly once through __gold_drop.
 *
 * Heap strings carry a 16-byte header whose first word is GOLD_STR_MAGIC so
 * __gold_drop can tell them apart from string literals, which are static LLVM
 * constants padded with sixteen zero bytes and are never freed.
 *
 * Array objects keep the layout [i64 count][ptr data][elements]; the data
 * pointer always refers to payload + 16 inside the same malloc block, so the
 * whole array is released with a single free.
 */

#include <stdint.h>
#include <stdlib.h>
#include <string.h>

/* Must match STR_MAGIC in codegen.rs. */
#define GOLD_STR_MAGIC INT64_C(0x474F4C444D454C54)

#define GOLD_KIND_STRING 1
#define GOLD_KIND_ARRAY_I64 2
#define GOLD_KIND_ARRAY_F64 3
#define GOLD_KIND_ARRAY_BOOL 4
#define GOLD_KIND_ARRAY_STR 5

static int gold_is_heap_string(const char *text) {
    return *(const int64_t *)(text - 16) == GOLD_STR_MAGIC;
}

void __gold_drop(void *value, int64_t kind) {
    if (!value) {
        return;
    }
    if (kind == GOLD_KIND_STRING) {
        if (gold_is_heap_string((const char *)value)) {
            free((char *)value - 16);
        }
        return;
    }
    if (kind == GOLD_KIND_ARRAY_STR) {
        /* [str] arrays own their element strings; release them first. */
        int64_t count = *(int64_t *)value;
        void **elements = (void **)((char *)value + 16);
        for (int64_t index = 0; index < count; index++) {
            __gold_drop(elements[index], GOLD_KIND_STRING);
        }
    }
    free(value);
}

/*
 * Allocate a managed string buffer. Returns a pointer to the character data;
 * the sixteen bytes before it hold the magic tag checked by __gold_drop.
 * `size` includes room for the terminating NUL.
 */
void *__gold_str_alloc(int64_t size) {
    char *base = (char *)malloc((size_t)size + 16);
    if (!base) {
        abort();
    }
    *(int64_t *)base = GOLD_STR_MAGIC;
    return base + 16;
}

/*
 * Allocate a managed array with `count` elements. `element_size` is the
 * stride in bytes (8 for i64/f64/str, 1 for bool) and `fill_strings` asks
 * for [str] arrays whose elements start as pointers to a shared empty
 * literal, which __gold_drop knows not to free. Scalar elements are zeroed.
 * Returns the usual array header: [i64 count][ptr data][elements].
 */
void *__gold_array_new(int64_t count, int64_t element_size, int64_t fill_strings) {
    if (count < 0) {
        abort();
    }
    char *base = (char *)malloc(16 + (size_t)count * (size_t)element_size);
    if (!base) {
        abort();
    }
    *(int64_t *)base = count;
    void *data = base + 16;
    *(void **)(base + 8) = data;
    if (fill_strings) {
        /* Sixteen zero bytes precede the text so the empty literal is never
         * mistaken for a heap string by gold_is_heap_string. */
        static const unsigned char empty[32] = {0};
        for (int64_t index = 0; index < count; index++) {
            ((void **)data)[index] = (void *)(empty + 16);
        }
    } else {
        memset(data, 0, (size_t)count * (size_t)element_size);
    }
    return base;
}

/*
 * Deep-copy a managed value. Scalars never reach this function; callers
 * return them unchanged. Arrays copy their header and elements, fixing the
 * interior data pointer, and [str] arrays clone each element recursively.
 */
void *__gold_clone(void *value, int64_t kind) {
    if (kind == GOLD_KIND_STRING) {
        int64_t length = (int64_t)strlen((const char *)value) + 1;
        char *copy = (char *)__gold_str_alloc(length);
        memcpy(copy, value, (size_t)length);
        return copy;
    }

    int64_t count = *(int64_t *)value;
    int64_t element_size = kind == GOLD_KIND_ARRAY_BOOL ? 1 : 8;
    char *copy = (char *)malloc(16 + (size_t)count * (size_t)element_size);
    if (!copy) {
        abort();
    }
    memcpy(copy, value, 16);
    *(void **)(copy + 8) = copy + 16;
    void *source_data = *(void **)((char *)value + 8);
    memcpy(copy + 16, source_data, (size_t)count * (size_t)element_size);
    if (kind == GOLD_KIND_ARRAY_STR) {
        void **elements = (void **)(copy + 16);
        for (int64_t index = 0; index < count; index++) {
            elements[index] = __gold_clone(elements[index], GOLD_KIND_STRING);
        }
    }
    return copy;
}

/*
 * Concatenate two arrays into a new managed array. Scalar payloads are
 * copied bytewise; [str] elements are cloned so the result owns its own
 * strings and the sources can be dropped independently.
 */
void *__gold_array_concat(void *left, void *right, int64_t element_size, int64_t fill_strings) {
    int64_t left_count = *(int64_t *)left;
    int64_t right_count = *(int64_t *)right;
    void *combined = __gold_array_new(left_count + right_count, element_size, 0);
    char *destination = *(void **)((char *)combined + 8);
    memcpy(destination, *(void **)((char *)left + 8),
           (size_t)left_count * (size_t)element_size);
    memcpy(destination + (size_t)left_count * (size_t)element_size,
           *(void **)((char *)right + 8), (size_t)right_count * (size_t)element_size);
    if (fill_strings) {
        void **elements = (void **)destination;
        for (int64_t index = 0; index < left_count + right_count; index++) {
            elements[index] = __gold_clone(elements[index], GOLD_KIND_STRING);
        }
    }
    return combined;
}

/* Elementwise array equality. kind: 0 i64, 1 f64, 2 bool, 3 str. */
int64_t __gold_array_eq(void *left, void *right, int64_t kind) {
    int64_t left_count = *(int64_t *)left;
    int64_t right_count = *(int64_t *)right;
    if (left_count != right_count) {
        return 0;
    }
    void *left_data = *(void **)((char *)left + 8);
    void *right_data = *(void **)((char *)right + 8);
    if (kind == 0) {
        return memcmp(left_data, right_data, (size_t)left_count * sizeof(int64_t)) == 0;
    }
    if (kind == 2) {
        return memcmp(left_data, right_data, (size_t)left_count) == 0;
    }
    if (kind == 1) {
        double *a = (double *)left_data;
        double *b = (double *)right_data;
        for (int64_t index = 0; index < left_count; index++) {
            if (a[index] != b[index]) {
                return 0;
            }
        }
        return 1;
    }
    void **a = (void **)left_data;
    void **b = (void **)right_data;
    for (int64_t index = 0; index < left_count; index++) {
        if (strcmp((const char *)a[index], (const char *)b[index]) != 0) {
            return 0;
        }
    }
    return 1;
}

/* Linear membership test. kind: 0 i64, 1 f64 (needle passed as its bit
 * pattern), 2 bool, 3 str (needle passed as a char*). */
int64_t __gold_array_contains(void *array, int64_t needle, int64_t kind) {
    int64_t count = *(int64_t *)array;
    void *data = *(void **)((char *)array + 8);
    if (kind == 0) {
        int64_t *elements = (int64_t *)data;
        for (int64_t index = 0; index < count; index++) {
            if (elements[index] == needle) {
                return 1;
            }
        }
        return 0;
    }
    if (kind == 1) {
        double want;
        memcpy(&want, &needle, sizeof(want));
        double *elements = (double *)data;
        for (int64_t index = 0; index < count; index++) {
            if (elements[index] == want) {
                return 1;
            }
        }
        return 0;
    }
    if (kind == 2) {
        unsigned char *elements = (unsigned char *)data;
        for (int64_t index = 0; index < count; index++) {
            if ((int64_t)elements[index] == needle) {
                return 1;
            }
        }
        return 0;
    }
    void **elements = (void **)data;
    for (int64_t index = 0; index < count; index++) {
        if (strcmp((const char *)elements[index], (const char *)(intptr_t)needle) == 0) {
            return 1;
        }
    }
    return 0;
}

/* Append one element (passed as an i64 bit pattern / pointer) to a copy
 * of the array; [str] elements are cloned so both arrays stay valid. */
void *__gold_array_push(void *array, int64_t bits, int64_t element_size, int64_t fill_strings) {
    int64_t count = *(int64_t *)array;
    void *combined = __gold_array_new(count + 1, element_size, 0);
    char *destination = *(void **)((char *)combined + 8);
    memcpy(destination, *(void **)((char *)array + 8), (size_t)count * (size_t)element_size);
    memcpy(destination + (size_t)count * (size_t)element_size, &bits, (size_t)element_size);
    if (fill_strings) {
        void **elements = (void **)destination;
        for (int64_t index = 0; index < count + 1; index++) {
            elements[index] = __gold_clone(elements[index], GOLD_KIND_STRING);
        }
    }
    return combined;
}

/* A copy of the array without its last element (empty stays empty);
 * [str] elements are cloned. */
void *__gold_array_pop(void *array, int64_t element_size, int64_t fill_strings) {
    int64_t count = *(int64_t *)array;
    int64_t kept = count > 0 ? count - 1 : 0;
    void *result = __gold_array_new(kept, element_size, 0);
    if (kept > 0) {
        char *destination = *(void **)((char *)result + 8);
        memcpy(destination, *(void **)((char *)array + 8), (size_t)kept * (size_t)element_size);
        if (fill_strings) {
            void **elements = (void **)destination;
            for (int64_t index = 0; index < kept; index++) {
                elements[index] = __gold_clone(elements[index], GOLD_KIND_STRING);
            }
        }
    }
    return result;
}
