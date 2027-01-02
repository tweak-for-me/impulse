## Shared

off = Off
on = On
decrease = Decrease
increase = Increase
reveal = Show password
previous = Previous
next = Next
close = Close
clear-filter = Clear filter
cancel = Cancel
done = Done
stop-first = Stop the trainer first.
today = Today
yesterday = Yesterday
# The same inside a sentence: read today, 14:02.
lately-today = today, { $time }
lately-yesterday = yesterday
spent-hours = { $hours } h { $minutes } min
spent-minutes = { $minutes } min
day ={ $day } { $month ->
    [1] Jan
    [2] Feb
    [3] Mar
    [4] Apr
    [5] May
    [6] Jun
    [7] Jul
    [8] Aug
    [9] Sep
    [10] Oct
    [11] Nov
   *[12] Dec
} { $year }
# A number's marks: between thousands, before decimals.
number-group = ,
number-decimal = .

## Tray: Windows menu words

tray-open = Open Impulse
tray-stop = Stop all trainers
tray-overlay = Overlay
tray-quit = Quit

## Failures: a kind's words fit after "It could not be loaded:"

failure-offline = no connection
failure-server = the server did not send the file: try again later
failure-no-browser = Microsoft Edge WebView2 Runtime is not installed
failure-signed-out = signed out
failure-full = no room left
failure-not-found = not found
failure-unsupported = not supported yet
failure-setup-needed = a setting is missing: see Settings, Sources
failure-game-not-found = the game was not found
failure-launch-failed = the launcher could not start the game: the log has the details
failure-not-started = the game did not start in time: check its launcher, then try again
failure-not-running = the game was not started in time: start it yourself, then try again
failure-external-launch = this trainer works only with a game you start yourself: start it, then press Attach
failure-game-exited = the game closed before the trainer got in
failure-refused = refused
failure-elevated = the game runs as administrator: restart Impulse as administrator
failure-protected = the game's protection keeps trainers out
failure-needs-64 = the trainer needs the game's 64-bit build: start that one
failure-needs-32 = the trainer needs the game's 32-bit build: start that one
failure-load-failed = the trainer could not get into the game: the log has the details
failure-trainer-failed = the trainer did not start in the game: the log has the details
failure-restart = the game is already running: close it, then start it from here
failure-internal = something went wrong: the log has the details
failure-place = { $why }: see Settings, Sources

## Page

catalog-failed-tag = [ No catalog ]
catalog-failed = The game catalog is unavailable
catalog-failed-body = It could not be downloaded: { $why }. Impulse tries again on the next start.
trouble-network-blocked-title = Impulse is blocked from the internet
trouble-network-blocked = A firewall or antivirus blocks it (Windows error 10013). Allow Impulse.exe there, then restart Impulse.
library-filter = filter
picker-filter = game name
picker-find-filter = game, setting or action
page-search-everything = search everything
page-search-key = Ctrl K
page-add-game = Add game
page-get-on = Get on { $store }
page-add-manually = Add game manually...
home-desktop = Desktop
home-open = Open { $name }
home-hold = Hold
home-key-open = Enter
home-key-back = Esc
home-key-x = Ctrl Enter
home-key-y = Shift Enter
page-admin = Running as administrator: games run as administrator attach too
page-overlay = Overlay
page-process = Process
page-overlay-mode = Overlay mode
page-hotkeys = Hotkeys
page-inherited = { $value } · Default
page-star = Add to favorites
page-unstar = Remove from favorites
page-hide = Hide from list
page-unhide = Show in list
page-hidden = { $name } hidden from the list
page-folder = Open the game's folder
page-launcher = Open in { $launcher }
page-source = Game options
page-menu-game = Game
page-game-source = Game source
page-engines = Engines
page-tab-none = None
page-tab-mods = { $count } mods
page-tables = Tables
page-tables-yours = Your tables
page-tables-named = { $count ->
    [one] { $count } of your tables has its name. A table may not fit every game version.
   *[other] { $count } of your tables have its name. A table may not fit every game version.
}
page-tables-with-name = With its name
page-table-use = Use
page-tables-choose = Choose from your tables…
page-tables-all-yours = All your tables
page-table-used = { $name } is this game's table now
choose-title = Choose a table for { $game }
choose-filter = filter by name, file or game
choose-several = Ctrl or Shift picks several
choose-add = { $count ->
    [one] Add { $count } table
   *[other] Add { $count } tables
}
choose-first = { $name } is used now, the other waits in the game's list
choose-none = { $count ->
    [one] Your table does not match { $query }
   *[other] None of your { $count } tables matches { $query }
}
choose-none-hint = Names, files and games were searched, not what is inside a table
choose-plugin = From a plugin
page-table-import = Import table…
page-table-all = All tables
page-table-settings = Settings
page-table-remove = Remove from this game
page-table-none = No table yet
page-table-yours = Your file
page-table-removed = { $name } removed from this game
page-undo = Undo
page-table-mods = { $count } mods
page-table-wait = { $count } wait
page-as-settings = As in settings
page-custom = Custom
page-live = Live
page-active = { $active }/{ $total } active
page-idle = Idle
page-log = Log
page-hotkeys-on = Hotkeys on
page-hotkeys-off = Hotkeys off
disclaimer-title = Before you start
disclaimer-lead = Impulse is an unofficial app for your { $sources } account, not made or endorsed by { $sources }.
disclaimer-does = What Impulse does
disclaimer-does-sign-in = Signs in to your account.
disclaimer-does-ask = Gets your games, trainers and maps from { $sources }.
disclaimer-does-download = Downloads Wand's missing components only when you press Download.
disclaimer-does-local = Keeps your sign-in and settings on this PC.
disclaimer-not = What Impulse does not do
disclaimer-not-password = Save your password or send it anywhere but { $sources }.
disclaimer-not-change = Change your account or your { $sources } app.
disclaimer-not-analytics = Collect analytics or send anything about you to its developers.
disclaimer-ban-risk = Trainers and tables can get you banned in online games. Tables are for single-player. Use them at your own risk.
disclaimer-everyone = Everyone
disclaimer-account = Your { $sources } account
disclaimer-turn-off = Turn off
disclaimer-understand = I understand
first-step-engines = Engines
first-step-agree = Agree
first-step-setup = Set up
engines-title = What should Impulse run?
engines-body = Pick one or both. Settings, Sources changes it later; nothing of an engine you leave off is downloaded or shown.
engines-needs = Needs
first-overlay = Mods, maps and notes right in the game, without Alt+Tab. Settings, Overlay turns it on or off later.
first-overlay-needs = a small DLL that Impulse downloads and loads into your games. Antivirus may ask about it.
engines-both = Both: a game switches between them
first-setup-title = Set up
first-continue = Continue
first-back = Back
first-finish = Finish
first-finish-without = Finish without it
first-folder-pick = Choose its folder...
first-folder-change = Choose another folder...
first-sign-in = Sign in to { $sources }
first-signed-in = Signed in as { $name }
disclaimer-accept = I agree
disclaimer-exit = Exit
signed-out-title = Sign-in failed
signed-out-body = Impulse could not sign in to { $sources }. Make sure it is installed and signed in on this PC and that you are online, then try again. Trainers cannot load until it works.
signed-out-no-browser = Impulse reaches { $sources } through Microsoft Edge WebView2 Runtime, and it is not installed on this PC. Install it, then try again. Trainers cannot load until it works.
signed-out-get-browser = Get WebView2
signed-out-retry = Try again
signed-out-why = Reason: { $why }
signed-out-trying = Signing in…
signed-out-close = Close
signed-out-form-title = Sign in
signed-out-unofficial = Unofficial sign-in
signed-out-form-body = Impulse is not made by { $sources }. Your password goes only to { $sources } and is not kept.
signed-out-login = Email or username
signed-out-password = Password
signed-out-sign-in = Sign in
signed-out-confirm = Confirm you are human in the small window
signed-out-no-account = No account?
signed-out-sign-up = Create one
signed-out-reset = Forgot password?
signed-out-adopt = Use { $sources }'s sign-in on this PC
signed-out-or-off = Or turn it off in Settings
setup-title = Components
setup-title-missing = Missing
setup-body = Impulse needs these to sign in and run trainers.
setup-missing = Not on this PC
setup-download = Download
setup-update = Update to { $version }
setup-cancel = Cancel
setup-retry = Try again
setup-why = Reason: { $why }
setup-installing = Installing…
setup-progress = { $done } of { $total } MB
setup-progress-open = { $done } MB
setup-checking = Checking…
setup-version = Version
setup-here = On this PC
page-minimize = Minimize
page-maximize = Maximize
page-restore = Restore

## Library

library-favorites = Favorites
library-games = Games
library-hidden = Hidden
library-show-hidden = Show hidden games
library-no-match = No games match
library-filtered = { $shown } of { $total }
library-no-trainers = Hidden by the trainer filter
library-show-all = Include all games
library-add = Add
library-add-game = Add a game
library-resize = Resize the game list
library-live = Live
library-waiting = Waiting
library-outdated = May not work
library-no-trainer = No trainer
library-engine-count = { $engine } { $count }
library-menu = List options
library-actions = Game actions
library-sort = Sort
library-sort-played = Last played
library-played-on = Last played { $date }
library-sort-most = Most played
library-sort-name = Name A-Z
library-sort-name-back = Name Z-A
library-trainer-only = Only games with a trainer
library-scanning-tag = [ Scanning ]
library-scanning = Looking for installed games
library-scanning-body = Reading the game catalog and your launchers.
library-empty-tag = [ No games ]
library-empty = No installed games found
library-empty-body = Impulse looks in Steam, Epic, GOG, Ubisoft, Xbox, Rockstar, EA and Amazon Games for games it has trainers for.
library-source-own = Own .exe
library-source-show = Show in folder
library-source-add = Add .exe
library-source-change = Change .exe
library-source-remove = Remove .exe
library-source-trainer = Change trainer...
library-source-own-trainer = Its own trainer
library-source-import = Import { $name }...
library-import-pick = Choose file
library-imported = { $name } is this game's trainer now
library-held = A running game uses it
import-title = Importing { $name }
import-replace-title = Replace { $name }?
import-done = { $name } imported
import-unlinked = { $name } imported, not set as this game's trainer
import-failed = Not imported
import-replace-failed = The new file was not used
import-copied = { $done } of { $total }
import-holds = What it holds
import-wait-hint = settable once their script is on
import-hotkeys = { $count ->
    [one] 1 hotkey from the file
   *[other] { $count } hotkeys from the file
}
import-hotkeys-hint = rebind them like any trainer's
import-single = Single-player only: tables write into the game's memory.
import-many-done = { $count ->
    [one] { $done } of { $count } file imported
   *[other] { $done } of { $count } files imported
}
import-many-title = Import tables
import-many-code = { $mods }. Its code is off until you trust it
import-many-into = Into the group
import-many-here = Already in your tables, left where it is
import-many-joined = They are in { $game }'s list now.
import-many-more = Choose more files
import-many-close = Done
import-checked = { $file } was checked.
import-mods = Mods
import-added = { $count } added
import-removed = { $count } removed
import-kept = { $count } kept
import-yours = Yours
import-yours-kept = Hotkeys, pins and collections of kept mods stay
import-serves = { $count ->
    [one] It serves 1 game
   *[other] It serves { $count } games
}
import-replace = Replace
import-replaced = { $name } replaced
import-stays = { $name } stays as it was.
import-another = Choose another file
import-more = { $names } and { $count } more
sources-tables-empty = No tables yet
sources-tables-empty-hint = Import .CT files, several at once if you like, or drop them here. A table can be used for any of your games.
group-new = New group
group-new-option = New group…
group-import-into = Import into { $group }
group-your-games = Your games
group-none = No group
group-new-takes = { $count ->
    [one] { $count } table goes in
   *[other] { $count } tables go in
}
group-new-named = A group named “{ $name }”
group-new-no-game = For no game
group-new-hint = Enter makes it, Esc drops it
group-import = Import into it…
group-rename = Rename
group-game = Its game
group-ungroup = Ungroup
group-stays = Tables stay
group-joins = They join the game's list too
group-drop = { $count ->
    [one] Drop to import { $count } file here
   *[other] Drop to import { $count } files here
}
group-empty = Drop tables here
your-tables-filter = filter
your-tables-col-name = Table
your-tables-col-mods = Mods
your-tables-col-code = Code
your-tables-col-used = Used by
your-tables-col-imported = Imported
your-tables-in-use = In use
your-tables-running = Running
your-tables-use-it = Use it
your-tables-no-game = No game
your-tables-games = { $count ->
    [one] { $count } game
   *[other] { $count } games
}
your-tables-use-for = Use for a game…
your-tables-move = Move to group
your-tables-rename = Rename
your-tables-selected = { $count ->
    [one] { $count } selected
   *[other] { $count } selected
}
your-tables-delete-many = { $count ->
    [one] Delete { $count } table?
   *[other] Delete { $count } tables?
}
your-tables-delete-many-goes = Their pins, hotkeys and collections go with them. The files on your disk stay.
your-tables-shared = Games that share a table share its pins, hotkeys and collections.
sources-table-serves = serves { $games }
sources-table-serves-none = serves no game now
sources-table-replace = Replace with a newer file
sources-table-show = Show the file
sources-table-delete = Delete
sources-table-delete-title = Delete { $name }?
sources-table-delete-serves = { $count ->
    [one] It serves { $games }.
   *[other] It serves { $count } games: { $games }.
}
sources-table-delete-serves-none = It serves no game now.
sources-table-delete-goes = Its pins, hotkeys and collections go with it. The file on your disk stays.
sources-table-not-deleted = Not deleted: { $why }
sources-table-code-trusted = Trusted
sources-table-code-off = Off
sources-table-code-none = None
sources-table-code-trust = Trust its code
sources-table-code-keep-off = Keep its code off
sources-table-code-failed = Not changed: { $why }
code-title = This table runs its own code
code-cheats = Records that run it
code-more = and { $count } more
code-hint = Asked once per table. Kept off, they stay listed as not supported. Change it in Settings, Sources.
code-keep-off = Keep them off
code-trust = Trust this table
library-source-version = Version
library-version-current-latest = Latest
library-version-newest = { $date } (latest)
library-version-undated = Undated
library-version-loading = Loading...
library-version-none = No versions listed
library-version-reset = A newer trainer is out: the version you chose was reset

