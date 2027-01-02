# engine.wasm

QuickJS-NG 0.18.0 behind Impulse's plugin ABI: a plugin is a script, this module runs it.

## Build

```sh
zsh build.zsh                              # finds the crate in Cargo's cache
zsh build.zsh rquickjs-sys-0.15.0.crate    # or takes it from a path
node --test test.mjs
```

- Source: the `quickjs/` folder of the crates.io crate `rquickjs-sys` 0.15.0, SHA-256 `a0204d8d85764c3e52c58764a91cfcd962d4f3eeb7cba6f37f570e86d4c3a940`. `build.zsh` checks it.
- Compiler: `zig cc` 0.16.0, target `wasm32-wasi`, with the C library it bundles. `build.zsh` refuses another version.
- Ours: `engine.c` (the ABI), `sealed.c` (takes `eval` away), `wasi.c` (inert stubs in place of WASI's imports).

To update QuickJS or zig, change the names and the digest in `build.zsh` and here, and `LICENSE` when its years move. `sealed.c` reaches a private field, `eval_internal`: check it still exists.

## ABI

| Export | |
| --- | --- |
| `impulse_api() -> i32` | 2 |
| `impulse_alloc(len) -> ptr` | room for the input |
| `impulse_call(ptr, len) -> i64` | the reply, `ptr << 32 \| len` |

| Import from `impulse` | |
| --- | --- |
| `host(ptr, len) -> i64` | sends a JSON request; the length of the pending answer, or minus the length of `{"error":{"kind","message"}}` |
| `take(ptr)` | writes the pending answer there |
| `log(ptr, len)` | a line for the log |

- The input is the script in UTF-8, one NUL, the request in JSON.
- The reply is `{"ok":...}` or `{"error":{"kind":"internal","message":"..."}}`. The message is one line, about 1 KiB at most.
- An instance answers one call. The extra export `_initialize` has nothing to do and need not be called.

## What a script sees

```js
function main(request) {
  const page = host({ ... })   // a string
  const image = bytes({ ... }) // a Uint8Array
  log('done')
  return { ... }               // JSON; undefined becomes null
}
```

- `main` is a `function` or a `var`: a top-level `const` is not a global.
- `host` and `bytes` throw an `Error` with the host's `message` and `kind`. One left uncaught ends the call as `internal`.
- No promises, timers, modules or `eval`. `Date.now()` is 0, the time zone is UTC, `Math.random()` repeats in every call.
- A lone surrogate becomes U+FFFD in a request and in the reply.

## Limits

- 28 MiB of JS heap: the allocator may take twice that, and the host allows 64 MiB. Past the heap the reply is an error; past the host's limit the call traps.
- 256 KiB of JS stack in the module's 1 MiB. Past it a script gets a `RangeError`, unless the host's own recursion limit traps first.
- Time is the host's to bound.
