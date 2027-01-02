## About Impulse

<details>
<summary>How does Impulse work? Is it a Wand patch?</summary>

No. Impulse is a separate app. It doesn't patch or change Wand, and it works without the Wand app.

Impulse doesn't make trainers. It runs trainers made by others and gives you the mod list, hotkeys, overlay and maps. The trainers come from two independent sources:

- **Wand trainers** come from Wand's online catalog. Impulse signs in to your Wand account, downloads the trainer for your game and runs it.
- **CE tables** are `.CT` files that you find and import yourself. Impulse runs them through the Cheat Engine installed on your PC.

Either way, the trainer loads into the running game and changes things like health or stamina in its memory. If you turn off one source, only its trainers disappear. The other one keeps working.

</details>

<details>
<summary>Is it legal? Do you patch or crack anything?</summary>

No patching and no cracking. Impulse changes no files and does what the official client does for your own account. It's independent and not affiliated with any publisher. Not legal advice.

</details>

<details>
<summary>Can I run Impulse on Linux?</summary>

Yes, experimentally, through Steam and Proton. The [Linux guide](Linux.md) covers starting with Steam and attaching to a running game.

</details>

<details>
<summary>Is there a timer or a paid tier?</summary>

No. Impulse has no time limits or paid features. Games and trainer providers have their own requirements.

</details>

<details>
<summary>Do I need Wand or a Wand account?</summary>

You don't need the Wand app. You need a Wand account, but only for Wand trainers.

"Wand" can mean three different things here:

| | Do you need it? |
|---|---|
| **The Wand app** on your PC | **No.** Impulse downloads the few files that run Wand trainers. If the app is installed, Impulse uses its files and doesn't change them. Keep the app closed while you use a Wand trainer in Impulse. |
| **A Wand account** | **Yes, for Wand trainers.** They come from Wand's servers, which ask for an account. |
| **Wand trainers** in Impulse, under **Settings > Sources** | **Yes, for Wand trainers.** This switch isn't the Wand app. It's where the trainers come from. Turn it off and they all disappear from Impulse. |

If you only use Cheat Engine tables, you need nothing from Wand. You do need Cheat Engine installed.

</details>

<details>
<summary>What works offline?</summary>

- **Cheat Engine:** local tables work with Cheat Engine installed. A table's own scripts may need the internet.
- **Wand:** run the trainer once online. Opening the mod list alone doesn't download the trainer. A new version may need another download.
- **Maps:** visit the areas and zoom levels you'll need. [Download pin photos and videos](Maps.md#download-pin-media) separately.
- **Help:** press **F1** to read the wiki offline. Pictures need a connection.

Test without a connection before you travel. The game or launcher may still need the internet.

</details>

<details>
<summary>Will it slow down my game?</summary>

