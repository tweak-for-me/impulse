<p align="center">
  <img src=".github/media/cover.webp" alt="Impulse trainer controls on desktop and phone, shown in the dark lime theme">
</p>

<h1 align="center">Impulse</h1>

<p align="center">
  Impulse is a lightweight alternative Windows client for game trainers and Cheat Engine tables.<br>
  Use hotkeys, an overlay, or your phone to control them without switching out of the game.
</p>

<p align="center">
  <a href="https://github.com/tweak-for-me/impulse/releases/latest"><img src="https://img.shields.io/github/v/release/tweak-for-me/impulse?style=flat-square&labelColor=161a14&color=c6ff3d" alt="Latest release"></a>
  <a href="https://github.com/tweak-for-me/impulse/stargazers"><img src="https://img.shields.io/github/stars/tweak-for-me/impulse?style=flat-square&labelColor=161a14&color=c6ff3d&logo=github&logoColor=c6ff3d" alt="Stars"></a>
  <img src="https://img.shields.io/badge/Windows-10%20%7C%2011-c6ff3d?style=flat-square&labelColor=161a14" alt="Windows 10 and 11">
  <img src="https://img.shields.io/badge/built%20with-Rust-c6ff3d?style=flat-square&labelColor=161a14&logo=rust&logoColor=c6ff3d" alt="Built with Rust">
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-GPLv3-c6ff3d?style=flat-square&labelColor=161a14" alt="GPLv3 license"></a>
  <a href="https://discord.gg/kVZX6EBWwx"><img src="https://img.shields.io/badge/Discord-join-5865F2?style=flat-square&logo=discord&logoColor=white" alt="Join the Discord"></a>
</p>

<p align="center">
  <a href="https://github.com/tweak-for-me/impulse/releases/latest">Download</a> ·
  <a href="#usage">Usage</a> ·
  <a href="#build-from-source">Build</a> ·
  <a href="#support">Support</a> ·
  <a href="https://github.com/tweak-for-me/impulse/issues/new">Report a bug</a>
</p>

## Usage

