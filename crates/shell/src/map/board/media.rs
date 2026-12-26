//! The user's pins' pictures and clips: kept off the UI thread, then added to the pin they were asked for while the
//! board still holds its map.

use std::{io::Cursor, path::PathBuf, rc::Rc};

use anyhow::Result;
use blocking::unblock;
use client::{
    map::{
        media,
        state::{PinEdit, UserPin, pack_of},
    },
    media::Media,
    storage::Paths,
};
use gpui_kit::Context;
use image::ImageFormat;
use model::{Pin, Ref};

use super::Board;
use crate::ui::art::Router;

/// What to keep as a pin's picture or clip.
pub enum Attach {
    File(PathBuf),
    Bytes(Vec<u8>),
    /// A map pin's media, through its cache folder.
    Cached(PathBuf, String),
}

impl Attach {
    /// The map `pin`'s full picture and its clip.
    pub fn of(pin: &Pin, board: &Board) -> Vec<Self> {
        let picture = pin.image.as_ref().map(|image| Self::Cached(Media::Pictures.dir(&board.paths), image.full.clone()));
        let clip = pin.video.clone().map(|url| Self::Cached(Media::Videos.dir(&board.paths), url));
        picture.into_iter().chain(clip).collect()
    }
}

/// The map shown when something was asked for, and a user's pin on it (`None`: the map alone, as for a group made
/// from the sidebar): an attachment, a typed place or a new group lands there or nowhere.
#[derive(Clone)]
pub struct Target {
    map: Ref,
    id: Option<Rc<str>>,
}

impl Target {
    pub(super) fn id(&self) -> Option<Rc<str>> {
        self.id.clone()
    }
}

impl Board {
    pub(in crate::map) fn pin_media(&self) -> Option<(Rc<model::Map>, Paths)> {
        if !self.is_open() {
            return None;
        }
        Some((self.shown()?.0.clone(), self.paths.clone()))
    }

    /// The open mark, taken before a picker opens.
    pub fn mark_target(&self) -> Option<Target> {
        self.target(self.selected_mark()?.clone())
    }

    /// The map shown, for what lands on it alone.
    pub fn map_target(&self) -> Option<Target> {
        let (_, map) = self.shown()?;
        Some(Target { map: map.clone(), id: None })
    }

    pub(super) fn target(&self, id: Rc<str>) -> Option<Target> {
        let target = Target { map: self.id.clone()?, id: Some(id) };
        self.holds(&target).then_some(target)
    }

    /// `target`'s pin of My map's while the board holds its map, shown or not (PIN HERE adds to a closed one): the one
    /// a change may reach.
    pub fn target_pin(&self, target: &Target) -> Option<&UserPin> {
        let id = target.id.as_ref()?;
        self.saved.pin(id).filter(|_| pack_of(id).is_none() && self.holds_map(target))
    }

    pub(in crate::map) fn holds_map(&self, target: &Target) -> bool {
        self.shown().is_some_and(|(_, id)| *id == target.map)
    }

    pub(super) fn holds(&self, target: &Target) -> bool {
        if target.id.is_some() { self.target_pin(target).is_some() } else { self.holds_map(target) }
    }

    /// Keeps `items` and adds them to `target`.
    pub fn attach(&mut self, target: Target, items: Vec<Attach>, cx: &mut Context<Self>) {
        if items.is_empty() || !self.holds(&target) {
            return;
        }
        let (dir, registry) = (self.paths.map_media(), Router::registry(cx));
        let kept = unblock(move || {
            let keep = |item| match item {
                Attach::File(file) => media::import(&dir, &file),
                Attach::Bytes(bytes) => media::keep(&dir, &png_if_bitmap(bytes)?),
                Attach::Cached(cache, url) => client::media::path(&cache, &url, &registry).and_then(|file| media::import(&dir, &file)),
            };
            items.into_iter().filter_map(|item| keep(item).inspect_err(|e| log::warn!("pin media not kept: {e:#}")).ok()).collect()
        });
        cx.spawn(async move |board, cx| {
            let names: Vec<String> = kept.await;
            board.update(cx, |board, cx| board.attached(&target, names, cx)).ok();
        })
        .detach();
    }

    fn attached(&mut self, target: &Target, names: Vec<String>, cx: &mut Context<Self>) {
        let Some(id) = target.id().filter(|_| !names.is_empty() && self.holds(target)) else { return };
        let saved = self.content_mut(cx);
        for name in names {
            saved.edit_pin(&id, PinEdit::AddMedia(name));
        }
        self.save(cx);
        cx.notify();
    }

    /// The file stays: another pin or a later sync may hold it.
    pub fn detach(&mut self, id: &str, name: &str, cx: &mut Context<Self>) {
        self.content_mut(cx).edit_pin(id, PinEdit::RemoveMedia(name.to_owned()));
        self.save(cx);
        cx.notify();
    }
}

/// A bitmap (Windows hands a copied picture over as one) as a PNG: bitmaps are not kept.
fn png_if_bitmap(bytes: Vec<u8>) -> Result<Vec<u8>> {
    if !bytes.starts_with(b"BM") {
        return Ok(bytes);
    }
    let mut png = Cursor::new(Vec::new());
    image::load_from_memory_with_format(&bytes, ImageFormat::Bmp)?.write_to(&mut png, ImageFormat::Png)?;
    Ok(png.into_inner())
}
