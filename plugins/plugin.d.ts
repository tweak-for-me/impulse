// Everything a script gets and may return. In main.js an editor completes and checks it with these three lines:
//   // @ts-check
//   /// <reference path="plugin.d.ts" />
//   /** @type {Impulse.Main} */ (over `function main`)
// Impulse checks every answer by the same rules, and refuses a field it does not know.

declare namespace Impulse {
  /** Handles name a game, a run, a collection or a pin until the plugin stops. Read them anew each time, never store one. */
  type Handle = number
  type Id = string

  /** One entry of manifest.styles. See SHADERS.md for the function and SVG contracts. */
  interface PinStyle {
    id: Id
    title: string
    description?: string
    /** Built-in fallback. Without a design the flat marks are round. */
    design?: {
      normal: PinShape
      tracked: PinShape
      aimed: PinShape
      solid?: 'Medal' | 'Beacon' | 'Chevrons' | null
      body_percent: number
      tint?: number
      body_tint?: number
    }
    body?: {
      shader: `assets/${string}.wgsl`
      size: [halfWidth: number, height: number]
      /** Up to 16 constants or ids of number or switch settings. */
      numbers?: (number | Id)[]
    }
    marks?: Partial<Record<'normal' | 'tracked' | 'aimed', `assets/${string}.svg`>>
  }
  type PinShape = 'Round' | 'Flag' | 'Icon' | 'Diamond'

  /** What main.js declares: `function main({ call, locale, settings })`. It returns plain JSON, never a promise. */
  type Main = (request: {
    call: Call
    /** The closest of the plugin's `locales` to the user's language. */
    locale: string
    /** By the id of each field of the manifest's `settings`. */
    settings: Record<Id, any>
  }) => Answer

  interface Call {
    /** `extension` for everything but a source of maps, whose calls are `titles`, `maps` and `map`. */
    kind: 'extension' | 'titles' | 'maps' | 'map'
    input: Input
  }

  interface Input {
    /** The `id` of the contribution called. */
    item: Id
    message: Message
    /** What the last answer gave as `state`; null at first. */
    state: any
    /** The topics it may read, by name: the granted ones, or those of its `inputs`. */
    topics: Partial<Topics>
    /** Seconds since 1970. */
    now: number
  }

  type Message = { id?: Id; row?: any; input?: any; data?: any } & (
    /** The first view, an index for the search, a job's first run. */
    | { kind: 'mount' }
    /** Something in the view was used. `row`: the id of the list's row it is in, as its `id` field has it. `input`: what every field holds, by key. */
    | { kind: 'action'; id: Id; value: any; row?: any; input: Record<Id, string> }
    /** A command, a menu item, a hotkey, or a result of the search (`id`). */
    | { kind: 'press'; id?: Id }
    | { kind: 'event'; name: 'run.live'; data: { run: Handle; game: Handle } }
    | { kind: 'event'; name: 'run.ended'; data: { run: Handle; game: Handle; failed: boolean } }
    /** `pins`: the first 32 of `count`. */
    | { kind: 'event'; name: 'pin.found'; data: { map: Handle; count: number; pins: { pin: Handle; name: string | null }[] } }
    | { kind: 'tick' }
    /** The `work` an answer asked for: this call has the network, up to a minute, and returns `{ data }` alone. */
    | { kind: 'work'; id: Id; input: any }
    /** What that work gave. */
    | { kind: 'done'; id: Id; data: any }
    | { kind: 'done'; id: Id; error: 'offline' | 'failed' }
  )

  interface Answer {
    /** Takes the place of the last one. Left out, that stays. */
    view?: View
    /** Kept for this screen while it is open, up to 1 MB. Left out, the last one stays; null clears it. */
    state?: any
    /** At most 16, and only to an action, a press or an event. The view follows the topics: none of them is a promise. */
    operations?: Operation[]
    /** Of a `search`: at most 256 commands, filtered by Impulse. */
    results?: { id: Id; title: string }[]
    /** Of a `background` job: 60 to 86400. Left out, the job is over. */
    again_seconds?: number
    /** Of a screen: one call with the network. A new one takes the place of the last. */
    work?: { id: Id; input?: any }
  }

