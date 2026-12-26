// Generated from crates/client/src/api by its tests; `IMPULSE_BLESS=1 cargo test -p client api` rewrites it.

export const VERSION = 15;

export const MAP_LIMITS = {"bulk":3,"card":262144,"page":1048576,"reads":4,"scene":16777216,"tile":16777216} as const;

export type View = { "type": "hello", version: number, } | { "type": "theme", vars: Array<[string, string]>, fonts: Array<FontFace>, } | { "type": "locale", tag: string, layers: Array<string>, script: PanelScript, } | { "type": "library", games: Array<Game>, } | { "type": "engines", game: number | null, sheet: number, tabs: Array<EngineTab>, chosen: number, } | { "type": "trainer", sheet: number, game: number | null, profile: number | null, trainer: Sheet, } | { "type": "collections", sheet: number, profile: number | null, collections: Array<Collection>, } | { "type": "values", sheet: number, values: Array<number>, reported: Array<[number, number]>, can_reset: boolean, collection: number | null, waits: Array<boolean>, sent: Array<[number, number]>, refused: Array<[number, string]>, } | { "type": "run", state: RunState, game: number | null, sheet: number, run: number | null, since: number | null, why: string | null, conflict: Conflict | null, } | { "type": "maps", game: number | null, maps: Array<string>, chosen: number, } | { "type": "map_state", game: number, map: MapStatus, } | { "type": "map_list", list: MapList, } | { "type": "map_player", player: MapPlayer, } | { "type": "map_result", scene: number, request: number, ok: boolean,
/**
 * Earliest progress revision that can include this Found change.
 */
progress: number | null, } | { "type": "note", text: string, };

export type PanelScript = "default" | "cjk_sc" | "cjk_tc" | "ja";

export type FontFace = { id: number, family: string,
/**
 * A CSS weight, or the range of a variable font.
 */
weight: string, italic: boolean, };

export type Game = { game: number, name: string, favorite: boolean,
/**
 * Listed only while it plays or a search finds it.
 */
hidden: boolean, open: boolean, live: boolean,
/**
 * Why a run cannot start, worded; none when it can.
 */
blocked: string | null,
/**
 * The game has a cover: `/art/<game>` serves it once the window has shown it, else answers 404.
 */
art: boolean, };

export type EngineTab = { engine: number, name: string,
/**
 * Its trainer's mods ("12 mods"), or none.
 */
badge: string,
/**
 * One of its trainers is live, whatever tab is selected.
 */
live: boolean, };

export type Conflict = { title: string, body: string, confirm: string, };

export type Sheet = { "state": "none" } | { "state": "pending" } | { "state": "failed", why: string, } | { "state": "ready", sections: Array<Section>, cheats: Array<CheatRow>, };

export type Section = { key: string, name: string, pinned: boolean, lines: Array<Line>, };

export type Line = { "line": "group", key: string, name: string, level: number, } | { "line": "row", cheat: number, level: number, } | { "line": "unsupported", key: string, level: number, kinds: string, cheats: Array<number>, };

export type CheatRow = { name: string, description: string | null, instructions: string | null, pinned: boolean,
/**
 * Only a top row that can be set takes a pin.
 */
pinnable: boolean,
/**
 * The bound hotkeys as the desktop's caps print them (`↓ F4`); none for a mod without keys.
 */
keys: Array<string>, control: Control,
/**
 * The cheat it waits on, by index.
 */
parent: number | null,
/**
 * How many parents up it nests.
 */
depth: number,
/**
 * A value's actions (its freeze, a set, a step), drawn on its row, by index.
 */
actions: Array<number>,
/**
 * An action's label on its value's row ("Freeze", "= 100000").
 */
label: string | null, };

export type Control = { "kind": "toggle" } | { "kind": "button" } | { "kind": "number", min: number | null, max: number | null, step: number, apply: boolean, add: boolean, once: boolean, } | { "kind": "slider", min: number, max: number, step: number, } | { "kind": "selection", options: Array<string>, presets: Array<number>, apply: boolean, add: boolean, } | { "kind": "readout", options: Array<string>, } | { "kind": "text", size: number | null, bytes: boolean, } | { "kind": "none" };

export type Collection = { id: number, name: string, icon: string,
/**
 * A place in the theme's hues.
 */
color: number,
/**
 * Its members by cheat, with the value turning it on sets; without one it is only shown.
 */
mods: Array<[number, number | null]>, };

export type RunState = "idle" | "starting" | "live" | "stopping" | "failed";

