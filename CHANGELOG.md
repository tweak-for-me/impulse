# Changelog

This file is the source of truth for release notes: the release workflow publishes the newest section and the app shows it.
The newest entry must match the version in `Cargo.toml`. A `-pre` build reads the section of its version. What is not released yet waits in `Unreleased` on top.

## [Unreleased]

### Cheat tables

- You can now use a Cheat Engine table (`.CT`) as a game's trainer. Import one with "Import Cheat Engine table…" in the game's `⋯` menu. It runs through your own Cheat Engine, hidden in the background. Impulse finds Cheat Engine in Program Files, or you can point it at a folder in Settings. Start the game yourself, then press Launch + attach. Tables are for single-player games only.
- A table's scripts show up as switches and its values as fields and lists. Its hotkeys work like your other Impulse hotkeys, in the overlay and from your phone too. If a mod needs another one turned on first, it tells you which, and anything Impulse can't run is marked Not supported.
## [0.10.1] - 2026-12-08

### Fixes

- CONNECT GOOGLE DRIVE and sync work again: in 0.10.0 Google refused every sign-in.

## [0.10.0] - 2026-12-08

### Google Drive sync

- The new SYNC tab in Settings keeps your maps the same on every PC where you use Impulse. CONNECT GOOGLE DRIVE signs you in with Google once; from then on your found pins, your own pins, groups and icons, and the pictures and clips on your pins sync through a hidden folder of Impulse's own in your Drive. Impulse can't see your other files. Views, packs, hotkeys and settings stay on each PC.
- A sync runs at start, a little after you change something, every few minutes and on SYNC NOW. With SYNC AUTOMATICALLY off, only SYNC NOW runs one. When two PCs changed the same pin, the newer change wins, and nothing is asked.
- The tab shows what a sync is doing, when the last one ended and how much Impulse keeps in Drive out of your storage. PICTURES AND CLIPS turns off on its own. Offline, signed out or with Drive full, the tab says so, and your changes wait on this PC.
- Pictures and clips that no pin uses any more leave your Drive a day later.
- A chip beside the map's readout shows the sync's state and opens the tab, and Resources shows what is in Google Drive.
- DISCONNECT signs Impulse out of Google; what was synced stays on this PC. The privacy policy is at impulse.kitbyte.dev and linked from the tab.

### Maps

- The map turns: Q and E by 15°, or drag with Ctrl or the mouse wheel held. N or a click on the compass puts north up again. Each map keeps its angle.
- PLAYER in LAYERS styles your marker on every map and the minimap: its color, size, shape (a crosshair, a dot, or an arrow that turns with you) and a heading cone.
- TRACK THIS PIN (R) on a pin's card draws the way to it and shows how far it is and in which direction while the game runs. Once you find it, tracking moves on to the nearest unfound pin of its group. A group's list sorts by NEAREST and has TRACK NEAREST UNFOUND.

### Overlay

- The new NEARBY dock shows the unfound pin you came near: its picture, name, group and description, with MARK FOUND, SHOW ON MAP and TELEPORT. Over the game its popup shows by itself and hides after a time you choose, and the minimap highlights the pin. Its keys: Ctrl+Shift+F marks the pin found, Ctrl+Shift+N opens the map on it, Ctrl+Shift+T teleports you there where the trainer can.
- The new TRACKING dock shows the pin you track, its distance and direction, NEXT UNFOUND and STOP. Ctrl+Shift+R tracks the nearest unfound pin, and the next one on each press.
- TELEPORT BACK (Ctrl+Shift+B) takes you back to where you were before the last teleport, and pressed again, forth.
- NOTIFICATIONS show short notes at the edge of the screen while you play: the overlay is ready, where a teleport took you, a pin found, a pin saved. In the dock's settings each kind turns on or off and gets its own time.
- Every dock has a cog with its own settings: the minimap can turn with you, NEARBY picks what its card shows and how close a pin must be, MODS can hide numbers and hotkeys.
- PIN HERE from a key keeps the game in front, and a note says the pin is saved.

