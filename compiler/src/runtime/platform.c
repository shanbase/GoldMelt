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

/* Read an entire file into a managed string. Missing or unreadable files
 * produce an empty string rather than trapping, so programs can check the
 * result with len(). */
void *__gold_read_file(const char *path) {
    FILE *file = fopen(path, "rb");
    if (!file) {
        return __gold_str_alloc(1);
    }
    if (fseek(file, 0, SEEK_END) != 0) {
        fclose(file);
        return __gold_str_alloc(1);
    }
    long length = ftell(file);
    if (length < 0 || fseek(file, 0, SEEK_SET) != 0) {
        fclose(file);
        return __gold_str_alloc(1);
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

/* Convert a Unicode code point to a UTF-8 encoded managed string.
 * Negative values produce the replacement character. */
void *__gold_chr(int64_t code) {
    char *text = (char *)__gold_str_alloc(5);
    uint32_t c = code < 0 ? 0xFFFDu : (uint32_t)code;
    if (c > 0x10FFFFu) {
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

/* Format an i64 as a managed decimal string. */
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
