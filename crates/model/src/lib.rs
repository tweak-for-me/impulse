//! What the UI, a run and the sources share, in no source's terms.

mod art;
pub mod automation;
mod chord;
mod cloud;
pub mod discovery;
mod engine;
pub mod extensions;
mod failure;
mod frame;
mod game;
mod ids;
pub mod looks;
mod map;
pub mod market;
mod overlay;
pub mod panels;
mod plugin;
mod process;
mod run;
mod source;
mod store;
pub mod styles;
mod text;
mod trainer;
pub mod trouble;
pub mod visits;

pub use art::{AntiCheat, Art, Image};
pub use chord::{Chord, Held, Key, Modifiers, Trigger, is_generic, mouse};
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
pub use plugin::{
    Approval, Installed, Mistake, OWN_DATA, PluginHost, PluginOrigin, PluginPage, Refusal, Replaced, Setting, SettingKind, Value, Wrong,
};
pub use process::{Pick, Process, Rival, Rule, Target, file_in, normalize_folder};
pub use run::{Attach, Event, Live, Runner, Session};
pub use source::{
    Account, AccountMaps, Accounts, Caches, Capabilities, Clear, Code, Downloads, Draft, Elsewhere, Files, Folder, Folders, Form, Games,
    ImportKind, ImportStage, ImportStep, Imported, Imports, Maps, Part, Setup, SignIn, Snapshot, Source, Step, Store, Title, Titles,
    Trainers, Trust, Version, channel,
};
pub use store::{Origin, StoreId};
pub use text::{Arg, Locale, Text, clean, unseen};
pub use trainer::{Apply, Args, Cheat, Kind, Launch, Plan, Shown, Trainer, TrainerVersion};