### App

- Resources lists each map's data on this PC with its size and DELETE, and CLEAN UP removes the pictures and clips no pin points at. It also resets your hotkeys, opens and clears the logs, and opens the data folder.
- A new look, Default-OLED: a black page for OLED screens, an emerald accent, larger text and names without capitals.
- Settings' tabs fit in one compact row.
- A release comes as Impulse.zip alone, a third of the old download: take Impulse.exe out of it. A build older than 0.9.0 updates to 0.9.0 first, then here.
- Ctrl+F jumps to the mods' search, on the page and over the game.
- The star on a game says ADD TO FAVORITES or REMOVE FROM FAVORITES.
- When a firewall or antivirus blocks Impulse from the internet, a dialog says so and how to let it through.
- Hotkeys run at a higher priority, out of Windows' power throttling, and the log notes any key that came late.

### Fixes

- Impulse connects to Wand on PCs that refuse to replace a file in its data folder.
- Maps that can't show where you are, such as Avatar: Frontiers of Pandora's, now teleport to their pins.

## [0.9.0] - 2026-12-05

### Maps

- The sidebar's VIEW picks Everything, Unfound, Found or Nothing, each with how many places it shows, and your found progress has a percent. A group opens a list of its places with their descriptions, MARK ALL AS FOUND and ON MAP; while the list is open, the map shows only that group.
- Views of your own: SAVE CURRENT AS VIEW… under VIEW keeps the groups, regions and found filter you set, and the layers if you tick them, for that map on this PC. A view you changed offers RESET, UPDATE and SAVE AS NEW…, and while one of yours is on, the map shows its name with SHOW EVERYTHING. A group's list has SHOW ONLY THIS.
- Your pins go into groups. GROUP on the pin card puts a pin into any group, the map's or one you make there, in a category of the map's or your own. The pin then takes the group's color and icon, counts, filters and lists with it, and is marked Mine; a group that holds yours has a dot by its count. A new pin goes into the open group, or else the one you used last, and MAKE MY OWN COPY keeps the copy in the original's group.
- ICON on the pin card and in NEW GROUP gives your pin or group one of the map's icons or one you upload (PNG or SVG).
- Right-click a sidebar row for what you can do with it: show or hide it, SHOW ONLY THIS, mark it found, turn a pack on or off, edit or delete a group or category you made.
- Right-click the map for THIS SPOT: the spot's coordinates, ADD MY PIN HERE and TELEPORT HERE.
- In the corner, LAYERS splits into MAP STYLE and SHOW ON MAP, and the new `⋯` holds PIN HERE, PIN HERE WITH A SHOT, TELEPORT HEIGHT, the map's keys and REFRESH, which also retries a map that failed to load. The corner's buttons have tips.
- Map keys: Ctrl+B the sidebar, F follow, M mark found, T teleport to the selected place, Shift+← → a pin's next picture or clip. PIN HERE pins without a shot (Ctrl+Shift+P), and PIN HERE WITH A SHOT (Ctrl+Shift+S, or the key PIN HERE had) takes one; both rebind in `⋯`.
- A new pin is named My pin N, with the name selected so you can type over it, and PIN HERE brings the map to it. In the game, both PIN HERE keys open the overlay on the new pin's card.
- Whatever needs your position or a teleport shows only where the game's trainer can do it, and stays off with the reason until the game runs.
- The pin card: MARK AS FOUND (with its key) and TELEPORT stay at the bottom while the rest scrolls; HIDE THIS PIN, HIDE ALL and MAKE MY OWN COPY say what they do; NEARBY is folded. A pin's pictures and clips sit at the top and page with arrows, there and in the full view. Your own pin's card has COPY beside its X Y Z, and DELETE PIN asks for a second press, as TELEPORT does.
- Picking a place glides the map to it, beside the card, and a pin you click under the card moves out from under it. A toast says where a teleport took you and when a pin was deleted.
- IMPORT FROM WAND in `⋯` marks the pins you found in Wand as found here (it never unmarks one) and adds your own Wand pins to My map. Importing again updates them, with no copies.
- Packs help when a map is out of date or misses the small things. EXPORT PACK… in `⋯` saves My map as an `.impack` file to share: your groups, pins, icons, pictures and clips, the pins you hid, and your views and progress if you tick them. IMPORT PACK… takes one in for the same map, and importing a newer one updates it. Importing your own export puts My map back as it was in the file, so an export works as a backup too.
- A pack is a layer you can turn off. Its row under MY PINS shows what it adds and hides and how many of its pins you found, with DETAILS… and REMOVE PACK; the tree marks what packs change with +N, −N and NEW, and a group's list shows ALL or FROM PACKS. A pack's pins are read-only: MAKE MY OWN COPY gives you one to change, and SHOW ANYWAY brings back a pin the pack hides. VIEW lists the views a pack brings.
- COMPARE ON MAP switches between the original map and the map with your packs, marking what they hide, move and add.
- A short tour runs the first time you open a map; MAP TOUR in `⋯` runs it again.