## Picker

picker-title = Add a game
picker-owned = More than one game matches: which one is it?
picker-unowned = No catalog game matches: find it by name
picker-in-library = { $store }  In library
picker-prompt = Select the game's .exe
picker-trainer-title = Choose a trainer
picker-trainer = Its other stores first, then by name: a trainer for another build may not fit
picker-in-use = In use
picker-find-title = Search
picker-find = Games, settings and actions · ↑ ↓ to choose, Enter to open
picker-switch = Switch to { $engine }
picker-recent = Recent
picker-none = Nothing found
add-program = Program
add-trainer = Trainer
add-change = Change
add-yes = Add
add-named-catalog = Named { $name }, from the catalog
add-named-folder = Named { $name }, from its folder
add-match-name = { $engine }: { $name }
add-match = the catalog's match
add-no-trainer = no trainer yet
add-in-library = in your library
add-find = Find it in the catalog...
add-find-hint = nothing matched: choose it by name
add-import-hint = a { $files } file you downloaded
add-none = None for now
add-none-hint = add one later on its page

## Drop

drop-import = Drop to import
drop-import-for = { $kind } for { $game }
drop-open = Open a game first
drop-busy = Stop the trainer first
drop-open-for = Then drop the { $kind } here
drop-add = Drop to add a game
drop-refused = Drop one file: { $types }

## Cheats

cheats-failed-tag = [ No data ]
cheats-failed = The cheat list is not downloaded
cheats-failed-body = It could not be downloaded: { $why }. Impulse tries again when you open the game.
cheats-filter = Search mods, paths or hotkeys
cheats-all = All
cheats-layout = Display
cheats-auto = Auto
cheats-list = List
cheats-grid = Table
cheats-collection = Collection
cheats-toggle = Toggle
cheats-reveal = Show in context
cheats-match = { $name } { $count }
cheats-state = Value / state
cheats-filter-key = Ctrl F
cheats-pinned = Pinned
cheats-kept = It is kept on disk after the first download.
cheats-notes = Read before playing
cheats-no-trainer-tag = [ No trainer ]
cheats-no-trainer = No trainer for { $game } yet
cheats-no-trainer-body = There is no trainer for this game yet. Impulse will flag it in your library as soon as one ships.
cheats-unread = No trainer for this copy of { $game }
cheats-unread-body = There is a trainer, but { $file } is missing from the game's folder or cannot be read. Check the game's files in its launcher.
cheats-unread-linux = The trainer needs the Windows version, but { $file } is missing from the game's folder or cannot be read. If you have the native Linux version, open the game's Properties > Compatibility in Steam, force Impulse or another Proton tool, and let Steam download the game again. If you already use Proton, verify the game's files.
cheats-other-store = There is none for this store yet, but its { $store } release has one. Builds can differ between stores, so it may not fit yours.
cheats-use-trainer = Use the { $store } trainer
cheats-other-trainer = Other trainer...
cheats-not-installed = Not installed · add the game to use its mods
cheats-loading-tag = [ Loading ]
cheats-loading = Loading the cheat list
# Optional selector: $count
cheats-shown = { $shown } mods
cheats-filtered = { $shown } of { $total } mods
cheats-hidden = List options · { $count } hidden
cheats-clashes = { $count ->
    [one] List options · 1 hotkey clashes
   *[other] List options · { $count } hotkeys clash
}
cheats-all-hidden = All categories are hidden
cheats-no-visible-match = No matches in visible categories
cheats-no-match = No mods match the filter
cheats-no-pinned = No pinned mods match
cheats-no-active = No active mods match
cheats-no-saved = No saved mods match
cheats-retired = Retired trainer
cheats-retired-body = It gets no more updates and may only work with older versions of the game.
cheats-refused = { $count ->
    [one] 1 mod did not apply: the trainer may not fit this game version
   *[other] { $count } mods did not apply: the trainer may not fit this game version
}
cheats-refused-body = They are marked below for this session.
cheats-refused-show = Show them
cheats-refused-all = Show all
cheats-set = Set
cheats-add = Add
cheats-apply = Apply
cheats-choose = Choose…
cheats-set-done = OK
cheats-send = Send
cheats-actions = Actions
cheats-sent = Sent
cheats-game = Game
cheats-game-tip = In the game: { $value }
cheats-sent-tip = Sent: { $value }
cheats-value = value
cheats-text = text
cheats-bytes = hex bytes
cheats-not-applied = Not applied
cheats-execute = Execute
cheats-execute-done = Applied
cheats-save = Save
# Optional selector: $count
cheats-saved = Saved { $saved }
cheats-save-tip = The mods a run leaves on come back on at the next one.
cheats-unsaved = The trainer doesn't let Save keep this mod.
cheats-never-save = Never save
cheats-never-saved = You told Save to skip this mod.
cheats-unsave = Remove from saved
cheats-reset = Reset
cheats-reset-all = Reset all
cheats-clear-saved = Clear saved
cheats-menu = List options
cheats-menu-categories = Categories
cheats-menu-keyboard = Keyboard
cheats-menu-numpad = Move numpad keys to Alt + digits
cheats-numpad-moved = { $count ->
    [one] Moved { $count } key off the numpad
   *[other] Moved { $count } keys off the numpad
}
cheats-menu-reset-hotkeys = Reset hotkeys
cheats-menu-reset-filters = Show all categories
cheats-reset-hotkeys-ask = Every key you bound for { $name } goes back to the trainer's own.
cheats-menu-unset-hotkeys = Unset all hotkeys
cheats-unset-hotkeys-ask = No key of { $name } stays bound, the trainer's own neither.
cheats-collection-empty = Empty: right-click a mod to add it, or press Edit
cheats-edit = Edit
cheats-delete = Delete
cheats-name-field = name
cheats-cancel = Cancel
cheats-name = Name
cheats-icon = Icon
cheats-color = Color
cheats-look = Color and icon
cheats-create = Create
cheats-collect-live = { $count ->
    [one] Add the mod that is on
   *[other] Add the { $count } mods that are on
}
cheats-collection-with = { $count ->
    [one] With { $count } mod
   *[other] With { $count } mods
}
cheats-edited = { $count ->
    [one] { $count } mod · game unchanged
   *[other] { $count } mods · game unchanged
}
cheats-take = Take from the game
cheats-take-tip = The mods that are on now, with their values
cheats-done = Done
cheats-only-shown = only shown
cheats-activate = Activate
cheats-turn-off = Turn off
cheats-start-first = Start the game first
cheats-delete-collection = Delete collection
cheats-delete-collection-ask = Delete { $name }? Its mods stay as they are.
cheats-collections = Collections
cheats-several = { $name } ({ $count })
cheats-leave = Remove from { $name }
cheats-new-collection = New collection
cheats-new-collection-of = New collection…
cheats-pin = Pin
cheats-unpin = Unpin
cheats-waits = Turn on { $name } first
cheats-unsupported = Not supported
cheats-on = { $count } on
cheats-unsupported-fold = { $count } not supported: { $kinds }
cheats-unsupported-count = { $count } not supported
cheats-table-title = No table for { $game }
cheats-table-drop = or drop a file on the window
cheats-table-imported = imported { $day }
cheats-table-work = { $count } work
cheats-table-wait = { $count } wait for a script

## Hotkeys

hotkeys-press-keys = Press keys
hotkeys-off = Off
hotkeys-in-game = In game
hotkeys-global = Global
hotkeys-enabled = Hotkeys
hotkeys-enabled-hint = trainer hotkeys during a run
hotkeys-works-in = Works in
hotkeys-works-in-hint = in game: only while the game is in front
hotkeys-bind-hint = Esc cancel · Bksp default · Del unset
hotkeys-bind-hint-required = Esc cancel · Bksp default
hotkeys-clash-tip = Also fires: { $names } · Right-click to fix
hotkeys-also-fires = Also fires: { $names }
hotkeys-conflict = Hotkeys: conflict
hotkeys-special = Hotkeys: block or hold enabled
hotkeys-conflict-special = Hotkeys: conflict · block or hold enabled
hotkeys-menu = Hotkey
hotkeys-change = Change keys
hotkeys-unset = Unset
hotkeys-default = Default: { $keys }
hotkeys-none = none
hotkeys-unset-other = Unset { $name }
hotkeys-block = Don't pass to the game
hotkeys-blocked-tip = The game does not get this press
hotkeys-hold = Only while held
hotkeys-held-tip = On only while held
hotkeys-blocked-held-tip = On only while held · The game does not get this press
hotkeys-app = App hotkeys
hotkeys-app-hint = the overlay's and the map's keys
hotkeys-group-pins = Map pins
hotkeys-pin-here-hint = drops a pin where you stand
hotkeys-pin-shot-hint = drops a pin where you stand, with a screenshot
hotkeys-pin-there-hint = shows where the pin would go, until you press it again
hotkeys-pin-put-hint = puts the pin where the ring is
hotkeys-reset-app = Reset app hotkeys
hotkeys-reset-app-ask = Every app hotkey goes back to its default.
hotkeys-unset-app = Unset app hotkeys
hotkeys-unset-app-ask = No app hotkey stays bound but the overlay's own.
hotkeys-button = Hotkeys
hotkeys-set-to = Set to { $value }
hotkeys-toggle-values = Toggle { $first } ↔ { $second }
hotkeys-second-value = Second value
hotkeys-add-value = Add value key
hotkeys-remove = Remove
hotkeys-bind-hint-value = Esc cancel · Del unset

## Trainer

trainer-none = No trainer
trainer-mods = { $count ->
    [one] { $count } mod
   *[other] { $count } mods
}
trainer-from = { $store } trainer
trainer-from-tip = Made for the { $store } release. Builds differ between stores, so it may not fit yours.
trainer-version = v{ $version }
trainer-version-unknown = Version unknown
trainer-not-installed = Not installed
trainer-outdated = Trainer may be outdated
trainer-outdated-body = It does not match your game's build but may still work. Trainer updates come from { $provider }, and Impulse gets them by itself.
trainer-sessions = { $count ->
    [one] { $count } session
   *[other] { $count } sessions
}
trainer-played-min = { $count } min played
# Optional selector: $count
trainer-played-hours = { $hours } h played

## Run

run-conflict-title = Use both trainers?
run-conflict-body = Mods that change the same thing can conflict. Enable just one version of each mod.
run-incompatible = These engines can’t run together.
run-first-only = Start this trainer first. It needs to launch the game.
run-needs-launch = This trainer needs to launch the game itself. That does not work on Linux.
run-switching = an engine is turning on or off, try again in a moment
run-preparing = Preparing the trainer
run-launching = Starting the game
run-waiting = Waiting for the game
run-waiting-for = Waiting for { $exe }
run-process-choose = Choose process
run-process-auto = Auto
run-process-running = Running
run-process-none = No programs with a window
run-attaching = Loading the trainer
run-stopping = Stopping the trainer
run-stop = Stop
run-launch = Launch + attach
run-play = Play
run-play-alone = Play without mods
run-attach = Attach
run-start-game = Start game
run-start-first = Start the game, then Attach
run-quit-first = Quit Impulse, start the game, then open Impulse beside it
run-running = { $exe } is running
run-enter = Enter
run-session = Session
run-last-session = Last session
run-active = Active
run-hotkeys = Hotkeys
run-idle = Trainer idle · controls unlock after launch
run-unconfirmed-title = Game updated
run-unconfirmed-body = This build is newer than the trainer supports, so some mods may not work until the trainer is updated. Play anyway?
run-unconfirmed-skip = Always play
run-ask-cancel = Cancel
run-unconfirmed-play = Play anyway
run-unconfirmed-ask = Ask on a game update
run-unconfirmed-ask-hint = ask before launching a game newer than its trainer
run-elevate-title = Game runs as administrator
run-elevate-body = Impulse has to run as administrator too to attach to it, its hotkeys and overlay included.
run-elevate-restart = Restart as administrator
run-restart-title = Close the game first
run-restart-body = This trainer works only when Impulse starts the game. Close the game, then launch it from here.
run-risk-title = This game has an anti-cheat
run-risk-body = Its files are in the game’s folder. Impulse reads the game’s memory, and its overlay may draw inside the game: an anti-cheat can ban your account for that. Play offline only. Continue at your own risk?
run-rival-wait = Waiting for { $app } to close
run-rival-close = Close { $app }
run-rival-elevated = { $app } runs as administrator: close it yourself, then launch again
run-unstopped = Mods may stay on until the game restarts
run-ended = The run stopped: { $why }