export type Command = { "type": "watch_map", game: number | null, } | { "type": "choose_map", game: number, map: number, name: string, } | { "type": "map_active", scene: number, on: boolean, } | { "type": "map_action", scene: number, request: number, pin: number, action: MapAction, } | { "type": "map", scene: number, command: MapCommand, } | { "type": "open", game: number, } | { "type": "favorite", game: number, } | { "type": "engine", sheet: number, engine: number, } | { "type": "start", sheet: number, acknowledged: boolean, } | { "type": "stop", run: number, } | { "type": "set", sheet: number, cheat: number, value: number, } | { "type": "press", sheet: number, cheat: number, } | { "type": "write", sheet: number, cheat: number, text: string, } | { "type": "pin", sheet: number, cheat: number, } | { "type": "reset", sheet: number, } | { "type": "activate", sheet: number, collection: number, on: boolean, };

export type MapStatus = { "status": "loading" } | { "status": "failed", why: string, } | { "status": "ready", base: number, scene: number, progress: number,
/**
 * One bit per occurrence, in the same order as `MapList::places`.
 */
found: string, notes: number, files: number, };

export type MapScene = { name: string, background: number, sets: Array<MapSet>, categories: Array<MapCategory>, icons: Array<MapIcon>, pins: Array<MapPin>, labels: Array<MapLabel>, regions: Array<MapRegion>, };

export type MapSet = { name: string, size: number, min: number, max: number, bounds: [[number, number], [number, number]] | null, };

export type MapCategory = { name: string, groups: Array<MapGroup>, };

export type MapGroup = { name: string, color: number, icon: number | null, };

export type MapPin = { at: [number, number], name: string, group: [number, number] | null, color: number, icon: number | null, above: boolean | null, mine: boolean, };

export type MapLabel = { text: string, at: [number, number], color: number, size: number, zoom: [number, number], };

export type MapRegion = { color: number, thickness: number, zoom: [number, number], outlines: Array<Array<[number, number]>>, };

export type MapIcon = "glyph" | "picture" | "local";

export type MapPlayer = { scene: number, run: number | null, tracks: boolean, teleports: boolean, at: [number, number] | null,
/**
 * Radians clockwise from map up.
 */
bearing: number | null, height: boolean, route: number, target: number | null, distance: number | null, };

export type MapAction = { "type": "found", on: boolean, } | { "type": "track", run: number, } | { "type": "stop", run: number, route: number, } | { "type": "teleport", run: number, };

export type MapTeleport = "position" | "needs_height";

export type MapCard = { teleport: MapTeleport | null, description_html: string, position: [number | null, number | null, number | null] | null, pictures: number, };

export type MapList = { scene: number,
/**
 * The Found it counted, as `MapStatus::Ready` names it: shown only with that progress.
 */
progress: number,
/**
 * The listed pins, by handle.
 */
places: string,
/**
 * Those the stage draws, when not all: a scoped list inspects a group that is off.
 */
stage: string | null,
/**
 * Found and total of the listed.
 */
tally: [number, number],
/**
 * Found and total listed per group, the scene's categories in order.
 */
groups: Array<[number, number]>,
/**
 * The groups the filters hide, in the same order.
 */
hidden: string,
/**
 * The scene's regions the filters hide.
 */
regions: string, teleport_only: boolean,
/**
 * TELEPORTABLE ONLY applies: the trainer teleports on this map.
 */
teleports: boolean,
/**
 * The user's own pins show.
 */
pins: boolean, query: string, scope: [number, number] | null, look: MapLook,
/**
 * Index in this scene's tile sets.
 */
set: number,
/**
 * Found and total of what the built-in views choose from.
 */
available: [number, number],
/**
 * The user's views.
 */
views: Array<MapViewName>,
/**
 * The views of the packs that are on, under each pack's name.
 */
packs: Array<[string, Array<MapViewName>]>,
/**
 * What the filters are; `None`: none of the views.
 */
view: MapPick | null,
/**
 * The saved view on differs from what it keeps.
 */
changed: boolean, };

export type MapViewName = { id: string, name: string, };

export type MapPick = { "kind": "builtin", view: MapBuiltin, } | { "kind": "saved", id: string, };

export type MapBuiltin = "everything" | "unfound" | "found" | "nothing";

export type MapLook = { labels: boolean, regions: boolean, clusters: boolean, };

export type MapCommand = { "type": "view", view: MapPick, } | { "type": "group", category: number, group: number, shown: boolean, } | { "type": "category", category: number, shown: boolean, } | { "type": "show_only", category: number, group: number, } | { "type": "teleport_only", on: boolean, } | { "type": "pins", shown: boolean, } | { "type": "query", query: string, } | { "type": "scope", group: [number, number] | null, } | { "type": "labels", on: boolean, } | { "type": "regions", on: boolean, } | { "type": "clusters", on: boolean, } | { "type": "style", set: number, };
