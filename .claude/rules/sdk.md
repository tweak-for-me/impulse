---
paths:
  - "crates/sdk/**"
---

# sdk

What a third-party plugin builds against: the v1 wire, the manifest's format and the guest's side of the ABI (`guest`'s module doc). The one boundary outside authors depend on: once v1 freezes (after the MapGenie plugin), every v1 guest and host keep reading each other.

## Invariants
- Names no crate of ours, and `model` does not name it: `plugins` converts the wire into `model`, so `model` changes freely while v1 stays.
- A new field is optional with a default; an unknown field is ignored; a new call or error kind reads as `Call::Unknown` (answered `unsupported`) or `ErrorKind::Internal`. Never rename or retype a field of v1. A new host import is additive: an old guest never imports it.
- Ids are bare strings: the host makes every `Ref`. A pin's group is its group's id.
- `guest` compiles on every target: outside wasm32 its imports answer `unsupported`, so a provider's logic runs in native tests.

## Traps
- An instance lives for one call: the guest frees nothing, by design.
- `sdk::wire::PIN_LINK` and `model::PIN_LINK` are the same text; a test in `plugins` holds them together.
