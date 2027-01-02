#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdlib.h>
#include <string.h>

#include "quickjs.h"

#define EXPORT(name) __attribute__((export_name(name)))
#define IMPORT(name) __attribute__((import_module("impulse"), import_name(name)))

enum {
    API = 2,
    // The allocator rounds a block up to twice its size, and the host stops an instance at 64 MiB.
    HEAP = 28 << 20,
    // Far below the module's own stack (build.zsh), so deep recursion throws before that one runs out.
    STACK = 256 << 10,
    MESSAGE = 768,
    TRACE = 256,
    CAUSES = 3,
};

IMPORT("host") int64_t impulse_host(const char *request, size_t length);
IMPORT("take") void impulse_take(void *into);
IMPORT("log") void impulse_log(const char *text, size_t length);

void seal(JSContext *ctx);

// The host's JSON reader refuses a lone surrogate: a string cut inside an emoji would cost the whole reply.
static void mend(char *json, size_t length)
{
    const char *end = json + length;
    for (char *at = json; (at = memchr(at, '\\', end - at)); at += 2)
        if (at[1] == 'u' && at[2] == 'd' && at[3] >= '8')
            memcpy(at, "\\ufffd", 6);
}

static const char *stringify(JSContext *ctx, JSValueConst value, size_t *length)
{
    JSValue json = JS_JSONStringify(ctx, value, JS_UNDEFINED, JS_UNDEFINED);
    if (JS_IsException(json))
        return NULL;
    if (!JS_IsString(json)) {
        JS_ThrowTypeError(ctx, "JSON cannot hold this value");
        return NULL;
    }
    const char *text = JS_ToCStringLen(ctx, length, json);
    JS_FreeValue(ctx, json);
    if (text)
        mend((char *)text, *length);
    return text;
}

static void refuse(JSContext *ctx, const char *reply, size_t length)
{
    JSValue answer = JS_ParseJSON(ctx, reply, length, "reply");
    JSValue fault = JS_GetPropertyStr(ctx, answer, "error");
    JSValue kind = JS_GetPropertyStr(ctx, fault, "kind");
    JSValue message = JS_GetPropertyStr(ctx, fault, "message");
    JS_FreeValue(ctx, fault);
    JS_FreeValue(ctx, answer);
    if (JS_HasException(ctx))
        return;
    JSValue error = JS_NewError(ctx);
    if (JS_IsException(error))
        return;
    JS_DefinePropertyValueStr(ctx, error, "kind", kind, JS_PROP_C_W_E);
    JS_DefinePropertyValueStr(ctx, error, "message", message, JS_PROP_CONFIGURABLE | JS_PROP_WRITABLE);
    JS_Throw(ctx, error);
}

// NULL with an exception pending. JS_ParseJSON reads the NUL kept after the answer.
static uint8_t *ask(JSContext *ctx, JSValueConst request, size_t *length)
{
    size_t sent;
    const char *text = stringify(ctx, request, &sent);
    if (!text)
        return NULL;
    int64_t answer = impulse_host(text, sent);
    JS_FreeCString(ctx, text);

    *length = answer < 0 ? -answer : answer;
    uint8_t *body = js_malloc(ctx, *length + 1);
    if (!body)
        return NULL;
    impulse_take(body);
    body[*length] = 0;
    if (answer >= 0)
        return body;
    refuse(ctx, (char *)body, *length);
    js_free(ctx, body);
    return NULL;
}

static JSValue js_host(JSContext *ctx, JSValueConst self, int argc, JSValueConst *argv)
{
    size_t length;
    uint8_t *body = ask(ctx, argv[0], &length);
    if (!body)
        return JS_EXCEPTION;
    JSValue text = JS_NewStringLen(ctx, (char *)body, length);
    js_free(ctx, body);
    return text;
}

static void *resize(JSRuntime *runtime, void *opaque, void *body, size_t size)
{
    return js_realloc_rt(runtime, body, size);
}

static JSValue js_bytes(JSContext *ctx, JSValueConst self, int argc, JSValueConst *argv)
{
    size_t length;
    uint8_t *body = ask(ctx, argv[0], &length);
    return body ? JS_NewUint8Array(ctx, body, length, resize, NULL, false) : JS_EXCEPTION;
}

static JSValue js_log(JSContext *ctx, JSValueConst self, int argc, JSValueConst *argv)
{
    size_t length;
    const char *text = JS_ToCStringLen(ctx, &length, argv[0]);
    if (!text)
        return JS_EXCEPTION;
    impulse_log(text, length);
    JS_FreeCString(ctx, text);
    return JS_UNDEFINED;
}

static const JSCFunctionListEntry GLOBALS[] = {
    JS_CFUNC_DEF("host", 1, js_host),
    JS_CFUNC_DEF("bytes", 1, js_bytes),
    JS_CFUNC_DEF("log", 1, js_log),
};