  /** Each needs its permission. A game to open or play is the one of the row or button pressed. */
  type Operation =
    | { kind: 'play'; game: Handle } // write.run
    | { kind: 'set-collection'; run: Handle; collection: Handle; on: boolean } // write.collection
    | { kind: 'set-value'; run: Handle; cheat: number; value: number } // write.value
    | { kind: 'set-favorite'; game: Handle; on: boolean } // write.favorite
    | { kind: 'select-game'; game: Handle } // write.selection
    | { kind: 'look-again' } // write.selection: the library is listed again
    | { kind: 'desktop' } // write.selection: from the full-screen home to the window
    | { kind: 'set-found'; pin: Handle; on: boolean } // write.found
    | { kind: 'set-setting'; setting: 'banner' | 'with-trainer-only'; on: boolean } // write.setting

  /** `read.<topic>` lets a view and the script read it. A topic with nothing to tell is null. */
  interface Topics {
    run: { active: boolean; state: 'idle' | 'starting' | 'live' | 'stopping'; game: Handle | null; name: string | null; since: number | null; live: Handle[] }
    /** The one on the screen. */
    game: Game | null
    games: Game[]
    /** The mods and collections of the game on the screen. */
    sheet: { run: Handle | null; game: Handle; cheats: Cheat[]; collections: { collection: Handle; name: string; mods: number }[] } | null
    /** `values` by the mod's place, `on` the places of those that are on. */
    values: { run: Handle | null; values: (number | null)[]; on: number[]; collection: Handle | null } | null
    map: { map: Handle; name: string; found: number; total: number } | null
    player: { x: number; y: number; z: number | null } | null
    settings: { banner: boolean; 'with-trainer-only': boolean }
  }

  interface Game {
    game: Handle
    name: string
    favorite: boolean
    mods: number | null
    /** Whether there are mods: now, once they are updated, or not. */
    state: 'ready' | 'update' | 'none'
    store: string | null
    /** Names a `picture` takes. */
    cover: string | null
    hero: string | null
    icon: string | null
    played: { at: number; when: string; seconds: number; spent: string } | null
  }

  interface Cheat {
    /** Its place in the sheet. */
    cheat: number
    name: string
    kind: 'toggle' | 'number' | 'slider' | 'button' | 'selection' | 'readout' | 'text' | 'unknown'
    note: string | null
    category: string | null
    parent: number | null
    /** Whether `set-value` takes it. */
    settable: boolean
    min: number; max: number; step: number
    options: { value: number; label: string }[]
    /** The collections it is in. */
    in: Handle[]
  }

  // --- What a view reads. Impulse follows these by itself: nothing here calls the script again.

  /**
   * `run.active`, up to 8 names. Beside the topics: `state` is the plugin's storage by key, `input` what the fields hold by key,
   * `focus.here` the key in focus and `focus.<list>` its chosen row, `time.now` seconds since 1970. In a list, `row` is the row.
   * In steps, a name may itself be read: `['state', { path: 'game.name' }]`.
   */
  type Path = { path: string | [string, ...(string | { path: string })[]] }
  type Read = Path & { format?: 'count' | 'whole' | 'decimal' | 'percent' | 'clock' }
  type Formatted = { format?: 'whole' | 'decimal' | 'percent' | 'clock' }
  /** `has: [list, value]`. Of two but for `and` and `or`, which take 2 to 8. */
  type Flag = boolean | Path | { not: Flag } | { and: Flag[] } | { or: Flag[] } | { eq: Value[] } | { lt: Num[] } | { gt: Num[] }
    | { has: Value[] } | Choice
  /** `tally: [list, flag]` counts the rows for which the flag holds; in it `row` is the row. */
  type Num = number | Read | ({ add: Num[] } | { sub: Num[] } | { mul: Num[] } | { div: Num[] } | { tally: [Path, Flag] } | Choice) & Formatted
  type Text = string | Num | { join: Value[] } | Choice
  /** The flag, the value when it holds, the other. */
  type Choice = { if: Value[] }
  type Value = Text | Flag

  // --- The view.

