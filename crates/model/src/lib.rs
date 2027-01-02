//! What the UI, a run and the sources share, in no source's terms.

mod art;
mod chord;
mod cloud;
mod engine;
mod failure;
mod frame;
mod game;
mod ids;
mod map;
mod overlay;
mod plugin;
mod process;
mod run;
mod source;
mod store;
mod text;
mod trainer;
pub mod trouble;

pub use art::{AntiCheat, Art, Image};
pub use chord::{Chord, Held, Key, Modifiers, Trigger, is_generic, keyboard, mouse};
pub use cloud::{Cloud, CloudAccount, Consent, Object};
pub use engine::Engine;
pub use failure::{Failure, FailureKind};
pub use frame::Frame;
pub use game::{AppKind, Game, Install, Locator, Match, Offer, Standalone};
pub use ids::{EngineId, Ref, SourceId};
pub use map::{
    AccountMap, AccountPin, Category, Glyph, Group, Icon, Label, Level, Map, MapOffer, PIN_LINK, Picture, Pin, Places, Point, Region,
    TileSet, Tiles,
};
pub use overlay::{
    Body, Camera, Canvas, CanvasEvent, Cursor, Fence, Layers, OverlayDll, Projected, ProjectedBody, Projection, Rect, Scene, Sight, Solid,
    Sprite, Stand, Surface, Texture, World, WorldAim, WorldDistance, WorldMark,
};
pub use plugin::{Approval, Installed, PluginHost, Setting, SettingKind, Value};
pub use process::{Pick, Process, Rival, Rule, Target, file_in, normalize_folder};
pub use run::{Attach, Event, Live, Runner, Session};
pub use source::{
    Account, AccountMaps, Accounts, Caches, Capabilities, Clear, Code, Downloads, Draft, Elsewhere, Files, Folder, Folders, Form, Games,
    ImportKind, ImportStage, ImportStep, Imported, Imports, Maps, Part, Setup, SignIn, Snapshot, Source, Step, Store, Title, Titles,
    Trainers, Trust, Version, channel,
};
pub use store::{Origin, StoreId};
pub use text::{Arg, Locale, Text};
pub use trainer::{Apply, Args, Cheat, Kind, Launch, Plan, Shown, Trainer, TrainerVersion};
