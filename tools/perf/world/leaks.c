// leaks.so: blocks that glibc's malloc gave within a time window and nobody freed by its end, by who asked. LEAKS="<from s> <to s> <file>", in the process whose command line has " pick ".
#define _GNU_SOURCE
#include <dlfcn.h>
#include <execinfo.h>
#include <pthread.h>
#include <stdatomic.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <time.h>
#include <unistd.h>
extern void *__libc_malloc(size_t), *__libc_calloc(size_t, size_t), *__libc_realloc(void *, size_t), *__libc_memalign(size_t, size_t);
extern void __libc_free(void *);
#define SLOTS (1 << 20)
#define DEEP 14
struct block { void *at; size_t size; void *by[DEEP]; };
static struct block *table;
static atomic_flag lock = ATOMIC_FLAG_INIT;
static atomic_int on;
static __thread int busy;
static void take(void) { while (atomic_flag_test_and_set_explicit(&lock, memory_order_acquire)) ; }
static void give(void) { atomic_flag_clear_explicit(&lock, memory_order_release); }
static size_t place(void *at) { return ((uintptr_t)at >> 4) * 0x9E3779B97F4A7C15ull >> 44; }
static void add(void *at, size_t size) {
    if (!at || busy || atomic_load(&on) != 1) return;
    busy = 1;
    void *by[DEEP + 2] = {0};
    backtrace(by, DEEP + 2);
    take();
    for (size_t i = place(at), n = 0; n < 64; n++, i = (i + 1) % SLOTS)
        if (!table[i].at) { table[i].at = at; table[i].size = size; memcpy(table[i].by, by + 2, sizeof table[i].by); break; }
    give();
    busy = 0;
}
static void drop(void *at) {
    if (!at || !table || !atomic_load(&on)) return;
    take();
    for (size_t i = place(at), n = 0; n < 64; n++, i = (i + 1) % SLOTS)
        if (table[i].at == at) { table[i].at = 0; break; }
    give();
}
void *malloc(size_t n) { void *at = __libc_malloc(n); add(at, n); return at; }
void *calloc(size_t a, size_t b) { void *at = __libc_calloc(a, b); add(at, a * b); return at; }
void *realloc(void *was, size_t n) { drop(was); void *at = __libc_realloc(was, n); add(at, n); return at; }
void *memalign(size_t a, size_t n) { void *at = __libc_memalign(a, n); add(at, n); return at; }
void *aligned_alloc(size_t a, size_t n) { return memalign(a, n); }
int posix_memalign(void **to, size_t a, size_t n) { *to = memalign(a, n); return *to ? 0 : 12; }
void free(void *at) { drop(at); __libc_free(at); }
static int by_stack(const void *a, const void *b) { return memcmp(((struct block *)a)->by, ((struct block *)b)->by, sizeof(void *) * DEEP); }
struct sum { size_t bytes, count; struct block *of; };
static int by_bytes(const void *a, const void *b) { size_t x = ((struct sum *)a)->bytes, y = ((struct sum *)b)->bytes; return x < y ? 1 : -(x > y); }
static void *watch(void *text) {
    busy = 1;
    int from, to; char file[400];
    sscanf(text, "%d %d %399s", &from, &to, file);
    sleep(from); atomic_store(&on, 1); sleep(to - from); atomic_store(&on, 2); sleep(3);
    take();
    struct block *kept = __libc_malloc(SLOTS * sizeof *kept); size_t n = 0;
    for (size_t i = 0; i < SLOTS; i++) if (table[i].at) kept[n++] = table[i];
    atomic_store(&on, 0);
    give();
    qsort(kept, n, sizeof *kept, by_stack);
    struct sum *sums = __libc_calloc(n + 1, sizeof *sums); size_t m = 0, all = 0;
    for (size_t i = 0; i < n; i++) {
        if (!i || by_stack(&kept[i], &kept[i - 1])) sums[m++].of = &kept[i];
        sums[m - 1].bytes += kept[i].size; sums[m - 1].count++; all += kept[i].size;
    }
    qsort(sums, m, sizeof *sums, by_bytes);
    FILE *out = fopen(file, "w");
    fprintf(out, "%zu bytes in %zu blocks kept, of %d s\n", all, n, to - from);
    for (size_t i = 0; i < m && i < 12; i++) {
        fprintf(out, "%zu bytes in %zu blocks:\n", sums[i].bytes, sums[i].count);
        for (int d = 0; d < DEEP && sums[i].of->by[d]; d++) {
            Dl_info info = {0}; void *at = sums[i].of->by[d];
            if (dladdr(at, &info) && info.dli_fname) fprintf(out, "    %s+%lx %s\n", strrchr(info.dli_fname, '/') ? strrchr(info.dli_fname, '/') + 1 : info.dli_fname, (long)((char *)at - (char *)info.dli_fbase), info.dli_sname ? info.dli_sname : "");
            else fprintf(out, "    %p\n", at);
        }
    }
    fclose(out);
    return 0;
}
__attribute__((constructor)) static void start(void) {
    const char *text = getenv("LEAKS"); char line[4096] = {0};
    FILE *f = fopen("/proc/self/cmdline", "r");
    if (!text || !f) return;
    size_t n = fread(line, 1, sizeof line - 1, f); fclose(f);
    int game = 0, stress = 0;
    for (char *p = line; p < line + n; p += strlen(p) + 1) { game |= !strcmp(p, "pick"); stress |= !strcmp(p, "stress"); }
    if (!game || stress) return;
    table = __libc_calloc(SLOTS, sizeof *table);
    void *warm[2]; backtrace(warm, 2);
    pthread_t thread; pthread_create(&thread, 0, watch, (void *)text);
}