1. On Windows 10 or 11 (x64), download `Impulse.zip` from the [latest release](https://github.com/tweak-for-me/impulse/releases/latest), take `Impulse.exe` out of it, run it and follow the steps in the app. First pick what Impulse runs: Wand (WeMod) trainers, Cheat Engine tables, or both. Then it sets up each one: Wand with your sign-in, Cheat Engine from your own install. Impulse ships no Wand binaries.
2. Pick a game from your library, or add its executable with **+ Add**. Click **Launch + Attach** to start the game and trainer or attach to a game that's already running. With a Cheat Engine table, click **Start game**, then **Attach** once the game runs.

> [!TIP]
> **Overlay:** press **Ctrl+Shift+O** while your game is in front.
>
> **Phone:** click the phone icon in the title bar, turn on **Phone access**, and scan the QR code. Use the same trusted network for your phone and PC. The panel uses unencrypted HTTP. Anyone monitoring that traffic can see personal pin text and your in-game position.

### Linux (Proton, experimental)

Tested with Proton Experimental and UMU-Proton 11 on KDE Wayland. Impulse runs in the game's own Proton prefix and starts the game itself. You need Steam from your distribution (not the Flatpak), `curl`, and `unzip` or `python3`.

1. Install it with one command:

   ```sh
   curl -fsSL https://raw.githubusercontent.com/tweak-for-me/impulse/master/scripts/linux/impulse-proton | sh
   ```

   This puts `impulse-proton` in `~/.local/bin` and `Impulse.exe` in `~/.local/share/impulse`, downloads the WebView2 installer and adds the **Impulse** compatibility tool to Steam. If Steam has no Proton yet, it asks Steam to install Proton Experimental. Run it again to update the script. Impulse updates itself.
2. Restart Steam, then pick **Impulse** as the compatibility tool:
   - **One game:** its **Properties** > **Compatibility** > **Force the use of a specific Steam Play compatibility tool**.
   - **All games:** **Settings** > **Compatibility** > **Default compatibility tool**.

   <img src=".github/media/linux-compat-tool.webp" alt="Steam's Compatibility settings with Impulse picked as the default compatibility tool" width="560">

   Impulse runs the game with your newest Proton. To choose one, add `IMPULSE_PROTON="Proton 10.0" %command%` to the game's launch options.
3. Pick how to sign in:
   - **In Impulse:** on the first start it asks for your Wand login and password.
   - **From Windows:** before the first start, copy `%APPDATA%\wemod` from a PC where Wand is signed in to `~/.local/share/impulse/Roaming/wemod`. If you also copy `%LOCALAPPDATA%\Wand` to `~/.local/share/impulse/Local/Wand`, Impulse uses those trainer files and doesn't download its own.
4. Start the game from Steam. The first time, Impulse opens before the game: download what it lists as missing, and sign in if it asks. Then the game starts. If Impulse has a trainer for it, the trainer attaches once the game is up. Impulse quits with the game.

To play without Impulse, switch back to Proton: in **Settings** > **Compatibility**, pick **Default** or a Proton such as **Proton Experimental**; for one game, turn off **Force the use of a specific Steam Play compatibility tool** or pick a Proton there. The game then starts as it did before, in the same prefix.

All game prefixes share these folders, so Wand's trainer files and the WebView2 installer download only once. WebView2 still has to be installed in each new prefix, which takes a minute or two. Proton can't make a prefix on an NTFS or exFAT drive. For a game on NTFS, Impulse moves the new prefix to `~/.local/share/impulse/compatdata`. exFAT can't hold the link this needs, so move such a game to a Linux drive.

The overlay works inside the game's own picture only. In some Vulkan games, such as Enshrouded, it can't attach under Proton. Use the remote panel there instead, on your phone or in the Steam overlay's browser (**Shift+Tab**).

<a href="https://github.com/tweak-for-me/impulse"><img src=".github/media/star.svg" alt="Star Impulse on GitHub to follow updates" width="100%"></a>

## What you can do

- **Keep your usual controls.** Import your hotkeys, set your own, or limit them to the active game. Pin favorite mods and save sets of values as collections.
- **Stay in the game.** Put your mods, map, minimap, and session in movable overlay panels, or control the trainer from your phone. On supported maps you can see your live position and heading, mark places, and teleport.
- **Use your phone as a second map.** Choose a map on the PC and open Map in the paired browser or Android app. Pan, search and filter independently. Found marks and the tracked destination are shared. With live tracking, Pin Here can also save a screenshot on the PC. Teleporting to a supported pin requires confirmation. Editing, packs, files and hotkeys stay on the PC.
- **Bring your own cheat tables.** Import a Cheat Engine table (`.CT`) as a game's trainer and use it like any other: hotkeys, overlay, phone. It runs through your own Cheat Engine install, hidden in the background. Tables are for single-player games only.
- **Keep the footprint small.** The native app is built for low memory use. Previously opened content is cached locally, trainer files download on first use, and closing the window can send it to the tray.

## Screenshots

<p align="center">
  <img src=".github/media/desktop.webp" alt="Desktop library and trainer sheet with fictional games">
</p>

<p align="center">
  <img src=".github/media/remote-panel.webp" width="300" alt="Remote panel with trainer controls on a phone">
</p>

<p align="center"><sub>The screenshots use fictional data.</sub></p>

## Build from source

Install current stable Rust, the Windows SDK (`rc.exe` and `fxc.exe` for release builds), Node.js 24.15.0 or newer, and pnpm. Clone [tweak-ui](https://github.com/tweak-for-me/tweak-ui) beside this repository (`..\tweak-ui`): Cargo takes its GPUI fork by path. From the repository root:

```powershell
rustup target add wasm32-unknown-unknown
.\scripts\panel.ps1
cargo build --release --locked
```

The executable is `target\release\Impulse.exe`. Run `.\scripts\check.ps1` for the checks.

## License

Impulse is licensed under the [GNU General Public License v3.0](LICENSE). It builds with the GPUI fork of the sibling tweak-ui repository, which keeps its own licenses.

## Support

If Impulse is useful to you, you can support its development with any option below.

[![GitHub Sponsors](https://img.shields.io/badge/GitHub%20Sponsors-sponsor-ea4aaa?style=flat-square&logo=githubsponsors&logoColor=white)](https://github.com/sponsors/k1tbyte)
[![Buy Me a Coffee](https://img.shields.io/badge/Buy%20Me%20a%20Coffee-donate-ffdd00?style=flat-square&logo=buymeacoffee&logoColor=black)](https://buymeacoffee.com/kitbyte)
[![Patreon](https://img.shields.io/badge/Patreon-donate-f96854.svg?style=flat-square&logo=patreon)](https://www.patreon.com/kitbyte/gift)
[![USDT TRC20](https://img.shields.io/badge/USDT--TRC20-donate-26a17b.svg?style=flat-square&logo=tether)](https://tronscan.org/#/address/TQdvau8pAy5Tg1Aa588tTcPCFgbcHtuoxc)
[![BTC](https://img.shields.io/badge/BTC-donate-f7931a.svg?style=flat-square&logo=bitcoin)](https://www.blockchain.com/explorer/addresses/btc/1EZKDcyU8REm9JW5xwXJqSpn5Xaq5yAWWX)
[![ETH](https://img.shields.io/badge/ETH-donate-3c3c3d.svg?style=flat-square&logo=ethereum)](https://etherscan.io/address/0xd904d9d0557f88bbb1c4ab3582b4ca0d8a730e8d)
