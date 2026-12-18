// Generated from crates/client/src/api.rs by its tests; `IMPULSE_BLESS=1 cargo test -p client api` rewrites it.

export const VERSION = 7;

export type View = { "type": "hello", version: number, } | { "type": "theme", vars: Array<[string, string]>, } | { "type": "locale", tag: string, layers: Array<string>, script: PanelScript, } | { "type": "library", games: Array<Game>, } | { "type": "trainer", sheet: number, game: number | null, trainer: Sheet, } | { "type": "values", sheet: number, values: Array<number>, reported: Array<[number, number]>, can_reset: boolean, can_collect: boolean, waits: Array<boolean>, sent: Array<[number, number]>, refused: Array<[number, string]>, } | { "type": "run", state: RunState, game: number | null, since: number | null, why: string | null, } | { "type": "maps", game: number | null, } | { "type": "map", game: number, base: number, scene: number, progress: number, error: string | null, } | { "type": "player", game: number, scene: number, run: number | null, at: [number, number] | null, heading: number | null, fresh: boolean, target: number | null, distance: number | null, teleport: boolean, tracking: boolean, height: boolean, shot: boolean, busy: boolean, } | { "type": "note", text: string, };

export type PanelScript = "default" | "cjk_sc" | "cjk_tc" | "ja";

export type Game = { game: number, name: string, favorite: boolean, open: boolean, live: boolean, 
/**
 * Why a run cannot start, worded; none when it can.
 */
blocked: string | null, 
/**
 * The game has a cover: `/art/<game>` serves it once the window has shown it, else answers 404.
 */
art: boolean, };

export type Sheet = { "state": "none" } | { "state": "pending" } | { "state": "failed", why: string, } | { "state": "ready", sections: Array<Section>, cheats: Array<CheatRow>, collections: Array<Collection>, };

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

export type Control = { "kind": "toggle" } | { "kind": "button" } | { "kind": "number", min: number | null, max: number | null, step: number, apply: boolean, add: boolean, once: boolean, } | { "kind": "slider", min: number, max: number, step: number, } | { "kind": "selection", options: Array<string>, presets: Array<number>, apply: boolean, add: boolean, } | { "kind": "readout", options: Array<string>, } | { "kind": "none" };

export type Collection = { name: string, icon: string, };

export type RunState = "idle" | "starting" | "live" | "stopping" | "failed";

export type MapAction = { "type": "found", pin: number, on: boolean, } | { "type": "track", run: number, pin: number, } | { "type": "stop", run: number, pin: number, } | { "type": "teleport", run: number, pin: number, } | { "type": "pin_here", run: number, shot: boolean, };

export type MapScene = { name: string, background: number, sets: Array<MapSet>, groups: Array<MapGroup>, pins: Array<MapPin>, labels: Array<MapLabel>, regions: Array<MapRegion>, };

export type MapSet = { name: string, size: number, min: number, max: number, bounds: [[number, number], [number, number]] | null, };

export type MapGroup = { category: string, name: string, color: number, shown: boolean, };

export type MapPin = { id: number, at: [number, number], name: string, group: number | null, color: number, icon: number | null, teleport: boolean, };

export type MapLabel = { text: string, at: [number, number], color: number, size: number, zoom: [number, number], };

export type MapRegion = { name: string, color: number, thickness: number, zoom: [number, number], outlines: Array<Array<[number, number]>>, };

export type MapProgress = { found: Array<number>, done: number, total: number, };

export type MapCard = { description: string, position: [number, number, number] | null, };

export type Command = { "type": "watch_map", game: number | null, } | { "type": "map", scene: number, action: MapAction, } | { "type": "open", game: number, } | { "type": "favorite", game: number, } | { "type": "start", game: number, } | { "type": "stop", game: number, } | { "type": "set", sheet: number, cheat: number, value: number, } | { "type": "press", sheet: number, cheat: number, } | { "type": "pin", sheet: number, cheat: number, } | { "type": "reset", sheet: number, } | { "type": "collect", sheet: number, name: string, } | { "type": "apply", sheet: number, collection: number, } | { "type": "forget", sheet: number, collection: number, };
