---
paths:
  - "crates/overlay/**"
---

# overlay

Our own overlay inside a game, an experiment. The DLL and its SDK are impulse-overlay's, checked out beside this repository; this crate loads the one and is an adapter of the other to `Canvas`, nothing more: threads, tries, input and priorities are the SDK's.

## Invariants
- The DLL and Impulse are built from one state of impulse-overlay: until its first release the protocol's version stays while its layout changes.
- Only offline games without an anti-cheat: `shell` keeps the rest out before it asks.
- The DLL goes in only after the SDK has the game for itself (`Dll::by`): one another app draws in gets none of ours.
- Every layer comes with its fence (`Texture::ready`): without it the copy takes the frame before.

## Traps
- A layer of the SDK wants input at first, one of a `Canvas` does not.
- A texture opens on the game's GPU only: on another the canvas ends after 2 s of tries.

## Decisions
- Two DLLs beside the executable: `impulse_overlay.dll`, and `impulse_overlay32.dll` for 32-bit games. Without the second these go to their source's overlay.
- No release ships the DLL, and CI has no checkout of impulse-overlay: both come with that repository's first release.