## Map

teleport-failed = Teleport failed: { $why }
map-failed-tag = [ No map ]
map-failed = The map is unavailable
map-failed-body = It could not be loaded: { $why }.
map-title = Map
map-none = No interactive map for this game
map-link = Link a map
map-unlink = Unlink map
map-own-name = Map { $number }
map-own-add = Add your own map
map-own-about = An empty grid for your own pins. It starts where you stand in the game.
map-own-create = Add map
map-own-edit = Right-click to rename or delete
map-own-rename = Map name
map-own-save = Save
map-own-delete = Delete map…
map-own-delete-title = Delete map
map-own-delete-ask = Delete { $name } with every pin on it?
map-own-waits = The map starts where you stand: go into the game with Impulse running
map-tie = Show me on this map
map-tie-start = Start the game
map-tie-look = Go into the game and look around once
map-tie-put = Drag me to where you stand
map-tie-told = Not exact? Drag the number. Then walk away
map-tie-walk = Walk away from there
map-tie-walked = { $n } of { $far } m
map-tie-next = Far enough. Drag me to where you stand now
map-tie-check = This is you. Off? Drag the marker
map-tie-loose = One place is off. Drag its number to where you stood
map-tie-mend = Fix where I am
map-untie = Stop showing me on this map
map-here = I'm here
map-here-hint = You stand at this pin: a couple of such places and the map shows you
map-link-title = Link a map
map-link-caption = Which of these titles is this game?
map-link-empty = No map source has a title by that name.
map-refresh = Refresh
map-tour = Map tour
map-data = Data
map-download-media = Download pin media…
map-download-title = Pin media
map-download-region = Download this region…
map-download-whole = Entire map
map-download-pictures = Previews & originals
map-download-videos = Videos
map-download-cached = Cached
map-download-missing = { $count } unavailable
map-download-budget = Available
map-download-estimate = Est. size
map-download-unknown = Unknown
map-download-rate = Speed
map-download-eta = Time left
map-download-parallel = Parallel downloads
map-download-volume = { $size } / ~{ $total }
map-download-speed = { $size }/s
map-download-seconds = ~{ $n } s
map-download-minutes = ~{ $n } min
map-download-hours = ~{ $n } h
map-download-empty = No pin media left to download
map-download-progress = Files: { $done } / { $total }
map-download-percent = { $percent }%
map-download-failed = Couldn’t download: { $count }
map-download-full = Download limit reached. Check cache space before resuming.
map-download-hint = Keep the map open. You can resume later.
map-import-from = Import from { $source }
map-loading-tag = [ Loading ]
map-loading = Loading the map
map-loading-body = Pins and tiles are kept on disk after the first time.
map-search = find a place, a group, a word
map-search-in = find here
map-search-key = Ctrl F
map-search-clear = Clear the search
map-unfinished = Still being mapped: pins may be missing or move.
map-view = View
map-view-everything = Everything
map-view-nothing = Nothing
map-view-custom = Custom
map-view-count = { $view } ({ $count })
map-my-views = My views
map-view-save-current = Save current as view…
map-view-rename = Rename
map-view-delete = Delete
map-view-changed = You changed this view
map-view-reset = Reset
map-view-update = Update
map-view-save-new = Save as new…
map-view-show-only = Show only this
map-view-show-all = Show everything
map-view-save = Save view
map-view-rename-title = Rename view
map-view-name = Name
map-view-cancel = Cancel
map-view-keeps = What it keeps
map-view-groups = Groups on the map
map-view-found = Found filter
map-view-all = All
map-view-none = None
map-view-some = { $names } ({ $shown } of { $all })
map-view-kept = Kept per map, on this computer.
map-found = Found
map-found-count = Found
map-found-in = Found · { $group }
map-found-percent = · { $percent }%
map-mark-found = Mark as found
map-mark-all-found = Mark all as found
map-clear-found = Clear found
map-bulk-mark = Mark { $name } as found?
map-bulk-clear = Clear found marks from { $name }?
map-results-groups = Groups
map-results-list = Places
map-manage-groups = Show hidden and empty groups
map-results-only = Show matching groups only
map-unfound = Unfound
map-back = Back to all groups
map-on-map = On map
map-teleport = Teleport
map-teleportable-only = Teleportable only
map-teleport-here = Teleport here
map-autofind = Auto-mark found
map-autofind-help = Counts height too. By a pin with no known height, stay 2 seconds. Your own pins are left to you
map-autofind-within = Distance
map-teleport-height = Teleport height
map-teleport-height-hint = Added to the height of a teleport to the map's pins and points, in the game's units
map-pin-here = Pin here
map-pin-shot = Pin here with a shot
map-pin-there = Pin where you look
map-pin-put = Put the pin there
map-confirm-teleport = Confirm teleport
map-delete-pin = Delete pin
map-delete-pin-hint = Removes it from My pins
map-confirm-delete = Confirm delete
map-confirm-delete-hint = Press again to delete it for good
map-add-pin = Add my pin here
map-my-pin = My pin
map-my-pins = My pins
# Optional selector: $count
map-pin-name = My pin { $number }
map-name-field = name this pin
map-note-field = a note
map-no-pins = Right click the map to add one.
map-group = Group
map-group-none = No group
map-group-pick = Choose a group
map-group-search = Find a group
map-built-in = Built in
map-my-map = My map
map-mine = Mine
map-group-new-in = New group in { $category }…
map-category-new = New category…
map-group-new = New group
map-group-name = Name
map-group-category = Category
map-category-name = New category's name
map-group-color = Color
map-group-color-follows = The category's
map-group-cancel = Cancel
map-group-save = Save group
map-icon = Icon
map-icon-pick = Choose an icon
map-icon-search = Find an icon
map-icon-default = Default
map-icon-upload = Upload…
map-my-icons = My icons
map-my-icon = My icon
map-regions = Regions
map-layer-regions = Regions
# Optional selector: $count
map-places = { $places ->
    [one] { $places } place
   *[other] { $places } places
}
map-no-matches = Nothing matches. Try a group or a shorter word.
map-empty-view = No places match this view.
map-show-more = Show { $count } more
map-nearby = Nearby
map-copy = Copy
map-copied = Copied
map-hide-group = Hide all { $group } on the map
map-hide-group-hint = Use the eye in Groups to show hidden groups
map-this-pin = This pin
map-pin-hide = Hide this pin
map-pin-hide-hint = Off the map and out of the counts
map-pin-unhide = Show this pin
map-pin-unhide-hint = Back on the map and in the counts
map-pin-copy = Make my own copy
map-pin-copy-hint = Hides the original and puts your copy in its group
map-add-media = Add media
map-media-remove = Remove
map-hidden-pins = Hidden pins
map-pin-drag = Alt + drag moves it
map-video = Video
map-video-no-av1 = Windows needs a free extension to play AV1 video
map-video-get-av1 = Get AV1 Video Extension
map-photo = Photo
map-layer-labels = Place names
map-layer-clusters = Group close pins
map-layer-mini-clusters = On the minimap too
map-layer-rises = Heights nearby
map-axis-x = X
map-axis-y = Y
map-axis-z = Z
map-open = Open map
map-sidebar = Toggle sidebar
map-media = Media
map-follow = Follow player
map-zoom-in = Zoom in
map-zoom-out = Zoom out
map-layers = Layers
map-style = Map style
map-show-on-map = Show on map
map-player = Player
map-player-accent = Theme accent
map-player-size = Size
map-player-small = Small
map-player-medium = Medium
map-player-large = Large
map-player-shape = Shape
map-player-crosshair = Crosshair
map-player-arrow = Arrow
map-player-dot = Dot
map-player-cone = Heading cone
map-player-cone-off = Off
map-player-cone-short = Short
map-player-cone-long = Long
map-more = More
map-keys-game = With the game in front
map-pin-off = Start the game to pin where you stand
map-follow-off = Start the game to follow
map-teleport-off = Start the game to teleport
map-teleport-no-height = The trainer has not told your height
map-this-spot = This spot
map-pin-name-new = My pin { $number }
map-teleported = Teleported
map-pin-deleted = Pin deleted
map-imported = Imported
map-import-counts = Found { $found } · new pins { $added } · updated { $updated }
map-import-failed = Not imported: { $why }
map-pack-export = Export pack…
map-pack-import = Import pack…
map-pack-export-title = Export pack
map-pack-import-title = Import pack
map-pack-name = Name
map-pack-author = Author
map-pack-description = Description
map-pack-holds = What it holds
map-pack-counts = Pins { $pins } · groups { $groups } · categories { $categories } · hidden { $hidden }
map-pack-size = Size about { $size }
map-pack-with-progress = With my progress
map-pack-with-views = With my views ({ $count })
map-pack-views = Views { $count }
map-pack-take-progress = With its progress (found only adds)
map-pack-save = Export…
map-pack-take = Import
map-pack-restore = Restore
map-pack-cancel = Cancel
map-pack-pick = Choose a pack
map-pack-file = Map pack
map-pack-saved = Pack exported
map-pack-not-saved = Not exported: { $why }
map-pack-taken = Pack imported
map-pack-restored = My map restored
map-pack-unreadable = Not a pack, or a damaged one
map-pack-by = By { $author } · revision { $revision }
map-pack-revision = Revision { $revision }
map-pack-elsewhere = This pack is for { $map }: open that map to import it.
map-pack-own = Your own map: My map goes back to this version.
map-pack-newer = Updates the one you have (revision { $revision }).
map-pack-older = Older than the one you have (revision { $revision }).
map-pack-same = You have this revision already.
map-pack-remove = Remove pack
map-pack-remove-again = Press again to remove
map-pack-not-removed = Not removed: { $why }
map-pack-pin-copy-hint = Yours to change; this one stays in its pack
map-pin-show-anyway = Show anyway
map-pin-show-anyway-hint = Back on the map, though a pack hides it
map-pin-hidden-by = Hidden by { $who }
map-hidden-by-you = you
map-actions = Actions
map-group-new-here = New group here…
map-show-all = Show all
map-hide-all = Hide all
map-group-show = Show on map
map-group-hide = Hide on map
map-mark-unfound = Mark as not found
map-group-edit = Edit group…
map-group-edit-title = Edit group
map-group-delete = Delete group…
map-group-delete-title = Delete group
map-group-delete-ask = Delete { $name }? Its pins stay, in My pins.
map-category-edit = Edit category…
map-category-new-title = New category
map-category-edit-title = Edit category
map-category-save = Save category
map-category-delete = Delete category…
map-category-delete-title = Delete category
map-category-delete-ask = Delete { $name } and its groups? Their pins stay, in My pins.
map-pin-delete = Delete pin…
map-pin-delete-ask = Delete { $name } for good?
map-delete = Delete
map-pack-turn-on = Turn on
map-pack-turn-off = Turn off
map-pack-remove-menu = Remove pack…
map-pack-remove-ask = Remove { $name }? Your found marks on its pins stay.
map-pack-remove-yes = Remove
map-fold-all = Fold all
map-unfold-all = Unfold all
map-new = New
map-list-which = Which pins
map-list-all = All
map-list-from-packs = From packs
map-pack-details = Details…
map-pack-compare = Compare on map
map-compare-original = Original
map-compare-with-packs = With packs
map-pack-changes = What this pack changes
map-pack-added = Added
map-pack-hidden = Hidden
map-pack-replaced = Replaced by its copies
map-pack-files = Files
map-pack-in-group = { $category } / { $group }
map-pack-groups-pins = { $groups ->
    [one] 1 group
   *[other] { $groups } groups
} · { $pins ->
    [one] 1 pin
   *[other] { $pins } pins
}
map-pack-pins = { $count ->
    [one] 1 pin
   *[other] { $count } pins
}
map-pack-files-count = { $icons ->
    [one] 1 icon
   *[other] { $icons } icons
} · { $media ->
    [one] 1 media file
   *[other] { $media } media files
}
map-with-key = { $name } ({ $key })
map-keys-map = In the map
map-find = Search
map-sidebar-key = Ctrl B
map-follow-key = F
map-found-key = M
map-teleport-key = T
map-media-turn = Switch media
map-media-turn-key = Shift ← →
map-turn = Turn the map
map-turn-key = Q E · Ctrl or wheel drag
map-north = North up
map-north-key = N
map-route-track = Track
map-route-track-key = R
map-route-stop-tracking = Stop tracking
map-route-next = Next unfound
map-route-nearest = Track nearest unfound
map-sort = Sort
map-sort-default = Default
map-sort-nearest = Nearest
map-route-stop = Stop
map-route-off = Start the game to track.
map-route-waiting = Waiting for your position
map-side-n = N
map-side-ne = NE
map-side-e = E
map-side-se = SE
map-side-s = S
map-side-sw = SW
map-side-w = W
map-side-nw = NW

## Overlay

