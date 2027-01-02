// What wasi-libc would import from WASI: defined here, so the module imports nothing but impulse.
#include <stdint.h>
#include <string.h>

#define WASI(name) __imported_wasi_snapshot_preview1_##name

enum { BADF = 8 };

int32_t WASI(random_get)(int32_t into, int32_t length)
{
    memset((void *)into, 0, length);
    return 0;
}

int32_t WASI(clock_time_get)(int32_t clock, int64_t precision, int32_t into)
{
    *(uint64_t *)into = 0;
    return 0;
}

int32_t WASI(fd_write)(int32_t file, int32_t parts, int32_t count, int32_t written)
{
    return BADF;
}

int32_t WASI(fd_seek)(int32_t file, int64_t offset, int32_t whence, int32_t position)
{
    return BADF;
}

int32_t WASI(fd_fdstat_get)(int32_t file, int32_t into)
{
    return BADF;
}

// Zig's own close reaches WASI past those names; its symbol is weak, so this one wins.
int close(int file)
{
    return 0;
}
