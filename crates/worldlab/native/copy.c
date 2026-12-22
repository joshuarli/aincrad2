/* memcpy and memmove for the static x86-64 build, in place of musl's.
 *
 * musl copies every length with `rep movsq` between two loops of single bytes. Encoding and
 * decoding a world copies a few bytes at a time, and a `rep` start alone costs more than such
 * a copy: it was a tenth of a simulated day's time and two fifths of restoring a checkpoint.
 *
 * Both names are one function. It reads everything it is about to overwrite before it writes
 * it, so overlap is safe in either direction. musl's memmove calls into its memcpy, so both
 * have to be defined here or neither.
 */
#include <immintrin.h>
#include <stddef.h>
#include <stdint.h>

typedef uint16_t __attribute__((may_alias, aligned(1))) u16;
typedef uint32_t __attribute__((may_alias, aligned(1))) u32;
typedef uint64_t __attribute__((may_alias, aligned(1))) u64;

static inline __m256i load(const unsigned char *at) { return _mm256_loadu_si256((const __m256i *)at); }
static inline void store(unsigned char *at, __m256i value) { _mm256_storeu_si256((__m256i *)at, value); }

/* The block of `BLOCK` bytes at one end is read before the loop and written after it. */
#define BLOCK 128
#define READ(name, at) \
    __m256i name##0 = load(at), name##1 = load((at) + 32), name##2 = load((at) + 64), name##3 = load((at) + 96)
#define WRITE(name, at) \
    (store(at, name##0), store((at) + 32, name##1), store((at) + 64, name##2), store((at) + 96, name##3))

static void copy_long(unsigned char *to, const unsigned char *from, size_t count) {
    if ((uintptr_t)to - (uintptr_t)from >= count) {
        /* The target does not start inside the source: front to back. */
        READ(end, from + count - BLOCK);
        for (size_t at = 0; at < count - BLOCK; at += BLOCK) {
            READ(block, from + at);
            WRITE(block, to + at);
        }
        WRITE(end, to + count - BLOCK);
    } else {
        READ(start, from);
        for (size_t left = count; left > BLOCK; left -= BLOCK) {
            READ(block, from + left - BLOCK);
            WRITE(block, to + left - BLOCK);
        }
        WRITE(start, to);
    }
}

void *memmove(void *target, const void *source, size_t count) {
    unsigned char *to = target;
    const unsigned char *from = source;
    if (count <= 16) {
        if (count >= 8) {
            uint64_t start = *(const u64 *)from, end = *(const u64 *)(from + count - 8);
            *(u64 *)to = start;
            *(u64 *)(to + count - 8) = end;
        } else if (count >= 4) {
            uint32_t start = *(const u32 *)from, end = *(const u32 *)(from + count - 4);
            *(u32 *)to = start;
            *(u32 *)(to + count - 4) = end;
        } else if (count >= 2) {
            uint16_t start = *(const u16 *)from, end = *(const u16 *)(from + count - 2);
            *(u16 *)to = start;
            *(u16 *)(to + count - 2) = end;
        } else if (count) {
            *to = *from;
        }
    } else if (count <= 32) {
        __m128i start = _mm_loadu_si128((const __m128i *)from);
        __m128i end = _mm_loadu_si128((const __m128i *)(from + count - 16));
        _mm_storeu_si128((__m128i *)to, start);
        _mm_storeu_si128((__m128i *)(to + count - 16), end);
    } else if (count <= 64) {
        __m256i start = load(from), end = load(from + count - 32);
        store(to, start);
        store(to + count - 32, end);
    } else if (count <= BLOCK) {
        __m256i start = load(from), second = load(from + 32);
        __m256i third = load(from + count - 64), end = load(from + count - 32);
        store(to, start);
        store(to + 32, second);
        store(to + count - 64, third);
        store(to + count - 32, end);
    } else {
        copy_long(to, from, count);
    }
    return target;
}

void *memcpy(void *restrict target, const void *restrict source, size_t count) __attribute__((alias("memmove")));
