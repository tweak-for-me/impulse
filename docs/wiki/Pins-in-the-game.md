## See your first pin

1. Start the game from Impulse with a trainer that shows your position. Load your save. [No trainer or map?](Pins-in-the-game.md#which-way-fits-my-game)
2. Press **Ctrl+Shift+O** to open the overlay. Open **Map**, click **Camera & tracking** beside the map tabs and turn on **Camera tracking** and **Show pins in the game**.
3. Return to the game, turn the camera for a few seconds and walk a short distance. Moving helps Impulse tell which way the map faces.
4. Open the map again and choose **⋯ > Pin here**. Return to the game, walk a few steps and look back.

![Map pins over a valley in Death Stranding 2](images/world-pins.webp)

To keep your position on the map and minimap without seeing pins in the game, leave **Camera tracking** on and switch off **Show pins in the game**. To preview changes to visible pins, click **See in the game**.

## How it works

**What keeps a pin in place?** Impulse matches a spot on the map to a place in the game, like the entrance to a bridge. It also needs to know where the game's camera is and which way it looks. As you turn, Impulse draws the pin wherever the bridge entrance now appears on your screen.

**Why turn the camera?** A game can keep several copies of the same view. Turning for a few seconds helps Impulse find the one that updates first. You can stand still, but a still view gives no clue and a menu may use a different camera. Impulse remembers how to find it unless something changes, for example after a game update.

**Why start with a trainer?** A catalog map and the game's camera may use different units or disagree on which way is north. Impulse compares the position your trainer reports with the camera's position to match the two. It saves the match so it can follow you without the trainer next time. In third person, turning the camera around your character helps Impulse work out where you stand in front of it.

**Which position does the map use?** Once the map and camera match, Impulse follows the camera in both overlay modes. If the camera moves away from your character, try **Prefer trainer coordinates** for that game. Impulse falls back to the camera if the trainer loses you. With the overlay or camera tracking off, only a trainer can report your position.

**Why mark two places?** On a map without tracking, the first place tells Impulse where one point in the game is on the map. The second tells it which way the map faces and how far a step takes you on it. Pick two landmarks far apart, like opposite ends of a long bridge. Then a small error at either end matters less.

![The player marker beside the map controls](images/world-place.webp)

**Why do some pins have no height?** A dot on a map can mean the bridge or the road under it. If the map gives no height, Impulse leaves the pin out unless you turn on **Pins with no height** and it knows your height. Then the pin rises and falls with you, even if the bridge is far above you.

**Why use In-game?** Only the [In-game overlay](Overlay.md#which-mode-should-i-use) draws 3D pins directly in the game's picture. It can also read the game's depth, which tells it how far away a surface is. That's how Impulse knows when to fade a pin behind a wall and where to put a pin on the rock you're looking at.

**Does this change the game?** Showing pins only adds them to the picture. It doesn't change the game world or your save. Use Impulse in single-player only, even without a trainer.

## Which way fits my game?

| What you have | What to do |
| --- | --- |
| A catalog map with trainer tracking | Choose **Launch + attach** the first time. Play until you see pins in the game. |
| The same map next time | To play without the trainer, choose **⋯ > Play without mods** on the game's page. |
| A map without tracking | Choose **Show me on this map** and mark where you stand at two distant landmarks. |
| No map | Choose **Add your own map** on the game's page to start with an empty grid. |
| No trainer | Click **Play** on the game's page. Use your own map or one you can mark with two landmarks. |

## Use a pin without opening the map
<!-- open: settings-hotkeys -->

Aim at a pin to act on it. The keys appear at the pin and are listed in **Settings > Hotkeys**, along with **Pin where you look**.

![The action wheel over a pin in the game](images/world-wheel.webp)

## When something is off

<details>
<summary>Why are there no pins after I turn them on?</summary>

Impulse may have found the menu camera instead of yours. A game update can also change how Impulse finds the camera. Load your save, close the game's menus and click **Find again** in **Camera & tracking**. Look around in the game.

</details>

<details>
<summary>Why do pins get farther from their places as I walk?</summary>

If one landmark was off, the map can look right near the other one but be slightly turned or stretched. Open **⋯ > Fix where I am** on the map and check both places against the landmarks.

If a trainer set up the map instead, run it and choose **Find again** in **Camera & tracking**. This lets Impulse check the match between the map and the camera.

</details>

<details>
<summary>Why did my pin land under water or behind glass?</summary>

The game may show water or glass but give the depth of the surface behind it. Aim at something solid, like a rock on the shore.

</details>