overlay-dock-mods = Mods
overlay-dock-map = Map
overlay-dock-session = Session
overlay-dock-minimap = Minimap
overlay-dock-nearby = Nearby
overlay-dock-toasts = Notifications
overlay-dock-hide = { $dock }: hide
overlay-dock-full = Full screen
overlay-dock-restore = Exit full screen
overlay-nearby-sample-name = Sample pin
overlay-nearby-sample-group = Its group
overlay-nearby-sample-note = The pin's description shows here, two lines at most.
overlay-nearby-picture = Show picture
overlay-nearby-description = Show description
overlay-nearby-hotkey = Show hotkeys
overlay-nearby-hide-after = Popup hides after
overlay-nearby-never = Never
overlay-nearby-seconds = { $n } s
overlay-nearby-radius = Radius
overlay-nearby-metres = ~{ $n } m
overlay-minimap-tag = [ Minimap ]
overlay-no-live-map = No live map
overlay-no-live-map-hint = It follows you while a trainer that can place you runs in a game with a map.
overlay-ready = Overlay ready
overlay-ready-open = Press to open
overlay-pin-saved = Pin saved
overlay-mod-changed = Mod changed
world-focus = Pin in your sights
world-editing = Moving a pin
world-found = Mark found
world-unfound = Unfound
world-track = Track
world-edit = Move
world-left = Left
world-right = Right
world-up = Raise
world-down = Lower
world-far = Farther
world-near = Closer
world-fast = Faster
world-save = Save
world-confirm = Press again to delete
world-deleted = Pin deleted
world-retry = Map not ready. Try again
world-found-help = marks the pin in your sights found, again to undo
world-track-help = follows the pin in your sights, again to stop
world-travel-help = takes you to the pin in your sights
world-edit-help = moves a pin of your own without opening the map
world-on-map-help = opens the overlay's map on the pin in your sights
world-side-help = by 10 cm
world-height-help = by 10 cm
world-depth-help = by 10 cm along the ground
world-fast-help = hold for steps of 1 m
world-save-help = keeps the new place
world-cancel-help = leaves the pin where it was
world-delete-help = press twice
world-sidebar-key = Ctrl P
world-off = See the map's pins in the game itself, each with its name and distance.
world-turn-on = Turn on
world-show = Show pins
world-show-help = shows the pins in the game, or hides them
world-style = Look
world-style-round = Round
world-style-flag = Flag
world-style-icon = Icon
world-style-diamond = Diamond
world-solid = 3D
world-solid-medal = Medal
world-solid-beacon = Beacon
world-solid-chevrons = Chevrons
world-size = Size
world-dynamic = Smaller with distance
world-grouping = Group pins
world-walls = Behind walls
world-walls-help = How much of a pin shows. 100% turns fading off
world-menus = Hide in menus
world-density = Density
world-few = Few
world-normal = Normal
world-everything = Everything
world-shortcuts = Keys at the pin
world-game = This game
world-distant = Far
world-medium = Medium
world-tracked = Tracked
world-camp = Camp
world-look = See in the game
world-look-back = Back to the overlay
world-names = Labels
world-names-sights = In sights
world-names-near = Near
world-names-all = All
world-brief = Distance only
world-keys-bar = Bar
world-keys-wheel = Wheel
world-wheel = Pin wheel
world-wheel-help = hold over a pin, point at an action, let go
world-hold = Only while CTRL+SHIFT is held
world-moving = Moving { $name }
world-moved = { $along } m along, { $up } m up
world-names-help = Near is within 20 m
world-level-help = They stand at your own height
world-aim-help = If your character covers the centre
world-behind-help = Auto learns it as you stand still and look around. Set it if your arrow is off
overlay-world = Pins in the world
overlay-world-radius = Radius
overlay-world-most = Pins at once
overlay-world-heightless = Pins with no height
overlay-world-aim = Look above the middle
overlay-world-behind = Camera behind you
overlay-world-behind-auto = auto
overlay-world-behind-told = Camera { $n } m behind you
overlay-world-find = Find again
overlay-world-needs = Camera: needs a trainer or a map that shows you
overlay-world-waits = Camera: waits for the game
overlay-world-looks = Camera: being looked for
overlay-world-sees = Camera: found
overlay-world-unfound = Camera not found
overlay-world-off = Pins in the world are off
overlay-world-unfound-help = { $key } → Map → Pins in the world
overlay-world-turn = Look around for a few seconds
overlay-world-found = Camera found
overlay-world-tie = Show where you stand
overlay-tie-far = Far enough
overlay-world-aiming = { $key } cancels
overlay-world-nowhere = Nothing to pin there
overlay-world-inside = Needs the In-game overlay mode
overlay-world-no-depth = Does not work in this game
overlay-mod-refused = Not applied
overlay-collection-on = { $count ->
    [one] { $count } mod on
   *[other] { $count } mods on
}
overlay-toasts-show-for = Show for
overlay-toasts-sample-map = Sample map
overlay-toasts-sample-mod = Sample mod
overlay-mods-numbers = Show numbers
overlay-mods-hotkeys = Show hotkeys
overlay-mode = Mode
overlay-mode-hint = in-game: inside the game's picture where possible; the game keeps the focus
overlay-mode-over = Over the game
overlay-mode-in-game = In-game
overlay-dll = In-game overlay
overlay-dll-downloading = downloading...
overlay-dll-missing = downloads the first time a game needs it
overlay-dll-failed = not downloaded, { $why }
overlay-dll-downloaded = Overlay downloaded
overlay-dll-updated = Overlay updated
overlay-dll-note = Antivirus may ask about it
overlay-unavailable = In-game overlay unavailable
overlay-unavailable-body = Looks like the in-game overlay isn't available for this game under Proton. Use the remote panel instead: on your phone, or in the Steam overlay's browser (Shift+Tab).
overlay-other-gpu = Impulse and the game run on different GPUs. To use In-game, choose the game's GPU for Impulse in Windows graphics settings.
overlay-unavailable-off = Disable overlay for this game
overlay-unavailable-ok = OK
overlay-hotkey = Hotkey
overlay-hotkey-hint = keyboard or mouse, only while the game is in front
overlay-minimap-hotkey = Minimap hotkey
overlay-minimap-hotkey-hint = shows or hides the minimap
overlay-zoom-in-hotkey = Minimap zoom in
overlay-zoom-in-hotkey-hint = zooms the minimap in
overlay-zoom-out-hotkey = Minimap zoom out
overlay-zoom-out-hotkey-hint = zooms the minimap out
overlay-mark-nearby-hotkey = Mark nearby found
overlay-mark-nearby-hotkey-hint = marks the Nearby pin found
overlay-show-nearby-hotkey = Show nearby on map
overlay-show-nearby-hotkey-hint = opens the overlay's map on the Nearby pin
overlay-teleport-nearby-hotkey = Teleport to nearby
overlay-teleport-nearby-hotkey-hint = moves you to the Nearby pin where the trainer can
overlay-teleport-back-hotkey = Teleport back
overlay-teleport-back-hotkey-hint = moves you back to where you were before the last teleport
overlay-track-next-hotkey = Track next unfound
overlay-track-next-hotkey-hint = tracks the nearest unfound pin, and the next one on each press
overlay-dock-tracking = Tracking
overlay-tracking-sample = Press Track on a pin to follow it here
overlay-teleported-back = Where you were
overlay-back = Back
overlay-settings = Overlay settings
overlay-heading-up = Minimap turns with you
overlay-minimap-nearby = Highlight the Nearby pin
overlay-exclusive-title = Exclusive fullscreen
overlay-exclusive-body = This game runs in exclusive fullscreen, where the overlay may not show and the game may minimize. For the best result, switch the game to borderless windowed in its video settings.
overlay-exclusive-chip = Exclusive fullscreen: switch the game to borderless
overlay-exclusive-skip = Don't show again
overlay-exclusive-ok = OK
overlay-exclusive-ask-hint = ask before opening over exclusive fullscreen

## Settings

settings = Settings
settings-find = Search settings
settings-find-none = No setting matches
settings-appearance = Appearance
settings-sources = Sources
settings-overlay = Overlay
settings-hotkeys = Hotkeys
settings-app = App
settings-resources = Resources
settings-sync = Sync
settings-plugins = Plugins
settings-about = About
sources-account = Account
sources-signed-in = Signed in
sources-signed-out = Not signed in
sources-signed-out-hint = Trainers and maps need it.
sources-signing-in = Signing in...
sources-sign-out = Sign out
sources-sign-out-failed = Not signed out, { $why }
sources-off-kept = When off, its trainers are gone from every game. What you made with them is kept.
sources-last-on = One engine stays on
sources-held = Stop the run first
accent = Accent
accent-hint = Highlights selections and active controls
sidebar = Sidebar
sidebar-hint = Leading item of a game row
sidebar-number = Number
sidebar-thumbnail = Thumbnail
badges = Badges
badges-hint = A game's trainers with two engines on
badges-text = Text
badges-dots = Dots
badges-hidden = Hidden
panels = Panels
panels-hint = Map and session over the mods, or beside them
panels-top = Top
panels-side = Side
banner = Game banner
banner-hint = The game's art behind its title
language = Language
language-hint = the language of Impulse's own texts
language-system = System
language-option = { $name } ({ $percent }%)
language-override = Override
language-folder = Open folder
language-folder-tip = Open the locales folder for translation files
language-export = Export
language-export-tip = Write this language's file to translate what it lacks, without overwriting
language-reload = Reload
language-reload-tip = Reload translation files from disk
close-to-tray = Close to tray
close-to-tray-hint = the close button hides Impulse; quit from the tray icon
hide-from-capture = Hide from capture
hide-from-capture-hint = screenshots, recordings and streams show no Impulse window
hide-from-capture-inside = hides the window only: the in-game overlay is still captured
proxy = Proxy
proxy-hint = for downloads, updates and Drive; empty follows the system's
proxy-placeholder = host:port
proxy-refused = Not a proxy address: the last one stays in use
folder-path = path to the folder
folder-select = Select the folder
folder-choices = Found folders
settings-sounds = Sounds
sounds-toggle-on = Switched on
sounds-toggle-on-hint = a rising tone when a mod turns on
sounds-toggle-off = Switched off
sounds-toggle-off-hint = a falling tone when a mod turns off
sounds-slider = Sliders
sounds-slider-hint = a tick for each step; plays often while you drag
sounds-number = Numbers
sounds-number-hint = a tick when a value changes
sounds-button = Buttons
sounds-button-hint = a click when a button mod is applied
sounds-selection = Choices
sounds-selection-hint = a tone when another option is picked
sounds-rejected = Mod not applied
sounds-rejected-hint = a tone when the trainer refuses a change
sounds-listen = Listen
sounds-choose = Pick a WAV file to play instead
sounds-reset = Back to the built-in sound
sounds-refused = not a WAV file, or over 1 MB
sounds-prompt = Pick a WAV file

## Look

look-preset = Presets
look-preset-hint = Load or save a look
look-preset-default = Default
look-preset-hud = Acid HUD
look-preset-web = Web
look-preset-winter = New Year
look-name = Name
look-save = Save
look-rename = Rename
look-delete = Delete
look-refused-name = Give it a name
look-refused-full = Too many saved looks: delete one
look-refused-big = Too large to save
look-accent-auto = Auto
look-mode = Mode
look-mode-hint = Dark or light
look-mode-dark = Dark
look-mode-light = Light
look-style = Style
look-style-hint = Soft, or a HUD's capitals and frames
look-style-soft = Soft
look-style-hud = HUD
look-surface = Surface
look-surface-hint = How panels sit over the page
look-surface-flat = Flat
look-surface-subtle = Subtle
look-surface-glass = Glass
look-stage = Background
look-stage-hint = What lies behind everything
look-stage-plain = Plain
look-stage-clean = Clean
look-stage-noisy = Noisy
look-stage-grid = Grid
look-stage-image = Image
look-stage-video = Video
look-stage-snow = Snow
look-media = File
look-media-none = No file
look-media-choose = Choose file
look-blur = Blur
look-blur-hint = Over the picture, in px
look-fps = Max fps
look-fps-hint = Frames a second the video draws
look-dim = Dim
look-dim-hint = How much of the page's color covers it
look-density = Density
look-density-hint = How much room a control takes
look-density-compact = Compact
look-density-comfortable = Comfortable
look-density-spacious = Spacious
look-motion = Motion
look-motion-hint = How much of the interface moves
look-motion-none = None
look-motion-reduced = Reduced
look-motion-full = Full
look-speed = Scroll speed
look-speed-hint = How far the mouse wheel goes. 100% is as set in Windows
look-smooth = Smooth scrolling
look-smooth-hint = Mouse wheel glide with Full motion (0 = off)
look-theme = Theme
look-layout = Layout
look-color = Color
look-details = Details
look-advanced = Advanced
look-lightness = Accent lightness
look-lightness-hint = How light the picked color is
look-chroma = Accent chroma
look-chroma-hint = How vivid it is
look-hue = Accent hue
look-hue-hint = Where it sits on the color wheel
look-contrast = Contrast
look-contrast-hint = How strongly text and strokes stand off
look-ground = Ground
look-ground-hint = The page's lightness
look-lift = Lift
look-lift-hint = How far panels stand off the page
look-pop-lift = Pop lift
look-pop-lift-hint = The same for menus and dialogs
look-tint = Tint
look-tint-hint = The accent's hue in the greys
look-veil = Veil
look-veil-hint = Its own color over what is behind it
look-frost = Frost
look-frost-hint = The blur behind it, in px
look-pop-veil = Pop veil
look-pop-veil-hint = The same for menus and dialogs
look-pop-frost = Pop frost
look-pop-frost-hint = And their blur
look-lens = Lens
look-lens-hint = How far the edge bends what is behind
look-radius = Radius
look-radius-hint = How round the corners are, in px
look-text = Text size
look-text-hint = Body text, in px
look-nose = Nose
look-nose-hint = A pop points at its target
look-font = Interface font
look-mono = Mono font
look-font-default = Default
look-font-list = Installed fonts
look-colors = Colors
look-colors-hint = #RRGGBB, empty to derive
look-color-page = Page
look-color-text = Text
look-color-success = Success
look-color-warning = Warning
look-color-danger = Danger
look-color-info = Info
look-color-unset = Derived
look-file = Theme file
look-file-hint = The look as JSON
look-copy = Copy JSON
look-paste = Paste JSON
look-reset = Reset