### Linux (experimental)

- One command installs Impulse as a Steam compatibility tool, and a game under Proton then starts with Impulse and its trainer, from a Steam library on an NTFS drive too. The overlay draws only inside the game; where it can't, Impulse says so and offers OFF. See the README. (thanks @SLYVERRR for the proof of concept and the Linux know-how)

### Setup and sign-in

- Wand no longer has to be installed. When Impulse lacks Wand's trainer files or WebView2, MISSING lists them with DOWNLOAD and its progress, and on Windows links to Wand's own installer, the recommended way. COMPONENTS (Settings, APP) checks for newer trainer files.
- Without a Wand sign-in on this PC, SIGN IN asks for your login and password, which go only to Wand.
- The first-launch notice lists what Impulse does and does not do, and nothing reaches your account until you press I AGREE.

### Overlay

- The cog at the overlay's bottom right rebinds its keys (the overlay's own, MINIMAP, ZOOM IN, ZOOM OUT) without leaving the game. The MINIMAP dock first opens at the top left.
- A game's `⋯` OVERLAY has OFF, which turns off the overlay and its keys for that game.

### App

- HELP (the `?` in the title bar, or F1) finds tours and answers to common questions. A new install starts with a short tour of Impulse.
- Drag the game list's edge to size it. Narrower still, it becomes a rail of game thumbnails (with thumbnails chosen in Settings); dragged to the window's edge, it hides, and its edge brings it back. Thumbnails have rounded corners.
- Phone panel: when Windows Firewall keeps phones out, the REMOTE PANEL dialog says so. ALLOW IN FIREWALL lets Impulse in on private networks (Windows asks for administrator rights); on a Public network, NETWORK SETTINGS opens the page where you make it Private.
- Korean, Hindi and Indonesian. Every language covers every text of 0.9.0.
- A language's file lists what it lacks in English, commented out, and marks a text whose English changed as outdated.
- An update downloads as a zip, about a third of the size.

### Fixes

