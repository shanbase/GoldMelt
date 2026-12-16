/*
 * Gold platform runtime: file I/O, randomness, and string helpers.
 * These functions back the read_file/write_file/substr builtins and the
 * __gold_rand_* intrinsics. Strings returned here are managed heap strings
 * produced by __gold_str_alloc; the compiler drops them like any other.
 */

#ifdef _WIN32
#define _CRT_SECURE_NO_WARNINGS
#endif

#include <math.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

void *__gold_str_alloc(int64_t size);
void *__gold_array_new(int64_t count, int64_t element_size, int64_t fill_strings);

/* Read an entire file into a managed string. Missing or unreadable files
 * produce an empty string rather than trapping, so programs can check the
 * result with len(). The buffer must be NUL-terminated: __gold_str_alloc
 * does not write one. */
static void *__gold_empty_string(void) {
    char *empty = (char *)__gold_str_alloc(1);
    empty[0] = '\0';
    return empty;
}

void *__gold_read_file(const char *path) {
    FILE *file = fopen(path, "rb");
    if (!file) {
        return __gold_empty_string();
    }
    if (fseek(file, 0, SEEK_END) != 0) {
        fclose(file);
        return __gold_empty_string();
    }
    long length = ftell(file);
    if (length < 0 || fseek(file, 0, SEEK_SET) != 0) {
        fclose(file);
        return __gold_empty_string();
    }
    char *text = (char *)__gold_str_alloc(length + 1);
    size_t got = fread(text, 1, (size_t)length, file);
    fclose(file);
    text[got] = '\0';
    return text;
}

/* Write a string to a file, truncating any existing content. Returns 1 on
 * success and 0 when the file cannot be opened or written. */
int64_t __gold_write_file(const char *path, const char *content) {
    FILE *file = fopen(path, "wb");
    if (!file) {
        return 0;
    }
    size_t length = strlen(content);
    int ok = fwrite(content, 1, length, file) == length;
    if (fclose(file) != 0) {
        ok = 0;
    }
    return ok ? 1 : 0;
}

/* xorshift64* generator. Deterministic until __gold_rand_seed is called. */
static uint64_t gold_rng_state = UINT64_C(0x9E3779B97F4A7C15);

uint64_t __gold_rand_next(void) {
    uint64_t x = gold_rng_state;
    x ^= x >> 12;
    x ^= x << 25;
    x ^= x >> 27;
    gold_rng_state = x;
    return x * UINT64_C(2685821657736338717);
}

void __gold_rand_seed(int64_t seed) {
    gold_rng_state = (uint64_t)seed * UINT64_C(2685821657736338717) + UINT64_C(1);
    if (gold_rng_state == 0) {
        gold_rng_state = UINT64_C(0x9E3779B97F4A7C15);
    }
}

/* Random f64 in [0, 1) with 53 bits of precision. */
double __gold_rand_f64(void) {
    return (double)(__gold_rand_next() >> 11) * (1.0 / 9007199254740992.0);
}

/* Random i64 in [0, bound); returns 0 for non-positive bounds. */
int64_t __gold_rand_i64(int64_t bound) {
    if (bound <= 0) {
        return 0;
    }
    return (int64_t)(__gold_rand_next() % (uint64_t)bound);
}

/* Append a string to a file, creating it when missing. Returns 1 on
 * success and 0 on failure. */
int64_t __gold_append_file(const char *path, const char *content) {
    FILE *file = fopen(path, "ab");
    if (!file) {
        return 0;
    }
    size_t length = strlen(content);
    int ok = fwrite(content, 1, length, file) == length;
    if (fclose(file) != 0) {
        ok = 0;
    }
    return ok ? 1 : 0;
}

/* Saturating float-to-int conversion backing to_i64: float-to-int casts
 * are undefined/poison out of range in C and LLVM (fptosi), so NaN maps
 * to 0 and out-of-range values clamp to the i64 bounds. In-range values
 * truncate toward zero exactly as fptosi did. */