## Remote

remote = Remote panel
remote-open = Remote panel: control Impulse from a phone
remote-switch = Phone access
remote-hint = control Impulse from a phone on this network
remote-map-media = Share map photos
remote-map-media-hint = let paired devices see photos on personal and pack pins
remote-address = Address
remote-address-hint = scan it with the phone; the code pairs once and renews every 5 minutes
remote-copy-link = copy the pairing link
remote-failed = no network address to listen on
remote-network = Network
remote-network-hint = the one the phone is on
remote-network-auto = Automatic
remote-network-auto-on = Automatic ({ $network })
remote-network-adapter = { $adapter } · { $address }
remote-network-lost = Not on this PC now
remote-network-lost-on = Not on this PC now: serving on { $network }
remote-devices = Devices
remote-devices-hint = paired phones and browsers; a revoked one is signed out at once
remote-no-devices = no device yet
remote-device = device { $number }
# $client: the app or browser it paired through, by its own name (Chrome, Impulse).
remote-device-via = { $client } · device { $number }
remote-unknown-device = Browser
remote-revoke = Revoke
remote-trust = plain HTTP: anyone on this network can watch it. Trusted networks only.
remote-blocked = Windows Firewall blocks phones
remote-blocked-body = Allow Impulse on private networks: Windows asks for administrator rights.
remote-allow = Allow in firewall
remote-allowing = Waiting for Windows
remote-allow-failed = The firewall rule was not added: see the log.
remote-public = This network is Public
remote-public-body = Windows blocks phones on a Public network: make it Private if you trust it.
remote-network-settings = Network settings
remote-app = Impulse for Android
remote-app-body = Scans the code and keeps the screen on
remote-app-get = Get the app
remote-tips = If the phone does not connect
remote-tip-network = The phone must be on this PC's network: not on mobile data, a guest Wi-Fi or a VPN.
remote-tip-firewall = Windows Firewall can block Impulse without asking, mostly on a Public network: make this network Private, or allow Impulse in Windows Security > Firewall & network protection > Allow an app through firewall.
remote-tip-isolation = Some routers keep Wi-Fi devices apart (AP or client isolation): turn it off, or try another network.
remote-tip-tailscale = With Tailscale on both devices, choose its address under Network.
remote-note-changed = The list changed: try again.
remote-note-not-live = Start the game first.
remote-note-unsaved = The map setting changed, but the PC couldn't save it. Try again.
remote-note-busy = Another run is on, or the trainer is not there yet.
remote-start-busy = Another run is on.
remote-start-not-installed = Not installed on this PC.
remote-start-no-trainer = The trainer is not loaded yet.
remote-start-not-running = Start the game on the PC first.
remote-run-ended = The run stopped: { $why }. Mods may stay on until the game restarts.

## Plugins

plugins-install = Install
plugins-install-hint = a folder or .zip with a manifest.json; you approve its access first
plugins-folder = Choose a folder
plugins-zip = Choose a .zip
plugins-pick-folder = Select the plugin's folder
plugins-pick-zip = Select the plugin's .zip
plugins-safe = Plugins are off for this start
plugins-access = Permissions
plugins-items = Contributions
plugins-upgrade = Made for another version of Impulse
plugins-upgrade-hint = Install it again to get one that works here. Your settings stay.
plugins-none = No plugins yet
plugins-approve-title = Install { $name } { $version }?
plugins-replaces = replaces version { $version }
plugins-hosts = Fetches from
plugins-links = Opens links to
plugins-no-hosts = nothing
plugins-new = New
plugins-sandbox = Check the requested access. A plugin can send data it reads to the listed hosts. Install only plugins you trust.
plugins-approve = Approve
plugins-cancel = Cancel
plugins-version = version { $version }, keeps { $size }
plugins-remove = Remove
plugins-storage = Saved data: { $size }. Disable the plugin to clear its data.
plugins-clear-storage = Clear
plugins-first = Move to front
plugins-value = value
plugins-progress = Progress
# A part and the plugin that adds it: "Try counter, from Boss timers".
plugins-from = { $part }, from { $plugin }
# The head over what plugins add to a menu or a search.
plugins-group = From plugins
plugins-part-menu = { $part }: what adds it, move, turn off
# The head over a plugin's name: this part is added by it.
plugins-part-by = Added by
plugins-part-late = It did not answer in time
plugins-part-failed = It ran into an error
plugins-part-at = At { $time }.
plugins-part-at-own = At { $time }. Impulse's own card can stand in.
plugins-part-old = These numbers are from { $time }
plugins-part-old-late = The last try to refresh them ran past its time.
plugins-part-old-failed = The last try to refresh them failed.
plugins-part-refused = { $plugin } could not do that now
plugins-try-again = Try again
plugins-use-own = Use Impulse's own
plugins-see-why = See why
plugins-turn-off = Turn off
plugins-move-up = Move { $name } up
plugins-move-down = Move { $name } down

## Resources

media-pictures = Pictures
media-pictures-hint = game art and pin pictures
media-tiles = Map tiles
media-tiles-hint = the ground of the maps you opened
media-videos = Videos
media-videos-hint = pin clips
resources-reading = Reading sizes...
resources-in-use = In use
resources-in-use-hint = everything Impulse keeps on this PC
resources-clear = Clear
resources-on-restart = On restart
resources-clears-on-restart = Clears on restart
resources-clear-caches = Clear all caches
resources-clear-caches-hint = your data below stays
resources-clear-all = Clear all
resources-limit = Media limit
resources-limit-hint = past it, the media unused longest goes
resources-limit-500m = 500 MB
resources-limit-1g = 1 GB
resources-limit-2g = 2 GB
resources-limit-5g = 5 GB
resources-limit-10g = 10 GB
resources-limit-none = None
resources-kept = Kept
resources-progress = Map progress
resources-progress-hint = found pins and your own pins
resources-synced = synced
resources-hotkeys = Hotkeys
resources-hotkeys-hint = the keys you bound
resources-logs = Logs
resources-logs-hint = two files at most, read by Log
resources-reset = Reset
resources-reset-title = Reset hotkeys
resources-reset-ask = Every key you bound goes back to the trainer's own.
resources-data-folder = Data folder
resources-open = Open
resources-map-delete = Delete
resources-map-shown = On screen
resources-delete-title = Delete this map's data?
resources-delete-ask = { $name }: what you found, your pins, groups and packs go from this PC.
resources-unused = Unused pictures and clips
resources-unused-hint = no pin points at them
resources-clean-up = Clean up
resources-bytes = { $size } B
resources-kilobytes = { $size } KB
resources-megabytes = { $size } MB
resources-gigabytes = { $size } GB
resources-terabytes = { $size } TB
uninstall-title = Uninstall Impulse
uninstall-hint = the app and everything it keeps on this PC
uninstall = Uninstall
uninstall-body = Impulse closes and removes itself with everything it keeps on this PC. You can't undo this.
uninstall-data = Your maps, hotkeys, settings, sign-ins and downloads
uninstall-app = The app
uninstall-rule = Remove the firewall rule of the remote panel
uninstall-rule-hint = Windows asks for your permission.
uninstall-drive = Clear the copy in Google Drive
uninstall-drive-hint = Sync stops on your other PCs too. What they already have stays there.
uninstall-stays = Your games, their saves and Wand are not touched.
uninstall-step-copy = Getting ready...
uninstall-step-rule = Waiting for Windows...
uninstall-step-drive = Clearing Google Drive...
uninstall-denied = Windows does not let Impulse remove its own file. Start Impulse as administrator and try again.
uninstall-failed = Impulse could not start its removal. Nothing on this PC was removed.
uninstall-rule-declined = The firewall rule needs your permission. Try again, or untick it to leave it.
uninstall-rule-failed = The firewall rule could not be removed. Untick it to leave it.
uninstall-drive-failed = Google Drive was not cleared completely. Try again, or untick it to leave what is still there.
uninstall-in-use = Something still uses a file of Impulse. Close the games you played with it and press Retry. Cancel leaves the rest where it is.

## Log

log-title = Log
log-error = Error
log-warn = Warn
log-info = Info
log-debug = Debug
log-filter = filter log
log-follow = Follow
log-copy-all = Copy all
log-copy = Copy { $count }
log-copied = Copied
log-clear = Clear
log-folder = Folder
log-detail-empty = Click a row to read and select the full record

## About

about-version = Version { $version }
about-tagline = Free and open source
about-intro = Impulse is built by one person in their spare time. It is free and open source. A star, a bug report or a coffee is what keeps it going.
about-github = GitHub
about-github-hint = the code and the releases; a star helps others find it
about-star = Star
about-discord = Discord
about-discord-hint = questions, game and feature requests, chat
about-join = Join
about-bug = Found a bug?
about-bug-hint = what happened and what you expected; the Log helps
about-report = Report
about-support = Support Impulse
about-support-hint = free and open source; a coffee funds the next update
about-coffee = Buy a coffee
about-contact = Contact
about-contact-hint = anything else, or something private: { $address }
about-email = Email

## Updates

update-title = Updates
update-state-idle = version { $version }
update-state-current = you are on the latest version, { $version }
update-state-checking = checking for updates...
update-state-available = version { $version } is available
update-state-available-unreached = version { $version } is available, but the release feed could not be reached
update-state-downloading = downloading { $version }...
update-state-ready = { $version } is ready: restart Impulse to install it
update-state-permission = { $version } is ready. Press Restart now, and Windows asks for your permission to install it.
update-check-failed = could not reach the release feed
update-install-failed = the update could not be installed
update-check = Check now
update-changelog = Changelog
update-channel = Update channel
update-channel-hint = pre-releases come sooner, less tested; stable never downgrades
update-channel-stable = Stable
update-channel-pre = Pre-release
update-auto = Check for updates
update-auto-hint = at start and every few hours; nothing about you is sent
update-title-available = Update available
update-title-new = What's new in { $version }
update-from-to = from { $current } to { $latest }
update-later = Later
update-restart = Restart now
update-close = Close
update-busy = a trainer is running: the update installs when you quit Impulse
update-at-quit = the update installs when you quit Impulse
update-no-notes = no release notes
update-chip-available = Update { $version }
update-chip-downloading = Downloading...
update-ask-title = Restart to update to { $version }?
update-ask = Otherwise it installs when you quit Impulse.
update-ask-permission = Only an administrator can change the folder Impulse is in, so Windows asks for your permission. Move Impulse.exe to another folder, and updates install by themselves.
update-changelog-hint = what changed in every release
update-open = Open

## Help

help = Help
help-filter = search help
help-tour = Tour
help-no-match = Nothing matches: ask on Discord
tour-next = Next
tour-done = Done
tour-back = Back
tour-skip = Skip step
tour-exit = End tour
tour-missing = It is not on screen: skip this step or end the tour.
tour-onboarding-title = Getting started
tour-onboarding-keywords = start first basics overview where tour welcome
tour-onboarding-search = Find any game with a trainer here, or press Ctrl K anywhere.
tour-onboarding-search-own = Find your games here, or press Ctrl K anywhere.
tour-onboarding-add = A game missing from the list? Add it here by its executable.
tour-onboarding-links = Join our Discord to keep up with the news, report bugs on GitHub, or support Impulse by becoming a sponsor.
tour-onboarding-log = Something went wrong? The log here shows why. Please attach it when you open an issue.
tour-onboarding-hotkey = Click a keycap to bind it. The keyboard icon opens more bindings.
tour-onboarding-hotkeys = Hotkeys work while a game runs. Right-click a keycap for options.
tour-onboarding-settings = Open Settings to set up the overlay, hotkeys, sounds, language and the look of Impulse.
tour-onboarding-remote = Control your mods from your phone, or from the web browser in the Steam overlay.
tour-onboarding-help = Stuck? Tours and answers are here, and F1 opens them too.
tour-map-title = The map
tour-map-view = Choose what the map shows here, or save the filters you set as a view and come back to them in one click. Packs can bring views of their own.
tour-map-menus = Right-click a row to show only that group, mark all its pins found, or edit a group you made. Right-click the map to add your own pin there, or to teleport there where the trainer can.
tour-map-pins = The map's pins can stand in the game itself. This button opens their settings, and so does Ctrl P.
tour-map-pins-on = Turn them on here. After that, this panel has their look and distance too.
tour-map-layers = Change the map's style and choose what it shows.
tour-map-more = This menu holds pins at your position, packs and the map's keys. Open it to go on.
tour-map-pin-here = While the game runs, drop a pin where you stand, with a screenshot if you like. Both have hotkeys that work in the game too.
tour-map-packs = Is the map out of date, or missing the small things? A pack from another player adds their pins, hides the ones gone from the game and moves the ones that drifted. Import one here, or export yours to share it. You can turn a pack off at any time, and your own pins stay as they are.
tour-map-again = You can take this tour again from here at any time.

