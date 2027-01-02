// Built in place of quickjs.c: no public call takes eval away once the approved script is compiled.
#include "quickjs.c"

void seal(JSContext *ctx);

void seal(JSContext *ctx)
{
    ctx->eval_internal = NULL;
}