- Impulse hidden in the tray or minimized goes back there when the overlay closes. (#60)
- The Discord links open the new invite.

## [0.8.1] - 2026-12-01

### Features

- A game run as administrator no longer leaves its hotkeys and overlay dead: LAUNCH offers RESTART AS ADMINISTRATOR, and the restarted Impulse launches the game by itself.
- While Wand is open, a run waits for it to close and goes on by itself once it has; CLOSE WAND ends it for you.
- A game that crashes or hangs during a run leaves a crash dump in `%LOCALAPPDATA%\Impulse\dumps\crash` (the newest 3 are kept): attach it to a bug report.
- Japanese covers every text of 0.8.0. (#54; thanks @rain2542)
- Traditional Chinese covers every text of 0.8.0. (#55; thanks @toby0622)

### Fixes

- A Game Pass game installed on any drive is found, and a Game Pass game's exe picked with + ADD starts through its package.
- Dragon Age: Inquisition's installer files no longer list Command & Conquer 3 as installed. (#53)
- With Impulse run as administrator, the IN-GAME overlay works in a game that is not.
- A trainer loads when other software hooks the system calls Impulse loads it with.
- Filtering mods opens the folded sections that hold matches. (#57; thanks @toby0622)
- An update no longer fails when an antivirus briefly holds the new executable, and a missing download leaves the installed one in place. (#56; thanks @toby0622)
- Phone panel: it stays signed in when the browser sends more than one cookie, reloads faster, drags sliders more smoothly and reconnects as the phone comes back online. (#58; thanks @toby0622)

## [0.8.0] - 2026-12-01

### Features

- A new look, and it is yours to change. Impulse is now drawn with its own UI kit, [tweak-ui](https://github.com/tweak-for-me/tweak-ui): new menus, dialogs, sliders and tooltips, Tab and the arrow keys through every control, and a tip on any text cut short.
- Settings, APPEARANCE: dark or light; the HUD style or a soft one; flat, subtle or glass panels; a background (grid, noise, plain, or your own picture or video, with its blur and dim); density, motion, corners and text size; the accent from a swatch, any color, or AUTO from your picture; every color by role. Save looks by name, switch between them, or copy one as JSON to share. GAME BANNER turns off the game's art behind its title.
- Any installed font for the interface and for numbers: INTERFACE FONT and MONO FONT (APPEARANCE, ADVANCED). A font file put in the locales folder's `fonts` is offered too, after a restart. (#30)
- Japanese (Settings, APP, LANGUAGE). (#45, #47; thanks @rain2542)
- Translate Impulse yourself: the language list shows how much of each language is translated, and EXPORT writes the language's file into the locales folder (OPEN FOLDER) with what it lacks as comments to fill in. A file there goes over the shipped texts (OVERRIDE) at RELOAD, without a restart. The phone panel follows the app's language, your file included.
- The game's ⋯ menu has a VERSION row: play an older release of its trainer, listed with its date and number of mods, until Impulse closes.
- Without Microsoft Edge WebView2 Runtime, the sign-in notice says so and links GET WEBVIEW2, instead of reading as offline. TRY AGAIN works once it is installed, without a restart.

### Fixes

- An Xbox (Game Pass) game whose files Windows protects is listed, its build unknown, and + ADD takes its exe instead of refusing it for lack of permission. (#46)
- A store game whose start crashed halfway (its launcher moved aside, no stand-in yet) starts again: Impulse puts the launcher back first. (#50; thanks @w0wzahh)
- A game update that replaced the launcher during a run keeps the new launcher when the run ends, instead of getting the old one back.
- A trainer with a malformed mod loads without that mod, instead of not at all.
- A hotkey whose key was let go on the lock screen or over a UAC prompt works at its next press.
- A hung WebView2 no longer stalls the games and trainers for good: it is restarted after 150 s. An expired sign-in asks to sign in again instead of showing offline.
- The window no longer stalls while the hotkeys start or stop with a run.
- Map regions you hid stay hidden after a language change, and those hidden in 0.7.0 stay hidden.
- Cached pictures whose addresses differ only in punctuation no longer show each other.
- A damaged settings file that could not be set aside is no longer written over.

## [0.7.0] - 2026-11-28

### Features

- PIN HERE (Settings, OVERLAY; Ctrl+Shift+P) puts one of your pins where you stand, with a screenshot of the game on it. The in-game overlay hides for the shot. It works while the game's map is open or the HUD's minimap shows it.
- Your pins take pictures and videos: ADD MEDIA on a pin's card, or paste a picture or files into its fields. They are copies kept with your map data, so clearing the caches leaves them.
- A pin of yours shows its X Y Z on its card: type a position, height included. Hold Alt and drag it to move it on the map; its height stays.
- HIDE THIS PIN takes a map's pin off the map and out of its group's count; HIDDEN PINS in the sidebar brings it back. MOVE copies a map's pin into your pins, with its picture and clip, and hides the original, for a pin a game update moved: put the copy where the place really is. Its FOUND counts for the original.
- HEIGHTS NEARBY (map layers) shows how far above or below you the pins near you are, when the trainer tells your height. GROUP CLOSE PINS can group them ON THE MINIMAP TOO.
- Your pins and found marks are kept per map in a new format. A map's first open in 0.7.0 takes over the older file and leaves it as it was.
- Thai (Settings, APP, LANGUAGE).
- The 0.6.1 and 0.7.0 map texts in every language.

### Fixes

- On a map whose game's up axis is not z, TELEPORT to a pin lands on the pin, and the Castor Woods map shows where you are.
- Downloads on a slow connection (an update, a trainer) no longer fail after two minutes with "timeout: global": only one that stops for 30 s is given up. (#40)

## [0.6.1] - 2026-11-26

### Features

- A new install draws the overlay IN-GAME (Settings, OVERLAY, MODE), inside the game's picture where the game allows it, else over the game. An install that already has settings keeps its mode.
- A pin's picture shows its mark on its category's color until it loads, or when it cannot.
- TELEPORT HEIGHT in the map's sidebar raises the game's teleports to the map's pins and points by the value you set, in the game's units: for a game that drops you through the ground after a teleport (Gothic Remake). 0 is the height the map gives.
- The pin button under the map's follow button puts one of your pins where you stand, when the trainer tells your height. Its card shows the coordinates to copy, as a map pin's does, and TELEPORT on it brings you back to that exact spot, without TELEPORT HEIGHT.

### Fixes

- The HUD's minimap no longer blinks when the overlay closes: it comes up as the overlay goes, with its map, instead of after it, empty.
- A map pin's picture or clip shows the pin's icon in its category's color while it loads, or when it cannot load, instead of a black box. The lightbox shows the small picture at once while the full size loads.

## [0.6.0] - 2026-11-25

### Features

- Each game has its own overlay mode in its ⋯ menu: AS IN SETTINGS, IN-GAME or OVER THE GAME. It changes at once, even while the game runs. For a game where the in-game overlay shows nothing (007 First Light), choose OVER THE GAME.
- A slider mod's value is a field beside its slider: type a value, then press Enter or click away. It takes any value as precise as the slider's step (any whole number when the step is whole) and stays within its limits; the phone panel's field does the same. (#34)
- The run's button and the game's actions stay at the top of the page while it scrolls, so STOP is always in reach. (#33; thanks @GhostInq)
- Traditional Chinese (Settings, APP, LANGUAGE). (#31; thanks @toby0622)

### Fixes

- A number mod's field shows every decimal of its value (0.25, not 0.3), so clicking in and out of it no longer changes the value.
- The map follows the player and offers teleport wherever Wand's does: the game's maps decide it, not only the trainer's own flags.
- A trainer that reports the player's position without a height is placed on the map with height 0, as in Wand, instead of not at all.
- Maps stored in a single archive file (Phantom Blade Zero) show instead of "unsupported tile source".
- Map tiles load while you zoom, twice as many at once, and a blurry version of the view comes first, so zooming out or panning far no longer shows empty patches.
- Games whose own store's release has no trainer (most often GOG) are found again, as in 0.4.0, and can use another store's trainer. Only a game whose version file is gone stays out.
- The search finds a game under the name of another edition on the same install (World War Z: Aftermath under World War Z).
- A trainer that works only with a game you start yourself (007 First Light) says so at once when the game is not running, with START GAME to start it through its store, instead of waiting for it. Press LAUNCH + ATTACH once the game runs.
- The in-game overlay waits for the game's own window before it goes in. In an Unreal game started from Impulse (Deep Rock Galactic), it no longer took a hidden window of the game's loading screen, which left its cursor stuck as a pointer.

## [0.5.0] - 2026-11-25

### Features

- IN-GAME overlay mode (Settings, OVERLAY, MODE): the overlay is drawn inside the game's picture where the game allows it, with mouse and keyboard, and the game keeps the focus. Its fields take typing, and hotkeys can be bound in it.
- The in-game overlay also works in a game run as administrator, after the UAC prompt, as the trainer does.
- The overlay's hotkeys are held only while the game is in front: other apps get those keys the rest of the time.
- The window opens where you left it: on its monitor, at its size and place, maximized or not. (#26; thanks @GhostInq)
- Games start through their store's launcher: Epic, GOG Galaxy, Ubisoft Connect, Rockstar and Xbox, besides Steam. Before, Impulse waited for you to start them. (#21)
- A Steam game with a launch option that turns its anti-cheat off starts through that option. (#21)
- A trainer that asks for a special way of loading gets it: the game is first given time to take input, held still while the trainer sets up, or the trainer runs outside the game in Wand's trainer host. (#21)
- A trainer's own launch arguments and its rules for finding the game's process (its command line, the oldest or newest copy, how long to wait) are followed.
- LAUNCH asks first when the game's build is newer than the trainer supports: PLAY ANYWAY, CANCEL or ALWAYS PLAY. ASK ON A GAME UPDATE in Settings, APP turns the question back on.
- A number mod has a field between its - and + buttons: type a value, then press Enter or click away. The value stays within the mod's limits. (#22)
- Simplified Chinese (Settings, APP, LANGUAGE). (#23; thanks @yzxxy010)
- A failed launch says which step failed: the launcher did not start the game, the game did not start in time, the game you start yourself did not appear in time, the game closed before the trainer got in, the trainer could not get in or did not start, or the trainer needs the game's other (64-bit or 32-bit) build.
- A translation can ship before all of it is done: a text not translated yet shows in English.
- The game list sorts as Steam's library does: a leading "The" does not count, so THE WITCHER 3 is under W. (#27)
- In the release notes, an issue number or a contributor's name opens its GitHub page.

### Fixes

- Xbox and Game Pass games are found in the folders their package uses, attach without reading the game's protected executable, and start the app the catalog names (Halo: The Master Chief Collection without its anti-cheat). (#21)
- A game's build is read from its version file whatever its kind (an Xbox package's signature, a Java archive), so the version mark and the trainer's game version match Wand's. (#21)
- A game you have in several stores uses the store its catalog entry lists first.
- A game listed under several catalog entries on one install shows once: the edition its launcher names (Mafia III: Definitive Edition), one entry per title otherwise. The games of a collection (Halo: The Master Chief Collection) are still listed apart. (#24; thanks @GhostInq)
- A game whose version file is gone (moved, uninstalled, or rebuilt on a new engine, like RimWorld 1.7) no longer counts as installed, as in Wand, so a trainer that does not fit it is not started. Add it by its executable to play anyway.
- LAUNCH right after starting the game yourself waits for it instead of starting a second copy, and a small helper process in the game's folder is no longer taken for the game.
- Slow-loading games get more time: 45 s for the trainer to connect, 90 s for it to get ready.
- Starting a trainer again right after stopping it in the same game waits for the last one to unload.
- When the game closes before the trainer connects, the launch fails at once instead of waiting out the timeout.
- Steam libraries written with forward slashes in Steam's settings are matched.
- Scrollbars in the trainer picker and the LINK A MAP lists. (#17)
- The caret and selection show in the in-game overlay's fields.
- No error in the log when a window closes.

## [0.4.0] - 2026-11-23

### Features

- Search every trainer by name with Ctrl+K or the search box in the title bar. A game you have opens as usual; any other opens with its mods, marked NOT INSTALLED.
- A game you do not have shows ADD GAME: GET ON a store opens its page (in the store's app when it is installed), and ADD GAME MANUALLY adds it from its executable.
- A game you do not have can be starred: it shows under FAVORITES, marked NOT INSTALLED.
- A game with no trainer for its store can use the trainer of its release on another store: USE THE STEAM TRAINER on the NO TRAINER card, or any trainer through OTHER TRAINER... and CHANGE TRAINER... in the game's menu. Builds can differ between stores, so it may not fit. (#7)
- The game list shows thumbnails by default.

### Fixes

- A game's releases on different stores list in the same order at every start.

## [0.3.1] - 2026-11-22

### Fixes

- A trainer file the download server does not give is taken from Wand's own copy of it, when Wand has downloaded it. (#15)
- A missing trainer file says "not found (404)" instead of a generic error, and the log names the server that answered. (#15)
- The window no longer stays fullscreen with dead close and minimize buttons after the overlay was used while it was hidden in the tray.
- Opening the window from the tray icon no longer drops its first frame.

## [0.3.0] - 2026-11-22

### Features

- Games with an anti-cheat launcher start the way Wand starts them: through Wand's own launcher, so the trainer can attach. The game's launcher is put back right after. When the trainer must start the game itself and the game already runs, Impulse asks to close it first. (#9)
- A trainer's notes show above its cheats as READ BEFORE PLAYING, folded like a section. (#9)

### Fixes

- Wand sign-in no longer fails with "Failed to fetch". (#6, #11)
- Long dropdown lists scroll and stay inside the window, and a long option ends in "..." instead of running past the list. (#12)
- For games with an anti-cheat launcher, Impulse attaches to the game itself, never to the launcher. (#9)
- An attach the game's protection blocks says so, instead of a bare "Access is denied". (#9)
- A trainer that needs Wand's own way of loading says so when its attach fails, and the log names how. (#8)
- When Wand's service does not answer, Impulse asks to update Wand. (#5)
- Wand sign-in shows why it failed and gives feedback when you click Try Again. (#6)
- Sign-in errors in the log name the failed API request and distinguish a fresh sign-in from a session refresh. The log includes the HTTP status when WebView2 can read it. The connectivity check reports only whether the probe passed, not why the original request failed. (#6)

## [0.2.0] - 2026-11-21

### Features

- 32-bit games: their trainers load like the 64-bit ones. A trainer made for the game's other build says so.
- Games run as administrator: Impulse asks for administrator rights (UAC) to attach, as Wand does. Run as administrator itself, it needs no prompt and shows a shield in the title bar. A game whose protection keeps trainers out says so.
- From the second start, the game list shows at once from the last scan and refreshes in the background, instead of waiting for every launcher after a reboot.
- The log shows how long each launcher's scan takes.

### Fixes

- Older trainers signed with WeMod's earlier company name (Daring Development, such as Mad Max) load instead of being refused.
- A UAC prompt or the lock screen no longer leaves an error in the log.

## [0.1.1] - 2026-11-20

### Features

- Binding a hotkey shows its keys (cancel, default, unbind) above the cap. A chord another cheat already holds asks to KEEP BOTH or REBIND; one the overlay or the same cheat holds cannot be kept. Esc or a click aside drops the new chord.
- Hotkeys that two cheats of a game share are outlined in orange.

### Fixes

- The update check no longer fails with a gzip error from the second check on.
- A trainer whose cheats send an empty `args` array (Spyro Reignited Trilogy) loads instead of failing with "cannot download the cheat list".

## [0.1.0] - 2026-11-20

### Features

- Your installed games from Steam, Epic, GOG, Ubisoft, Xbox, Rockstar and EA, or any executable you add, matched to Wand's catalog.
- Trainers from your Wand account: launch, attach, every kind of control, pins, saved mods and named collections.
- Imported and custom hotkeys, firing anywhere or only while the game is in front.
- Interactive maps with pins, regions, search and found pins, and your position and heading while a trainer runs.
- An overlay over the game with movable docks (mods, map, minimap, session) and a minimap that screen capture can skip.
- A remote panel to control a trainer from your phone on the local network.
- Plugins (alpha) that add map and title sources.
- Ten languages, cue sounds, a tray icon and a log.
- Updates: Impulse checks for a new version on the stable or the pre-release channel and shows what changed. A version can be skipped, and the checks can be turned off.