## Wand

wand-store-maps = Maps
wand-store-maps-hint = pins, regions and icons
wand-store-catalog = Catalog
wand-store-catalog-hint = the games and your account name
wand-store-trainers = Trainers
wand-store-trainers-hint = cheat lists
wand-store-trainer-files = Trainer files
wand-store-trainer-files-hint = trainer DLLs from the CDN
wand-store-browser = Browser
wand-store-browser-hint = WebView2 cache
wand-engine = Wand trainers
wand-mod-broken = This mod is marked as broken for this trainer.
wand-engine-hint = Trainers from Wand's catalog, run by Wand's runtime. Needs your Wand account and its components.
wand-engine-tag = Wand
wand-engine-about = Trainers from Wand's catalog for thousands of games, with release notes, a check of your game's build and maps with your position.
wand-engine-needs-account = your Wand account
wand-engine-needs-parts = Wand's components, downloaded when you press Download
wand-folder = Wand folder
wand-folder-hint = where the trainer binaries are read from
wand-folder-empty = no Wand trainer files in this folder
wand-folder-unset = Wand's trainer files are missing
wand-folder-real = Installed Wand
wand-folder-ours = Impulse's own copy
wand-part-files = Trainer files
wand-part-files-site = Or install Wand from its site
wand-part-files-about = Wand's files that run trainers, about 70 MB
wand-part-files-real = Read from the installed Wand, which updates itself
wand-part-files-ours = Kept and updated by Impulse
wand-part-browser = WebView2 Runtime
wand-part-browser-about = Microsoft's browser for signing in, about 300 MB
tables-name = Cheat tables
tables-kind = Cheat Engine table
tables-kind-about = A table is a .CT file players share. Your own Cheat Engine runs it, hidden; it may not fit every game version.
tables-kind-off = Off restores the game's code, not values a mod wrote
tables-engine = CE tables
tables-engine-hint = Tables you import or plugins bring, run by your own Cheat Engine, hidden. Needs Cheat Engine installed.
tables-engine-tag = CE
tables-engine-about = Tables players share (.CT files) for games no catalog covers, or better trainers. Your own Cheat Engine runs them, hidden.
tables-engine-needs-install = Cheat Engine, installed by you
tables-engine-needs-tables = tables you download, or a plugin that brings them
tables-folder = Cheat Engine folder
tables-folder-hint = where cheat tables' Cheat Engine is copied from
tables-folder-empty = no Cheat Engine in this folder
tables-folder-ours = this is Impulse's own copy, pick the Cheat Engine install
tables-folder-old = Cheat Engine { $version } is too old, tables need { $oldest } or newer
tables-part-about = runs cheat tables, about 90 MB
tables-part-site = Download it from its maker's site
tables-read-failed = Cheat Engine could not read this table
tables-start-failed = Cheat Engine did not start
tables-get-changed = the downloaded installer is not the Cheat Engine one Impulse knows
tables-get-unfinished = the Cheat Engine installer did not finish
tables-not-a-table = not a Cheat Engine table
tables-step-checked = File checked
tables-step-checked-detail = a Cheat Engine table, { $count } records
tables-step-copying = Copying Cheat Engine for Impulse
tables-step-copying-detail = once, the first time only
tables-step-reading = Reading the table
tables-step-reading-detail = about a second
tables-taken = This file is already the table { $name }
tables-changed = This table changed since the file was checked
tables-ce-closed = Cheat Engine closed
tables-set-refused = The table may not fit this game version
tables-unreached = Not reached yet: play on and try again
tables-text-long = { $count ->
    [one] At most 1 character
   *[other] At most { $count } characters
}
tables-bytes-long = { $count ->
    [one] At most 1 byte
   *[other] At most { $count } bytes
}
tables-bytes-bad = Hex bytes, like 90 90 ??
tables-ungrouped = General
tables-freeze = Freeze
tables-unsupported-lua = Lua
tables-unsupported-other = another kind
tables-lua-about = { $count ->
    [one] One record of { $name } runs Lua
   *[other] { $count } records of { $name } run Lua
}. Lua can do anything on this PC that you can. Trust this table only if you trust where it came from.
tables-lua-about-start = { $count ->
    [0] { $name } runs Lua as it starts
    [one] { $name } runs Lua as it starts, and so does one record
   *[other] { $name } runs Lua as it starts, and so do { $count } records
}. Lua can do anything on this PC that you can. Trust this table only if you trust where it came from.
tables-trust-changed = This table changed meanwhile
wand-files-unsigned = a downloaded file is not signed by WeMod
wand-files-in-use = in use, stop the trainer first
wand-browser-unfinished = the WebView2 installer did not finish
wand-category-challenge = Challenge mods
wand-category-enemies = Enemies
wand-category-game = Game
wand-category-inventory = Inventory
wand-category-physics = Physics
wand-category-player = Player
wand-category-stats = Stats
wand-category-teleport = Teleport
wand-category-vehicles = Vehicles
wand-category-weapons = Weapons
wand-signed-out = your Wand session has ended: sign in again
wand-not-installed = you are not signed in to Wand
wand-login-refused = wrong email, username or password
wand-login-unchecked = the security check was not accepted, try again
wand-login-unfinished = the security check did not finish, try again
wand-form-google = An account made with Google has no password yet: reset it to set one.
wand-form-wine = Or copy %APPDATA%\wemod from a Windows PC signed in to Wand to ~/.local/share/impulse/Roaming/wemod and start again.
wand-probe-failed = the connection check to Wand also failed. Check your connection, VPN or proxy settings
wand-probe-ok = the connection check to Wand passed, but the API request failed for an unknown reason
wand-proxy-missing = Wand's folder has no GameLauncher.exe, update Wand or set its current folder
wand-proxy-failed = could not prepare the game to start without its anti-cheat
wand-proxy-restart = the game's anti-cheat is running: close the game and start it with the trainer
wand-service-silent = Wand's service did not answer, update Wand or set its current folder
wand-service-blocked = Something on this PC blocks local connections. Check your antivirus, VPN or AdGuard
wand-service-taken = Another trainer is still running in the game: restart the game, then try again
wand-activate-unsupported = this trainer needs Wand's own way of loading it, which is not supported yet
wand-trainer-file-missing = the trainer file was not found (404): open the game again or run the trainer once in Wand

## Panel

panel-drawer-close = Close
panel-enter-fullscreen = Enter fullscreen
panel-exit-fullscreen = Exit fullscreen
panel-search-clear = Clear the search
panel-link-open = Online
panel-link-connecting = Linking
panel-link-lost = Offline
panel-connection-title = Connection
panel-connection-pairing = To pair another device, click the phone button in Impulse's title bar and scan the QR code with it.
panel-connection-follows = The language and the theme follow Impulse.
panel-connection-address = PC
panel-connection-link = Link
panel-connection-since = Since
panel-link-lost-body = Link lost. The mods wait until Impulse answers again.
panel-placeholder-refused = Pairing failed
panel-placeholder-refused-body = The code was used, expired or tried too often. Scan the QR code in Impulse again.
panel-placeholder-outdated = Reload needed
panel-placeholder-outdated-body = Impulse was updated: this page is older than it.
panel-placeholder-reload = Reload
panel-placeholder-offline = Not connected
panel-offline-step-1 = Open Impulse on your PC.
panel-offline-step-2 = Click the phone button in its title bar.
panel-offline-step-3 = Turn phone access on and scan the QR code.
panel-offline-step-4 = Keep this device on the same network.
panel-placeholder-connecting = Connecting to Impulse
panel-placeholder-pick = Pick a game
panel-placeholder-pick-body = No game is open. Open the library and choose one.
panel-placeholder-browse = Open the library
panel-library-title = Library
panel-library-count = { $count ->
    [one] { $count } game
   *[other] { $count } games
}
panel-library-search = Search games
panel-library-playing = Now playing
panel-library-favorites = Favorites
panel-library-all = All games
panel-library-live = Live
panel-library-no-match = No game matches “{ $query }”
panel-library-empty = The library is empty.
panel-game-start = Start the game and the trainer
panel-game-stop = Stop the trainer
panel-game-favorite = Add to favorites
panel-game-unfavorite = Remove from favorites
panel-run-idle = Not running
panel-run-starting = Starting
panel-run-live = Trainer on
panel-run-stopping = Stopping
panel-run-failed = Failed
panel-run-start = Start
panel-run-attach = Attach
panel-run-stop = Stop
panel-session = Session
panel-session-on = { $on }/{ $toggles } on
panel-sheet-none = No trainer yet
panel-sheet-none-body = There is no trainer for this game yet. Impulse flags it in the library as soon as one ships.
panel-sheet-pending = Loading the cheat list
panel-sheet-failed = The cheat list is not downloaded
panel-sheet-search = Search mods
panel-sheet-start-first = Start the game to use the mods.
panel-sheet-no-match = No mod matches “{ $query }”
panel-sheet-refused = { $count ->
    [one] 1 mod did not apply: the trainer may not fit this game version
   *[other] { $count } mods did not apply: the trainer may not fit this game version
}
panel-sheet-refused-body = They are marked below for this session.
panel-sheet-matches = { $count ->
    [one] { $count } match
   *[other] { $count } matches
}
panel-section-mods = { $count ->
    [one] { $count } mod
   *[other] { $count } mods
}
panel-section-unsupported = { $count } not supported: { $kinds }
panel-section-unsupported-found = { $count } not supported
panel-cheat-pin = Pin { $name }
panel-cheat-unpin = Unpin { $name }
panel-cheat-keys = Hotkeys: { $keys }
panel-cheat-collections = Collections: { $names }
panel-off = Off
panel-on = On
panel-cheat-waits = Turn on { $name } first
panel-cheat-unsupported = Not supported
panel-cheat-refused = Not applied
panel-cheat-sent = Sent { $value }
panel-cheat-game = Game { $value }
panel-actions-reset = Reset
panel-collections-all = All
panel-collections-activate = Activate
panel-collections-off = Turn off
panel-collections-empty = No mods in it yet
panel-reset-title = Turn every mod off?
panel-reset-body = Every mod goes off now. Pins and collections stay.
panel-cancel = Cancel
panel-control-press = Activate
panel-control-apply = Apply
panel-control-add = Add
panel-control-choose = Choose…
panel-control-send = Send
panel-control-value-placeholder = value
panel-control-text-placeholder = text
panel-control-bytes-placeholder = hex bytes
panel-control-staged = Not applied
panel-control-value = { $name }: value
panel-control-decrease = Decrease { $name }
panel-control-increase = Increase { $name }
panel-control-no-options = No options
panel-notes = Notes
panel-note-dismiss = Dismiss
panel-scan = Scan QR code
panel-map = Map
panel-map-loading = Loading map
panel-map-failed = Can’t load the map
panel-map-retry = Try again
panel-map-missing = Some tiles are missing
panel-map-browse = Places
panel-map-search = Search places and groups
panel-map-search-in = Search in this group
panel-map-view = View
panel-map-view-count = { $view } ({ $count })
panel-map-built-in = Built-in
panel-map-my-views = My views
panel-map-everything = Everything
panel-map-nothing = Nothing
panel-map-custom = Custom
panel-map-unlisted = Saved view
panel-map-changed = Changed
panel-map-found = Found
panel-map-unfound = Unfound
panel-map-found-in = Found · { $group }
panel-map-progress = { $done } / { $total } · { $percent }%
panel-map-on-map = On map
panel-map-show-only = Show only this
panel-map-teleportable = Teleportable only
panel-map-my-pins = My pins
panel-map-pack-pins = Pack pins
panel-map-manage = Show hidden and empty groups
panel-map-matches = Show matching groups only
panel-map-layers = Layers
panel-map-style = Map style
panel-map-labels = Place names
panel-map-regions = Regions
panel-map-clusters = Group close pins
panel-map-groups = Groups
panel-map-empty = No matching places
panel-map-zoom-in = Zoom in
panel-map-zoom-out = Zoom out
panel-map-tilt = Tilt
panel-map-fit = Reset view
panel-map-card-failed = Can’t load details
panel-map-photo = Photo
panel-map-photo-failed = Can’t load this photo
panel-map-mine = My pin
panel-map-above = Above ground
panel-map-below = Below ground
panel-map-stack = Places here
panel-map-next = Next
panel-map-previous = Previous
panel-map-track = Track
panel-map-stop = Stop
panel-map-follow = Follow player
panel-map-unfollow = Stop following
panel-map-teleport = Teleport
panel-map-teleport-confirm = Teleport to { $name }?
panel-map-start = Trainer not running
panel-map-teleport-done = Teleported
panel-map-no-fix = Waiting for player position
panel-map-no-height = Player height unavailable
panel-map-refused = Action failed. Check the map on your PC.

