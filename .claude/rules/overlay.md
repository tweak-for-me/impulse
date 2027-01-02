---
paths:
  - "crates/overlay/**"
---

# overlay

The overlay inside a game. The DLL and its SDK are impulse-overlay's, checked out beside this repository; this crate fetches and loads the one (`files`) and is an adapter of the other to `Canvas`, nothing more: threads, tries, input and priorities are the SDK's.

## Invariants
- An Impulse works with the DLLs of its SDK's line, `major.minor`, and takes the newest stable release of it, an older one too: a bad release is taken back by its removal. A layout change there is another minor number.
- One DLL a game: one it holds already is woken, whatever its release. A second would hook the game twice.
- The digest, the processor and the record come before the old files go: a release that fails leaves what is here.
- The DLL goes in only after the SDK has the game for itself (`Dll::by`): one another app draws in gets none of ours.
- Every layer comes with its fence (`Texture::ready`): without it the copy takes the frame before.
- `models` alone knows how the 3D pins look: the shader the DLL draws them with, their numbers and which marks make up one. The DLL knows where they stand, `model` what they are.
- The package supplies functions only. Keep the box, ray steps, surface lighting and role bits in the host. Cap the projected rectangle in the vertex shader too: a corner behind the eye defeats a height limit alone.

## Traps
- `Layers::world` opens the SDK's `World`, one at a time; its `Sight`s come on a stream of its own.
- A layer of the SDK wants input at first, one of a `Canvas` does not.
- A texture opens on the game's GPU only, and the SDK is silent for seconds of failed tries: `teller` compares the GPUs before the canvas is ready. Ours is the first one, as GPUI takes it, and Windows' graphics settings change which that is.
- Under Proton every Direct3D game counts as Vulkan: DXVK and vkd3d show its frames that way, and the DLL takes the canvas by a KMT handle. Checked in a container without a GPU, not in a real game.

## Decisions
- The DLLs come from impulse-overlay's own releases, not with ours: they are fixed without an Impulse release, and an antivirus that minds them leaves `Impulse.exe` alone. Those beside the executable win: for who builds them.
- A game on another GPU gets the overlay over it, with a toast that says why: frames through the processor are not worth it.
- A toast that stays tells of each fetch, since an antivirus may ask about it.
- No anti-cheat keeps the overlay out: it enters after the trainer went live in the game, so an anti-cheat that minds would have ended that first.