int64_t __gold_f64_to_i64(double value) {
    if (value != value) return 0;
    if (value >= 9223372036854775808.0) return INT64_MAX;
    if (value <= -9223372036854775808.0) return INT64_MIN;
    return (int64_t)value;
}

/* Convert a Unicode code point to a UTF-8 encoded managed string.
 * Negative values produce the replacement character. */
void *__gold_chr(int64_t code) {
    char *text = (char *)__gold_str_alloc(5);
    uint32_t c = code < 0 ? 0xFFFDu : (uint32_t)code;
    if (c > 0x10FFFFu) {
        c = 0xFFFDu;
    }
    if (c >= 0xD800u && c <= 0xDFFFu) {
        /* Surrogate code points are not valid Unicode scalar values and
         * must not be encoded as UTF-8 (Gold strings are assumed valid
         * UTF-8 by native packages). */
        c = 0xFFFDu;
    }
    if (c < 0x80) {
        text[0] = (char)c;
        text[1] = '\0';
    } else if (c < 0x800) {
        text[0] = (char)(0xC0 | (c >> 6));
        text[1] = (char)(0x80 | (c & 0x3F));
        text[2] = '\0';
    } else if (c < 0x10000) {
        text[0] = (char)(0xE0 | (c >> 12));
        text[1] = (char)(0x80 | ((c >> 6) & 0x3F));
        text[2] = (char)(0x80 | (c & 0x3F));
        text[3] = '\0';
    } else {
        text[0] = (char)(0xF0 | (c >> 18));
        text[1] = (char)(0x80 | ((c >> 12) & 0x3F));
        text[2] = (char)(0x80 | ((c >> 6) & 0x3F));
        text[3] = (char)(0x80 | (c & 0x3F));
        text[4] = '\0';
    }
    return text;
}

/* Natural exponential and hyperbolic tangent for neural-network code. */
double __gold_exp(double value) {
    return exp(value);
}

double __gold_tanh(double value) {
    return tanh(value);
}

/* Math builtins: thin wrappers over libm so Gold programs get the full
 * C math library without dropping to FFI. */
double __gold_sqrt(double value) {
    return sqrt(value);
}

double __gold_sin(double value) {
    return sin(value);
}

double __gold_cos(double value) {
    return cos(value);
}

double __gold_tan(double value) {
    return tan(value);
}

double __gold_asin(double value) {
    return asin(value);
}

double __gold_acos(double value) {
    return acos(value);
}

double __gold_atan(double value) {
    return atan(value);
}

double __gold_atan2(double y, double x) {
    return atan2(y, x);
}

double __gold_ln(double value) {
    return log(value);
}

double __gold_log2(double value) {
    return log2(value);
}

double __gold_log10(double value) {
    return log10(value);
}

double __gold_floor(double value) {
    return floor(value);
}

double __gold_ceil(double value) {
    return ceil(value);
}

double __gold_round(double value) {
    return round(value);
}

double __gold_trunc(double value) {
    return trunc(value);
}

double __gold_fabs(double value) {
    return fabs(value);
}

double __gold_pow(double base, double exponent) {
    return pow(base, exponent);
}

double __gold_fmod(double left, double right) {
    return fmod(left, right);
}

double __gold_sigmoid(double value) {
    return 1.0 / (1.0 + exp(-value));
}

/* Write a managed [f64] array as [i64 count][raw little-endian doubles].
 * Used by write_f64s for model checkpoints such as model.gai. */
int64_t __gold_write_f64s(const char *path, void *array) {
    FILE *file = fopen(path, "wb");
    if (!file) {
        return 0;
    }
    int64_t count = *(int64_t *)array;
    double *data = *(double **)((char *)array + 8);
    int ok = fwrite(&count, sizeof(count), 1, file) == 1
        && fwrite(data, sizeof(double), (size_t)count, file) == (size_t)count;
    if (fclose(file) != 0) {
        ok = 0;
    }
    return ok ? 1 : 0;
}