  type View = Node & {
    /** Seen from afar: larger, and moved by a controller or the arrows. For a `home`. */
    large?: boolean
    /** The action Esc and B send in place of leaving the screen. */
    back?: Id
    /** The key of what has the focus at first. */
    focus?: Id
    /** The line of a controller's buttons. Only x and y take an action, at most 16. */
    hints?: { button: 'a' | 'b' | 'x' | 'y' | 'lb-rb'; label: Text; when?: Flag; action?: Id; value?: Value }[]
  }

  /** At most 256 nodes, 24 deep. */
  type Node = Placed & (Group | Card | List | Leaf | Tile | Button | Control | Empty | Callout)

  interface Placed {
    /** What `input`, `focus` and the next view know it by: letters, digits, - and _. Its place, when left out. */
    key?: Id
    when?: Flag
    width?: Length
    height?: Length
  }

  type Length = 'fit' | 'fill' | number | `${number}%`
  type Gap = 'none' | 'tight' | 'normal' | 'wide' | number
  type Side = 'start' | 'center' | 'end'
  type Tone = 'normal' | 'quiet' | 'accent' | 'good' | 'warning' | 'bad'
  type Ratio = '1:1' | '3:4' | '4:5' | '8:9' | '2:3' | '16:9' | '16:10'

  interface Group {
    kind: 'column' | 'row' | 'stack'
    children: Node[]
    gap?: Gap
    /** One for all sides, or above and below, then left and right. */
    pad?: Gap | [Gap, Gap]
    /** Along it, and across it. */
    align?: Side | 'spread'
    stand?: Side | 'spread'
    /** Of a row. */
    wrap?: boolean
    scroll?: boolean
    /** Darkens what is behind it, for words over a picture. */
    shade?: boolean
  }

  /** With an action it is one button. */
  type Card = Partial<Press> & { kind: 'card'; children: Node[]; gap?: Gap; selected?: Flag }

  interface Press {
    action: Id
    value?: Value
    disabled?: Flag
    /** Why it is disabled. */
    reason?: Text
  }

  type Leaf =
    | { kind: 'text'; text: Text; role?: 'title' | 'heading' | 'body' | 'hint' | 'label' | 'figure' | 'code'; tone?: Tone; lines?: number; align?: Side }
    | { kind: 'stat'; label: Text; value: Text; look?: 'stacked' | 'line'; tone?: Tone }
    /** Written here, up to 20,000 characters, or at a path. No HTML and no pictures. */
    | { kind: 'markdown'; text: string | Path }
    /** `src`: `assets/...`, `https://` on one of its hosts, or a game's `cover`, `hero` or `icon`. */
    | { kind: 'picture'; src: Text; alt: Text; ratio?: Ratio | 'none'; fit?: 'cover' | 'contain'; look?: 'framed' | 'plain' }
    | { kind: 'icon'; name: Glyph; tone?: Tone; alt?: Text }
    | { kind: 'badge'; label: Text; tone?: Tone; look?: 'filled' | 'outline'; icon?: Glyph }
    /** `value` is 0 to 1; without one it only moves. */
    | { kind: 'progress'; value?: Num; label?: Text; number?: boolean }
    | { kind: 'divider'; label?: Text }
    | { kind: 'space' }

  type Empty = { kind: 'empty' } & Place
  interface Place { title: Text; text?: Text; icon?: Glyph; actions?: [ButtonFace] | [ButtonFace, ButtonFace] }

  interface Callout { kind: 'callout'; title?: Text; text?: Text; tone?: 'normal' | 'accent' | 'warning' | 'bad'; action?: ButtonFace }

  type Button = { kind: 'button' } & ButtonFace
  /** A label, or an icon and its `alt`. */
  type ButtonFace = Press & { label?: Text; icon?: Glyph; alt?: Text; look?: 'main' | 'usual' | 'quiet'; tone?: 'normal' | 'bad'; busy?: Flag }

  /** A picture that is a button, with its words under it. Of several notes or corners the first whose `when` holds shows. */
  type Tile = Partial<Press> & {
    kind: 'tile'; title: Text; picture?: Text; ratio?: Ratio; selected?: Flag
    note?: Note | Note[]; corner?: Note | Note[]
  }
  interface Note { icon?: Glyph; text?: Text; tone?: Tone; when?: Flag }