## Android app

android-pair-title = Pair with your PC
android-pair-body = In Impulse on your PC, click the phone button in the title bar and scan its QR code.
android-scan = Scan QR code
android-scan-prompt = Point at the QR code in Impulse
android-scan-wrong = Not an Impulse QR code
android-connecting = Connecting to Impulse
android-unreachable-title = Can't reach Impulse
android-unreachable-body = Check that Impulse is open with phone access on, on the same network.
android-retry = Retry
android-camera-off-title = No camera access
android-camera-off-body = Allow the camera in settings to scan the QR code.
android-network-off-title = No local network access
android-network-off-body = Allow nearby devices in settings to reach your PC.
android-settings = Open settings
android-webview-old-title = Update Android System WebView
android-webview-old-body = This version is too old to show the panel.
android-update = Update
android-app-update = A new version of the app is out
android-app-update-failed = The update failed
android-close = Close

## SYNC
sync-title = Keep your maps on every PC
sync-intro = Sign in with Google once. Found pins and the pins you made follow you to any PC with Impulse.
sync-connect = Connect Google Drive
sync-reconnect = Reconnect
sync-waiting = Finish signing in in your browser.
sync-open-again = Open browser again
sync-cancel = Cancel
sync-refused = Nothing was connected.
sync-not-connected = The sign-in did not work. Try again.
sync-unreachable = Google Drive could not be reached.
sync-note-folder = Only Impulse's own hidden folder in your Drive. Your other files stay out of reach.
sync-note-newest = The newest change wins, pin by pin. Nothing is asked.
sync-note-disconnect = Disconnect any time. What was synced stays on this PC.
sync-kept = Synced
sync-kind-maps = Map progress and pins
sync-kind-maps-hint = found pins, your pins, groups, icons
sync-kind-files = Pictures and clips
sync-kind-files-hint = the media on your pins
sync-kind-keys = Hotkeys
sync-kind-keys-hint = the app's and each trainer's keys
sync-connected = Google Drive, connected
sync-disconnect = Disconnect
sync-state-synced = Synced
sync-state-synced-now = Synced just now
sync-state-synced-minutes = Synced { $n } min ago
sync-state-synced-hours = Synced { $n } h ago
sync-state-syncing = Syncing
sync-state-unchecked = Not synced yet
sync-state-offline = Offline
sync-state-signed-out = Sign in again
sync-state-full = Google Drive is full
sync-state-failed = Last sync failed
sync-about-synced = checks every few minutes and when you change something
sync-about-manual = automatic sync is off
sync-about-checking = checking Google Drive
sync-about-progress = map { $done } of { $of }
sync-about-files = pictures and clips, { $done } of { $of }
sync-about-writing = saving to Google Drive
sync-about-offline = changes wait here until the network is back
sync-about-offline-manual = press Sync now when the network is back
sync-about-failed = trying again in a few minutes
sync-about-failed-manual = press Sync now to try again
sync-about-unchecked = press Sync now to send what changed here
sync-about-pending = the first check has not run yet
sync-signed-out-title = Google no longer accepts the saved sign-in.
sync-signed-out-hint = Nothing is lost: changes wait on this PC.
sync-full-title = Google Drive is full.
sync-full-hint = Nothing syncs until there is room.
sync-files-full-hint = Pictures and clips wait for room. Progress and pins keep syncing.
sync-now = Sync now
sync-in-drive = In Google Drive
sync-in-drive-hint = everything Impulse keeps there
sync-in-drive-of = everything Impulse keeps there, of your { $size }
sync-auto = Sync automatically
sync-auto-hint = on a change, at start and every few minutes
sync-stays = Stays on each PC: camera and view, installs, window.
sync-privacy = Privacy policy

## Table search

your-tables-find = Find tables
your-tables-get-finder = Get a plugin that finds them
your-tables-none-hint = { $about } A plugin can look for one on the sites players use.
discovery-hint = { $count ->
    [one] The name goes to the site below, through { $plugin }. Nothing else does.
   *[other] The name goes to the { $count } sites below, through { $plugin }. Nothing else does.
}
discovery-query = Name of the game
discovery-col-table = Table
discovery-col-version = For version
discovery-col-date = Date
discovery-col-site = Site
discovery-site-found = { $count ->
    [one] { $count } found
   *[other] { $count } found
}
discovery-site-none = Nothing there
discovery-site-wait = { $minutes ->
    [one] Busy, again in { $minutes } minute
   *[other] Busy, again in { $minutes } minutes
}
discovery-site-closed = Lets no programs in
discovery-site-open = Open
discovery-unchecked = Impulse does not check what a table does. Your Cheat Engine runs its scripts.
discovery-add = Add
discovery-added = Added
discovery-in-library = { $file } is in your tables
discovery-use = Use it for { $game }
discovery-search = Search
discovery-long = Sites often use a shorter name. Try { $name }, or import a file you have.
discovery-loading = Looking for tables…
discovery-downloading = Downloading table…
discovery-empty = No site has a table under this name
discovery-unavailable = Enable the tables engine to import a table.

plugins-draft = Draft
plugins-draft-hint = Runs a plugin from your folder and reloads it on every save, for this session only. You approve its access first.
plugins-watch = Watch a folder
plugins-digest = Digest
plugins-watch-warning = Whoever can change this folder can run code with this access
plugins-watch-approve = Approve and watch
plugins-watching = Watching for this session: { $folder }
plugins-watch-stop = Stop watching
plugins-watch-review = Watching stopped: the draft asks for more
plugins-watch-stopped = Watching stopped. Check the plugin and its folder before starting again.

plugins-by = by { $author }
plugins-adds = What it adds
plugins-adds-dock = A dock in the overlay
plugins-adds-panel = A panel on the game page
plugins-adds-status = A line in the status bar
plugins-adds-menu = An entry in a game's menu
plugins-adds-command = A command in search
plugins-adds-settings = A page of its own settings
plugins-adds-looks = { $count ->
    [one] A look in Appearance
   *[other] { $count } looks in Appearance
}
plugins-adds-effects = Moving effects. They follow your Motion setting: still when reduced, off when none
plugins-adds-maps = Maps for your games
plugins-adds-pins = A pin style, on the map and in the game
plugins-adds-pack = Cheat Engine tables that come with it
plugins-adds-tables = A search for Cheat Engine tables, on the page of a game that has none
plugins-adds-home = A full-screen home, in place of the library and the game page
plugins-adds-session = The session view, in place of Impulse's own
plugins-adds-found = What marks pins found, in place of Impulse's own
plugins-adds-search = Results in search
plugins-adds-background = Runs on a schedule
plugins-adds-automation = Runs by itself
plugins-approve-sub = by { $author }, from { $repo }. { $size }.
plugins-trust = Install only plugins you trust.
access-none = Asks for nothing
access-sum-sees = Sees { $what }. It connects to nothing, so nothing leaves this PC.
access-sum-sends = It can send your data out
access-sum-sends-what = It reads { $what }, and it connects to { $hosts }. What it reads, it can send there.
access-group-sends = It can send to { $host }
access-group-changes = It changes
access-group-sees = It sees
access-group-connects = Connects to
access-group-also = Also
access-read-games = Your list of games: names, favorites, how many mods
access-read-game = Which game is open
access-read-run = Whether a game is running
access-read-sheet = The open game's mods and collections
access-read-values = The values you set in mods
access-read-map = Which map is open and how much is found
access-read-player = Where you are in the game, while a map shows it
access-read-settings = Two settings: the banner and the trainer filter
access-sees-games = Sees your list of games: names, favorites, how many mods
access-sees-game = Sees which game is open
access-sees-run = Sees whether a game is running
access-sees-sheet = Sees the open game's mods and collections
access-sees-values = Sees the values you set in mods
access-sees-map = Sees which map is open and how much is found
access-sees-player = Sees where you are in the game, while a map shows it
access-sees-settings = Sees two settings: the banner and the trainer filter
access-write-favorite = Adds and removes favorites
access-write-selection = Opens a game's page, leaves a full-screen home and looks for games again
access-write-collection = Turns collections on and off in a running game
access-write-value = Changes mods in a running game
access-write-found = Marks pins as found
access-write-setting = Changes those two settings
access-run = Starts games you press
access-event-pin = Acts when a pin is found
access-background = Runs on a schedule while Impulse is open
access-storage = Keeps up to { $size } of its own data
access-hosts = Connects to { $hosts }
access-links = Opens links to { $hosts } in your browser
plugins-update-title = Update { $name }?
plugins-update-sub = from { $old } to { $new }, by { $author }, from { $repo }. { $size }.
plugins-update-more = It asks for more: now it can send your data out
plugins-group-new = New access
plugins-group-before = As before
plugins-group-parts = Parts
plugins-gone = Gone
plugins-update-keep = Keep { $version }
plugins-update-approve = Approve and update
plugins-watch-title = Watch { $name } for this session?
plugins-watch-private = Impulse reloads what is saved there without asking again. Use a private folder, not a shared or synced one.
access-table = Sees the game name you search for
access-query = Sees what you search for
access-found = Sees pins while you play to mark them as found
access-search-out = Searching sends the game name you type to the sites below. It sees nothing else of yours.
access-sum-empty = Asks for nothing. It reads nothing and connects to nothing.
access-sum-changes = { $what }. It connects to nothing.
access-sum-both = { $what }. It also sees { $reads }. It connects to nothing.
access-event-live = Acts when mods go live
access-event-end = Acts when a session ends
plugins-trust-site = Install it only if you trust the author and the site.
plugins-no-author = Author not named
plugins-watch-foot = If its access changes, watching stops and asks.
plugins-update-foot = { $version } stays as it is if you leave it.
plugins-what-changed = What changed
plugins-local = This PC
plugins-path = Folder
plugins-item = { $place }: { $title }

plugins-kind-all = All
plugins-kind-themes = Themes
plugins-kind-interface = Interface
plugins-kind-maps = Maps
plugins-kind-tables = Tables
plugins-kind-automation = Automation
plugins-kind-pins = Pin styles
plugins-kind-tools = Tools
plugins-place-home = Home
plugins-place-session = Session
plugins-place-found = Found pins
plugins-place-page = On the game page
plugins-place-overlay = In the overlay
plugins-place-status = In the status bar
plugins-place-menu = Game menu
plugins-place-command = Commands
plugins-place-background = Schedule
plugins-place-search = Search
plugins-place-settings = Settings

plugins-browse = Browse plugins
plugins-search = search by name, author or text
plugins-count = { $count ->
        [one] One plugin
       *[other] { $count } plugins
    }
plugins-count-of = { $shown } of { $count }
plugins-sort-name = By name
plugins-sort-new = Newest first
plugins-kind-more = More { $count }
plugins-repo-all = All repositories
plugins-works-here = Works here
plugins-none-match = Nothing matches { $query }
plugins-none-match-hint = { $count ->
        [one] One repository was searched.
       *[other] { $count } repositories were searched.
    } A plugin from elsewhere can be added by its link.
plugins-offline-copy = Offline. This is the copy from { $when }.
plugins-repo-stale = { $name } did not answer. Its copy is from { $when }.
plugins-no-description = No description
plugins-no-readme = The author wrote no description
plugins-not-stated = Not stated
plugins-about = About
plugins-changes = { $count ->
    [0] Changes
   *[other] Changes { $count }
    }
plugins-settings = Settings
plugins-size = Size
plugins-license = License
plugins-source = Source
plugins-support = Author
plugins-can = What it can do
plugins-looks = Looks / { $count }
plugins-needs-app = Needs Impulse { $version }, this is { $current }
plugins-needs-app-older = Version { $version } of this plugin still works here.
plugins-withdrawn = { $repo } withdrew { $version } on { $date }
plugins-withdrawn-reason = Its reason: { $reason }. Impulse turned it off here.
plugins-two-repos = Two repositories have it
plugins-follow = Use this one
plugins-followed = Followed
plugins-download-progress = { $done } of { $size }
plugins-next-theme = Installed. Its look is not on yet
plugins-next-place = Installed. Impulse's own { $place } is still in place
plugins-next-tables = { $name } works now
plugins-use = Use it
plugins-show-where = Show me where
plugins-not-now = Not now
plugins-fail-network = Nothing was downloaded
plugins-fail-hash = The file is not the one the repository listed
plugins-fail-manifest = Its manifest has a mistake
plugins-report = Report to copy
plugins-tab-installed = Installed
plugins-tab-places = Places
plugins-tab-repos = Repositories
plugins-tab-authors = For authors
plugins-add = Add
plugins-update = Update
plugins-count-themes = { $count ->
        [one] One theme
       *[other] { $count } themes
    }