// NULL with an exception pending. Nothing is freed: an instance lives for one call.
static const char *run(JSContext *ctx, JSValueConst global, const char *input, size_t length, size_t *answered)
{
    const char *end = memchr(input, 0, length);
    if (!end) {
        JS_ThrowTypeError(ctx, "no NUL ends the script");
        return NULL;
    }
    JSValue script = JS_Eval(ctx, input, end - input, "plugin.js", JS_EVAL_TYPE_GLOBAL | JS_EVAL_FLAG_COMPILE_ONLY);
    seal(ctx);
    if (JS_IsException(script) || JS_IsException(JS_EvalFunction(ctx, script)))
        return NULL;
    JSValue answer = JS_GetPropertyStr(ctx, global, "main");
    if (!JS_IsFunction(ctx, answer)) {
        JS_ThrowTypeError(ctx, "plugin.js declares no function main(request)");
        return NULL;
    }

    const char *json = end + 1;
    // Inspection has no request or service authority.
    if (json == input + length) {
        *answered = sizeof("{\"ok\":true}") - 1;
        return "{\"ok\":true}";
    }
    JSValue request = JS_ParseJSON(ctx, json, input + length - json, "request");
    if (JS_IsException(request))
        return NULL;
    JSValue result = JS_Call(ctx, answer, JS_UNDEFINED, 1, &request);
    if (JS_IsException(result))
        return NULL;
    if (JS_IsPromise(result)) {
        JS_ThrowTypeError(ctx, "main returned a promise, and nothing here runs one");
        return NULL;
    }

    JSValue reply = JS_NewObject(ctx);
    if (JS_DefinePropertyValueStr(ctx, reply, "ok", result, JS_PROP_C_W_E) < 0)
        return NULL;
    const char *text = stringify(ctx, reply, answered);
    if (text && !strcmp(text, "{}")) {
        text = "{\"ok\":null}";
        *answered = strlen(text);
    }
    return text;
}

static char fault[2 * ((1 + CAUSES) * MESSAGE + TRACE) + 256];
static size_t used;

static void put(const char *text)
{
    size_t length = strlen(text);
    memcpy(fault + used, text, length);
    used += length;
}

// One line of valid UTF-8, escaped for JSON.
static bool quote(JSContext *ctx, JSValueConst value, size_t most)
{
    size_t length;
    const char *text = JS_ToCStringLen(ctx, &length, value);
    if (!text)
        return false;
    if (length > most)
        for (length = most; length && (text[length] & 0xC0) == 0x80;)
            length--;
    for (size_t at = 0; at < length; at++) {
        unsigned char byte = text[at];
        if (byte == 0xED && text[at + 1] & 0x20) {
            fault[used++] = '?';
            at += 2;
            continue;
        }
        if (byte == '"' || byte == '\\')
            fault[used++] = '\\';
        fault[used++] = byte < ' ' ? ' ' : byte;
    }
    return true;
}

static int64_t packed(const char *text, size_t length)
{
    return (int64_t)((uint64_t)(uintptr_t)text << 32 | length);
}

static int64_t fail(JSContext *ctx)
{
    // An error for a full heap needs room to be described.
    JS_SetMemoryLimit(JS_GetRuntime(ctx), 0);
    JSValue error = JS_GetException(ctx);
    put("{\"error\":{\"kind\":\"internal\",\"message\":\"");
    // QuickJS throws a bare null when even the error did not fit.
    if (JS_IsNull(error))
        put("null was thrown: likely out of memory");
    else if (!quote(ctx, error, MESSAGE))
        put("the thrown value has no text");
    // The host tells its own error by the words: one thrown on in another stays the host's.
    JSValue cause = error;
    for (int deep = 0; deep < CAUSES && JS_IsError(cause); deep++) {
        cause = JS_GetPropertyStr(ctx, cause, "cause");
        if (!JS_IsError(cause))
            break;
        put("; caused by ");
        quote(ctx, cause, MESSAGE);
    }
    if (JS_IsError(error)) {
        put(" ");
        quote(ctx, JS_GetPropertyStr(ctx, error, "stack"), TRACE);
    }
    put("\"}}");
    return packed(fault, used);
}

EXPORT("impulse_api") int32_t impulse_api(void)
{
    return API;
}

// JS_ParseJSON reads the NUL kept after the request.
EXPORT("impulse_alloc") void *impulse_alloc(size_t length)
{
    char *room = malloc(length + 1);
    if (!room)
        __builtin_trap();
    room[length] = 0;
    return room;
}

EXPORT("impulse_call") int64_t impulse_call(const char *input, size_t length)
{
    JSRuntime *runtime = JS_NewRuntime();
    if (!runtime)
        __builtin_trap();
    JS_SetMemoryLimit(runtime, HEAP);
    JS_SetMaxStackSize(runtime, STACK);
    JSContext *ctx = JS_NewContext(runtime);
    if (!ctx)
        __builtin_trap();
    JSValue global = JS_GetGlobalObject(ctx);
    JS_SetPropertyFunctionList(ctx, global, GLOBALS, sizeof GLOBALS / sizeof *GLOBALS);

    size_t answered;
    const char *text = run(ctx, global, input, length, &answered);
    return text ? packed(text, answered) : fail(ctx);
}