We measured about 50-60 MB of RAM at idle on Windows. Maps, video and the overlay can use more. If your frame rate drops, [turn off the overlay for that game](Overlay.md#turn-off-the-overlay) and compare the same scene.

</details>

<details>
<summary>My antivirus flagged Impulse. Is it safe?</summary>

Trainers change a running game's memory, which can trigger a warning. Don't assume it's a false positive. Check which file was flagged and [verify your download](Troubleshooting.md#verify-your-download) before running anything. Keep your antivirus on.

</details>

## Games and trainers

<details>
<summary>Which games does Impulse support?</summary>

Look for a [Wand trainer](Games-and-trainers.md#pick-a-wand-trainer) or a Cheat Engine table that matches your game, store and version. We don't make trainers or take requests for new ones. You can [use the overlay and maps without a trainer](Games-and-trainers.md#start-the-game-first).

</details>

<details>
<summary>Can I use it in multiplayer?</summary>

Use Impulse in single-player only. Even without mods, an anti-cheat system can block the overlay or ban your account.

</details>

<details>
<summary>What is a .CT file? Will every table work?</summary>

A Cheat Engine table is a file of controls, values and scripts for a game. Impulse uses Cheat Engine to run it. Some entries need another entry enabled first, require trusted Lua code or are unsupported. [Import a table](Cheat-Engine-tables.md)

</details>

<details>
<summary>Can I run Wand and a .CT together?</summary>

Yes. In Impulse, [start the Wand trainer first, then attach the table](Cheat-Engine-tables.md#use-a-table-alongside-wand). Avoid changing the same value in both.

</details>

<details>
<summary>A mod stopped working. Who can fix it?</summary>

Try the same trainer in Wand or the same table in Cheat Engine without Impulse. If it also fails there, contact its author. If it only fails in Impulse, [report it with the log](Troubleshooting.md#report-a-bug).

</details>

## Maps and phones

<details>
<summary>Does my game have an interactive map?</summary>

Look for a map preview on the game's page. Maps come from providers, including Wand and [plugins](Plugins.md). A trainer doesn't guarantee a map, live position or teleport. If there's no map, you can [make your own](Pins-in-the-game.md#which-way-fits-my-game).

</details>

<details>
<summary>Can I keep my map progress from Wand?</summary>

Yes. Open the map and choose **⋯ > Import from Wand**. It's a [one-way import](Map-progress.md), not automatic sync.

</details>

<details>
<summary>Can you fix an outdated map or pin?</summary>

The provider maintains the original. You can [move your own copy of a pin](Maps.md#fix-a-misplaced-pin) or import another player's corrections. If a marker is correct at the source but wrong in Impulse, please [report it](Troubleshooting.md#report-a-bug).

</details>

<details>
<summary>Can I use maps on Android or iPhone?</summary>

Yes. Open the [remote panel](Remote-panel.md) in a mobile browser or the Android app and tap **Map**. The game and any trainer you use still run on your PC.

</details>

<details>
<summary>What are plugins? Where do I get them?</summary>
<!-- open: settings-plugins -->

[Plugins](Plugins.md) can add content, layouts and shortcuts. Choose an included plugin or install a ZIP or folder in **Settings > Plugins**. Review its permissions before approving it.

</details>

## Settings and support

<details>
<summary>How do I find a setting or replay the tutorial?</summary>
<!-- tour: onboarding -->

Press **Ctrl+K** in the main window to find games, settings, actions and wiki questions. Press **F1** to search the full text or replay the guided tour. [See an example](Search-and-help.md)

</details>

<details>
<summary>Where does Impulse keep my data?</summary>
<!-- open: settings-resources -->

In `%LOCALAPPDATA%\Impulse` on Windows and `~/.local/share/impulse/Local/Impulse` on Linux. To open the folder, go to **Settings > Resources > Data folder** and click **Open**.

It holds your settings, hotkeys, tables, map progress and logs. Deleting `Impulse.exe` doesn't delete them. To back up, close Impulse and copy the folder. On another PC you'll need to sign in again.

To remove the local data too, use **Settings > Resources > Uninstall Impulse** on Windows.

</details>

<details>
<summary>How do I turn off the overlay?</summary>
<!-- open: settings-overlay -->

Set **Settings > Overlay > Mode** to **Off**. To change it for [just one game](Overlay.md#turn-off-the-overlay), use **⋯ > Overlay mode** on its page.

</details>

<details>
<summary>Can I change the theme?</summary>
<!-- open: settings-appearance -->

Yes. Go to [Settings > Appearance](Appearance.md) to pick a preset or save your own.

</details>

<details>
<summary>Can you add my language?</summary>
<!-- open: settings-app -->

We're not adding new languages right now. You can [translate the interface locally](Localization.md) using English as a starting point.

</details>

<details>
<summary>How can I support the project?</summary>

[Star the repository or donate](https://github.com/tweak-for-me/impulse#support), help someone on [Discord](https://discord.gg/kVZX6EBWwx) or send a [bug report](https://github.com/tweak-for-me/impulse/issues/new?template=bug_report.yml) we can reproduce.

</details>