/* Read a file produced by __gold_write_f64s back into a managed [f64].
 * Missing or truncated files yield a shorter (possibly empty) array. */
void *__gold_read_f64s(const char *path) {
    FILE *file = fopen(path, "rb");
    if (!file) {
        return __gold_array_new(0, 8, 0);
    }
    int64_t count = 0;
    if (fread(&count, sizeof(count), 1, file) != 1 || count < 0 || count > (int64_t)1 << 31) {
        fclose(file);
        return __gold_array_new(0, 8, 0);
    }
    void *array = __gold_array_new(count, 8, 0);
    double *data = *(double **)((char *)array + 8);
    size_t got = fread(data, sizeof(double), (size_t)count, file);
    fclose(file);
    if (got < (size_t)count) {
        memset((char *)data + got * sizeof(double), 0,
               (size_t)(count - (int64_t)got) * sizeof(double));
    }
    return array;
}

/* Read one line from stdin, stripping the trailing newline. Returns an
 * empty string on EOF so callers can exit their input loop. */
int __gold_argc = 0;
char **__gold_argv = 0;

int64_t __gold_arg_count(void) {
    return __gold_argc;
}

void *__gold_arg_at(int64_t index) {
    if (index < 0 || index >= __gold_argc || __gold_argv == 0 ||
        __gold_argv[index] == 0) {
        return __gold_empty_string();
    }
    const char *text = __gold_argv[index];
    size_t length = strlen(text);
    char *copy = (char *)__gold_str_alloc((int64_t)length + 1);
    memcpy(copy, text, length + 1);
    return copy;
}

void *__gold_read_line(void) {
    char buffer[8192];
    if (!fgets(buffer, sizeof(buffer), stdin)) {
        return __gold_empty_string();
    }
    size_t length = strlen(buffer);
    while (length > 0 && (buffer[length - 1] == '\n' || buffer[length - 1] == '\r')) {
        buffer[--length] = '\0';
    }
    char *text = (char *)__gold_str_alloc((int64_t)length + 1);
    memcpy(text, buffer, length + 1);
    return text;
}

/* Format an i64 as a managed decimal string. */
int64_t __gold_str_contains(const char *haystack, const char *needle) {
    return strstr(haystack, needle) != NULL ? 1 : 0;
}

void *__gold_bool_str(int64_t value) {
    const char *source = value ? "true" : "false";
    size_t length = strlen(source);
    char *copy = (char *)__gold_str_alloc((int64_t)length + 1);
    memcpy(copy, source, length + 1);
    return copy;
}

void *__gold_i64_str(int64_t value) {
    char buffer[32];
    int length = snprintf(buffer, sizeof(buffer), "%lld", (long long)value);
    char *text = (char *)__gold_str_alloc((int64_t)length + 1);
    memcpy(text, buffer, (size_t)length + 1);
    return text;
}

/* Format an f64 like Gold's print output (%g) as a managed string. */
void *__gold_f64_str(double value) {
    char buffer[64];
    int length = snprintf(buffer, sizeof(buffer), "%g", value);
    char *text = (char *)__gold_str_alloc((int64_t)length + 1);
    memcpy(text, buffer, (size_t)length + 1);
    return text;
}

/* Copy `count` bytes starting at `start` into a new managed string.
 * Out-of-range positions are clamped so substr never traps. */
void *__gold_str_substr(const char *text, int64_t start, int64_t count) {
    int64_t length = (int64_t)strlen(text);
    if (start < 0) {
        start = 0;
    }
    if (start > length) {
        start = length;
    }
    if (count < 0 || count > length - start) {
        count = length - start;
    }
    char *copy = (char *)__gold_str_alloc(count + 1);
    memcpy(copy, text + start, (size_t)count);
    copy[count] = '\0';
    return copy;
}
