---
paths:
  - "crates/sdk/**"
---

# sdk

The API 2 wire, manifest format and guest ABI shared by scripts and compiled plugins.

## Invariants
- Names no crate of ours, and `model` does not name it: `plugins` converts the wire into `model`, so `model` changes freely without coupling an author to the app.
- New fields are optional with defaults. Ignore unknown metadata, never unknown permissions or extra operation targets. An unknown call or error reads as `Call::Unknown` (answered `unsupported`) or `ErrorKind::Internal`. Breaking changes need a new API number. New host imports are additive.
- Ids are bare strings: the host makes every `Ref`. A pin's group is its group's id.
- `guest` compiles on every target: outside wasm32 its imports answer `unsupported`, so a provider's logic runs in native tests.

## Traps
- An instance lives for one call: the guest frees nothing, by design.
- `sdk::wire::PIN_LINK` and `model::PIN_LINK` are the same text; a test in `plugins` holds them together.
