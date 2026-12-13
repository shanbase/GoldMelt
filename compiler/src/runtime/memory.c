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