plugins-looking = Looking at what is there
plugins-looking-hint = Impulse reads the list from { $host }. Nothing about you is sent.
plugins-reading = Reading { $name }
plugins-open = Open
plugins-off = Turn off
plugins-older = Install { $version }
plugins-needs = Needs { $version }
plugins-not-linux = Not on Linux
plugins-not-windows = Not on Windows
plugins-withdrawn-label = Withdrawn
plugins-stale = Its repository did not answer
plugins-offline = No connection
plugins-offline-detail = Installed plugins work as they are. New ones and updates wait for the network.
plugins-empty-catalog = No plugins in these repositories
plugins-clear-search = Clear the search
plugins-by-link = Add by link
plugins-grid-back = All themes
plugins-percent = { $count } %
plugins-away = { $host } did not answer.
plugins-interrupted = The download stopped at { $done }. Nothing was installed.
plugins-no-space = No room on drive { $drive }
plugins-space = It needs { $needed }, { $free } is free.
plugins-bad-file = Impulse threw it away. Nothing was installed. The author may have replaced it a moment ago.
plugins-again = Read the repository again
plugins-failed = The plugin was not installed
plugins-notes = The same settings are in Settings, Plugins, { $name }.
plugins-yours = Yours
plugins-next-fill = One thing to fill in before it works
plugins-came-from = Comes from
plugins-from-installed = { $from }, installed { $installed }
plugins-from-checked = { $from }, installed { $installed }, checked { $checked }
plugins-other-hint = Using the other one installs its copy of this plugin. You approve it first, and keep your settings.
plugins-none-here = Nothing here works on this PC
plugins-details = Details
plugins-nothing-read = No repository answered
plugins-next-use = Use in place of Impulse's own
plugins-no-date = Date not stated
plugins-support-link = Support
plugins-no-readme-hint = What it adds and what it can do is shown above.

plugins-own = Impulse's own
plugins-repo-skipped = { $count ->
        [one] One entry cannot be read
       *[other] { $count } entries cannot be read
    }
plugins-repo-line-skipped = { $line }. { $count ->
        [one] One entry cannot be read:
       *[other] { $count } entries cannot be read:
    }
plugins-repo-why = see why
plugins-file-at = { $file }, line { $line }, column { $column }
plugins-field = { $field } is not a field.
plugins-field-hint = { $field } is not a field. Did you mean { $near }?

plugins-trying = Trying { $name }
plugins-trying-hint = Yours comes back unless you keep this one
plugins-try-keep = Keep
plugins-try-back = Back to { $look }
look-in-use = In use
look-yours = Yours
look-more = More themes
look-effects = Its effects move with Motion, now { $motion }. Reduced keeps them still, None takes them away.
look-by-impulse = Impulse
look-browse = In Browse

plugins-none-hint = A plugin adds to Impulse or takes the place of a part of it: a look, a home, maps, a search for tables. You see what it can do before it is installed.
plugins-add-file = Add from a link or a file
plugins-updates = { $count ->
        [one] One update
       *[other] { $count } updates
    }
plugins-updates-ask = { $count ->
        [one] One asks for more access
       *[other] { $count } ask for more access
    }
plugins-check = Check now
plugins-checked = Checked { $when }
plugins-update-all = Update all
plugins-review = Review
plugins-out = { $version } is out. Nothing new in access
plugins-out-asks = { $version } is out and asks for more access
plugins-updating = { $count ->
        [one] Updating one plugin
       *[other] Updating { $count } plugins
    }
plugins-updated = { $count } updated
plugins-updated-row = Updated to { $version } just now
plugins-whats-new = What's new
plugins-on-not-in-place = On, but Impulse's own { $place } is in place
plugins-one-at-a-time = One at a time
plugins-one-hint = Turning one on turns the other off
plugins-order = Order
plugins-approved-on = You approved this on { $date }
plugins-saved = Saved data
plugins-clear-off = Turn it off to clear
plugins-files = Files
plugins-open-folder = Open the folder
plugins-other-repos = Other repositories
plugins-remove-title = Remove { $name }?
plugins-remove-body = Its files go from this PC, { $size }.
plugins-remove-keep = Keep its settings and saved data
plugins-remove-keep-hint = { $size }. They are there if you install it again.
plugins-stopped = Stopped after { $count } failures in a row, { $when }
plugins-stopped-title = It stopped after { $count } failures in a row
plugins-turn-on-again = Turn on again
plugins-write-author = Write to the author
plugins-changed = Its files are not the ones you approved
plugins-reinstall = Install { $version } again
plugins-safe-title = This start runs without plugins
plugins-safe-hint = The last start did not finish. { $name } was starting when Impulse closed, so it may be the reason.
plugins-safe-rest = Turn { $name } off, start the rest
plugins-safe-all = Start all
plugins-waits = Waits for the next start
plugins-offline-hint = Installed plugins work. Last checked { $when }.
plugins-on-pc = On this PC
plugins-page = Its page
plugins-part-position = { $place }, { $position } of { $count }
plugins-no-update = Up to date
plugins-always = Always
plugins-see = See plugins
plugins-no-start = The last start did not finish. You can start the plugins again here.
plugins-save-first = It asks what to do with its settings and saved data
plugins-faults = What failed
plugins-disabled = Not running
plugins-copy = Copy
plugins-offline-label = Offline
plugins-moving = position
plugins-mods = Mods
plugins-more-menu = More actions
plugins-update-wait = Waiting to update
plugins-home-help = The library and the game page
plugins-session-help = The card beside the map
plugins-found-help = What counts as found while you play
plugins-page-help = Under the map, left to right
plugins-overlay-help = Top right, downwards
plugins-status-help = After the state
plugins-checked-never = Not checked yet
plugins-on-off = { $name }: on or off

plugins-add-title = Add a plugin or a repository
plugins-add-link = Link
plugins-add-placeholder = owner/name, a GitHub link or an index.json
plugins-add-look = Look
plugins-add-looking = Looking at { $host }
plugins-add-hint = Impulse looks what is there and tells you before it adds anything.
plugins-add-local = From this PC
plugins-drop = or drop one on the window
plugins-drop-now = Drop to add { $file }
plugins-found-repo = { $name }, a repository
plugins-found-trust = Whoever runs it decides what it offers. Each plugin still asks you before it is installed.
plugins-add-repo = Add repository
plugins-found-one = One plugin, not a repository. Impulse looks at this address for its updates.
plugins-see-page = See its page
plugins-found-none = Nothing for Impulse there
plugins-found-none-hint = The address answers, but it has no index.json and no manifest.json.
plugins-not-address = This is not an address. Try owner/name, a GitHub link or the address of an index.json.
plugins-repo-line = { $count ->
        [one] One plugin
       *[other] { $count } plugins
    }, read { $when }
plugins-repo-silent = Did not answer since { $date }. { $count ->
        [one] One plugin in the last copy
       *[other] { $count } plugins in the last copy
    }
plugins-repo-moved = It moved to { $address }
plugins-repo-remove = Remove { $name }?
plugins-repo-remove-body = { $count ->
        [one] One plugin from it is installed. It stays and works, and gets no more updates.
       *[other] { $count } plugins from it are installed. They stay and work, and get no more updates.
    }
plugins-direct = Plugins followed by their own address
plugins-reloaded = Reloaded at { $time }, in { $ms } ms
plugins-not-loaded = This save did not load: { $count ->
        [one] one mistake
       *[other] { $count } mistakes
    }
plugins-not-loaded-hint = The save from { $time } keeps running. Impulse tries again on the next save.
plugins-log = Log
plugins-check-folder = Check a plugin
plugins-guide = The author's guide
plugins-drop-detail = You see what it can do before it is installed.
plugins-repo-add = Add a repository
plugins-repo-add-hint = A link to it is enough
plugins-repo-intro = A repository is a list of plugins at an address. Whoever runs it decides what it offers. Impulse reads it when it checks for updates, and keeps the last copy for when it cannot.
plugins-repo-known = This repository is already on the list.
plugins-repo-reread = Read again
plugins-repo-move = Follow the new address
plugins-repo-problem = { $entry }, line { $line }: { $why }
plugins-repo-unread = Not read yet
plugins-start-rest = Start the rest
plugins-watch-access = Access you approved
plugins-guide-hint = The parts a plugin can add, the widgets, six small examples
plugins-publish-hint = A GitHub repository with an index.json is a repository of plugins. The guide has the file.
plugins-check-hint = Reads the manifest and says what is wrong. Runs nothing.
plugins-ok = Nothing to fix
plugins-show-how = Show me how
plugins-log-all = All
plugins-log-warnings = Warnings
plugins-log-errors = Errors
plugins-log-clear = Clear
plugins-level-info = info
plugins-level-warn = warn
plugins-level-error = error
plugins-reloads = Reloads
plugins-slowest = Slowest draw
plugins-problems = Problems
plugins-stay = Stay stopped
plugins-resume = Review and go on
plugins-browse-search = Search the repositories you have
plugins-install-file = Install this file
plugins-install-local = Impulse does not check for updates to a plugin from a file or folder.

plugins-publish = Publish
plugins-slow = { $part }, { $ms } ms of { $max }
plugins-log-empty = No messages
plugins-watch-ended = Stopped at { $time }

plugins-find-copy = From the repository
plugins-file-listed = The repositories also list a plugin with this ID. Install from there to get updates. The files may differ.
plugins-not-installed = No changes were made.

plugins-check-app = Check for app updates
plugins-see-space = See what takes space
plugins-my-draft = It is my draft
plugins-source-stale = You see the copy from { $when }. Installing needs the site back.
plugins-failed-update = { $version } was not installed. Your version still works.
plugins-page-missing = This plugin is no longer listed.
plugins-looks-short = { $count } looks
plugins-was-starting = Was starting when Impulse closed
plugins-next-dock = Its dock is in the overlay
plugins-next-dock-hint = It shows over a running game, in the top right corner.
plugins-next-panel = Its panel is on the game page
plugins-next-panel-hint = It shows under the map, for the games it knows.
plugins-next-status = Its line is in the status bar
plugins-next-status-hint = It shows at the bottom, after the state.
plugins-next-settings = Its page is in Settings
plugins-next-settings-hint = It has a tab of its own there.
plugins-next-maps = { $count ->
        [one] One of your games has a map now
       *[other] { $count } of your games have a map now
    }
plugins-next-map-open = Open the map of { $game }
plugins-next-save = Save and start
plugins-place-it = Place it
plugins-where-empty = It has nothing to show there now.


your-tables-change-failed = The table list could not be changed.
your-tables-save-failed = The table list could not be saved. The changes are here until you close Impulse.
your-tables-moved = { $count ->
    [one] Moved one table
   *[other] Moved { $count } tables
}
your-tables-held = { $name }: stop the running trainer first.
your-tables-removed = { $name } removed from this game
your-tables-use-many = { $name } is used now, the others wait in the game's list
your-tables-reading = Reading
your-tables-mods-imported = { $mods }, { $when }
your-tables-mods-code = { $mods }, code { $code }
your-tables-find-more = Choose from your tables
discovery-site-unavailable = Unavailable
discovery-site-searching = Searching…
discovery-site-until = Busy until { $time }
discovery-not-table = Not a table
discovery-games = { $count ->
    [one] One game
   *[other] { $count } games
}

discovery-by = by { $author }
discovery-not-said = Not said
discovery-keep = Keep looking
discovery-open-page = Open its page
discovery-short = Search for { $name }
discovery-dropped = A table you find in the browser can be dropped on this window.
discovery-runs = Cheat Engine will run it with the game, hidden.
discovery-pending = Searching, { $count } so far
discovery-next = More files
discovery-too-long = This name is too long. Try a shorter name.
discovery-no-site = Nothing for this game
discovery-stopped = Stopped
your-tables-clear = Clear
your-tables-actions = Actions for { $name }
your-tables-description = Mods: { $mods }. Code: { $code }. Used by: { $usage }.
your-tables-in-group = in { $group }
your-tables-out-of = { $count } of { $total }
your-tables-delete-linked = { $used ->
    [one] One of them serves
   *[other] { $used } of them serve
    } { $count ->
    [one] one game
   *[other] { $count } games
    }: { $games }.
your-tables-not-changed = Not changed: { $why }
your-tables-choose-game = Choose a game
your-tables-in-progress = { $file }: { $stage }
your-tables-loading = Reading { $file }…
your-tables-deleting = Deleting tables…
your-tables-delete-unused = None of them serve a game now.
plugins-next-find = Find tables for a game
plugins-see-approved = See what it could do
plugins-turned-off = Turned off
access-data-game = the open game
access-data-games = your list of games
access-data-run = session activity
access-data-sheet = mods and collections
access-data-values = your mod values
access-data-map = map progress
access-data-player = your position in the game
access-data-settings = banner and trainer filter settings
access-data-pins = pin activity
access-data-table = the game name you search for
access-data-query = your searches
plugins-next-finder-hint = Type a game's name in the finder to look for tables.
plugins-numbered = { $name } / { $count }
plugins-in-place = In place
plugins-waiting-network = { $version } is known, and waits for the network
plugins-awaiting-review = { $name } waits for your review
plugins-no-connections = Connects to nothing
plugins-changed-detail = { $count } of { $total } files changed on this PC. Impulse does not run them. Your settings stay.
plugins-watch-kept = The save from { $time } keeps running until you decide or close Impulse.
plugins-load-failed-at = Not loaded at { $time }
plugins-read-again = Look again
plugins-group-removed = Access no longer requested
plugins-new-parts = New parts
plugins-watch-changed = Watching stopped: the draft changed
plugins-watch-id = The draft has a different plugin ID.
