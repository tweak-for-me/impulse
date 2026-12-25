---
paths:
  - "crates/overlay/**"
---

# overlay

The overlay inside a game. The DLL and its SDK are impulse-overlay's, checked out beside this repository; this crate loads the one and is an adapter of the other to `Canvas`, nothing more: threads, tries, input and priorities are the SDK's.

## Invariants
- The DLL and Impulse are built from one state of impulse-overlay: until its first release the protocol's version stays while its layout changes.
- The DLL goes in only after the SDK has the game for itself (`Dll::by`): one another app draws in gets none of ours.
- Every layer comes with its fence (`Texture::ready`): without it the copy takes the frame before.

## Traps
- A layer of the SDK wants input at first, one of a `Canvas` does not.
- A texture opens on the game's GPU only: on another the canvas ends after 2 s of tries.
- Under Proton every Direct3D game counts as Vulkan: DXVK and vkd3d show its frames that way, and the DLL takes the canvas by a KMT handle. Checked in a container without a GPU, not in a real game.

## Decisions
- Two DLLs beside the executable: `impulse_overlay.dll`, and `impulse_overlay32.dll` for 32-bit games, which get no canvas without it.
- No anti-cheat keeps the overlay out: it enters after the trainer went live in the game, so an anti-cheat that minds would have ended that first.
- No release ships the DLL, and CI has no checkout of impulse-overlay: both come with that repository's first release.