  /** The action gets the new value. Tabs, segmented, select and input keep theirs without one, in `input.<key>`. */
  type Control = Partial<Press> & { label?: Text; hint?: Text } & (
    | { kind: 'toggle'; action: Id; value: Flag }
    | { kind: 'slider' | 'steps'; action: Id; value: Num; min: Num; max: Num; step: Num; unit?: Text }
    /** 2 to 8 tabs, 2 to 5 segments. */
    | { kind: 'tabs' | 'segmented'; options: Options }
    | { kind: 'select'; options: Options; placeholder?: Text }
    /** `limit`: of characters, 200 when left out, 1000 at most. */
    | { kind: 'input'; type?: 'text' | 'number' | 'search'; placeholder?: Text; error?: Text; limit?: number }
  )
  type Option = { id: Id; label: Text; count?: Text }
  /** Written out, or the rows of a topic: `id`, `label` and `count` then name fields of a row. */
  type Options = Option[] | { first?: Option[]; items: Path; id: string; label: string; count?: string }

  /** One template for up to 50,000 rows; only those on the screen are drawn. At most 8 in a view. */
  type List = {
    items: Path
    /** The field of a row that tells it from the others. */
    id: string
    /** A press on a row; the message has its id in `row`. */
    action?: Id
    filter?: Flag
    /** A field of a row, and whether the largest is first. */
    sort?: string | { by: string; down?: boolean }
    limit?: number
    gap?: Gap
    empty?: string | Place
  } & (
    | { kind: 'list'; row: Node; rows?: 'small' | 'normal' | 'large'; look?: 'plain' | 'framed' }
    /** `least`: the least width of a tile, of a shelf its width. `tall`: its height, needed unless it is a `tile`. */
    | { kind: 'grid' | 'shelf'; tile: Node; least: number; tall?: number; lead?: boolean | { when?: Flag; label?: Text; text?: Text } }
  )

  type Glyph =
    | 'auto' | 'bell' | 'bug' | 'camera' | 'check' | 'clock' | 'close' | 'cloud' | 'code' | 'coins' | 'compass' | 'crosshair' | 'crown'
    | 'download' | 'edit' | 'external' | 'eye' | 'file' | 'flame' | 'folder' | 'gem' | 'ghost' | 'heart' | 'help' | 'info' | 'keyboard'
    | 'layers' | 'lock' | 'map' | 'minus' | 'mods' | 'palette' | 'pin' | 'play' | 'plus' | 'rocket' | 'search' | 'settings' | 'shield'
    | 'skull' | 'star' | 'swords' | 'sync' | 'table' | 'trash' | 'undo' | 'volume' | 'warn' | 'zap'

  // --- What the host does for a call.

  /**
   * Any call but a rule's has the plugin's own files and storage. The network is for a source's calls, a finder's, `work`, a
   * background job, and the mount of `info` and `search`. A refusal throws an Error with `kind` and `message`.
   */
  type Request =
    | { kind: 'http'; url: string }
    /** What is inside a .zip, as JSON; with `index` one file of it. */
    | { kind: 'archive'; url: string; index?: number }
    /** The files of a GitHub tree with one of these endings, as JSON. */
    | { kind: 'paths'; url: string; extensions: string[] }
    /** Each match of a regular expression in a page, one in a line. */
    | { kind: 'scan'; url: string; pattern: string }
    | { kind: 'match'; pattern: string; text: string }
    | { kind: 'asset'; path: string }
    /** JSON, null when there is none. 2 MB in 1024 keys. Needs the `storage` permission. */
    | { kind: 'storage-get'; key: string }
    | { kind: 'storage-put'; key: string; value: any }
    | { kind: 'storage-delete'; key: string }
}

declare function host(request: Impulse.Request): string
declare function bytes(request: Impulse.Request): Uint8Array
/** A line for the plugin's log, seen while its folder is watched. Begin it with `warn: ` or `error: ` for that level. */
declare function log(text: string): void
