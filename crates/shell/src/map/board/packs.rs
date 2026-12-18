//! Packs on the board: My map written as one, a file read as one and taken in, off the UI thread, one at a time; and
//! COMPARE ON MAP.

use std::{borrow::Cow, path::PathBuf, rc::Rc};

use anyhow::anyhow;
use blocking::unblock;
use client::map::{
    pack,
    state::{Export, Hide, Layers, Pack, PackFile, PackFit, PackInfo, PackShare, Saved},
};
use gpui_kit::{AppContext as _, Context, Task};
use model::{Failure, Map, Ref};
use rustc_hash::{FxHashMap, FxHashSet};

use super::{Board, BoardEvent, Target};
use crate::Load;

impl Board {
    /// Remote viewers and shared routes use enabled packs even during a desktop preview.
    pub(in crate::map) fn effective(&self) -> Cow<'_, Saved> {
        let mut saved = Cow::Borrowed(self.saved.as_ref());
        if saved.original() {
            saved.to_mut().set_original(false);
        }
        saved
    }

    pub(in crate::map) fn effective_layers(&self, map: &Map, saved: &Saved) -> Rc<Layers> {
        if self.saved.original() { Rc::new(Layers::new(map, saved)) } else { self.layers.clone() }
    }

    /// My map as a pack of `about`'s words, of the map named `title`; `None` while no map is up.
    pub fn pack(&self, title: &str, about: PackInfo, share: PackShare) -> Option<Export> {
        let (_, id) = self.shown()?;
        Some(self.saved.export(id, title, about, share))
    }

    /// About how large `export` would be.
    pub fn pack_size(&self, export: Export) -> blocking::Task<u64> {
        let media = self.paths.map_media();
        unblock(move || pack::size(&export, &media))
    }

    /// Writes My map of `map`, while it is up, as a pack (`pack`'s) to `file`. Its revision is taken at once, written
    /// or not: two exports never share one.
    pub fn export_pack(
        &mut self,
        map: &Ref,
        title: &str,
        about: PackInfo,
        share: PackShare,
        file: PathBuf,
        cx: &mut Context<Self>,
    ) -> Task<Result<(), Failure>> {
        if self.shown().is_none_or(|(_, shown)| shown != map) {
            return Task::ready(Err(anyhow!("not the map shown").into()));
        }
        let export = self.saved_mut().reserve(map, title, about, share);
        self.save(cx);
        let media = self.paths.map_media();
        cx.background_spawn(async move { Ok(unblock(move || pack::write(&file, &export, &media)).await?) })
    }

    pub fn compare(&self) -> Option<Compare> {
        self.compare
    }

    /// Whether COMPARE ON MAP is offered for pack `id`: on, and not comparing yet.
    pub fn can_compare(&self, id: &str) -> bool {
        self.saved.pack_on(id) && self.compare.is_none()
    }

    /// COMPARE ON MAP from a pack: WITH PACKS first.
    pub fn start_compare(&mut self, cx: &mut Context<Self>) {
        self.set_compare(Some(Compare::WithPacks), cx);
    }

    /// COMPARE ON MAP in `compare`'s way, `None` ending it; begun only while a map is up.
    pub fn set_compare(&mut self, compare: Option<Compare>, cx: &mut Context<Self>) {
        if compare == self.compare || compare.is_some() && !matches!(self.map, Load::Ready(_)) {
            return;
        }
        self.compare = compare;
        let original = compare == Some(Compare::Original);
        if self.saved.original() != original {
            self.saved_mut().set_original(original);
        }
        self.repacked(cx);
    }

    /// Switches pack `id` on or off, here.
    pub fn toggle_pack(&mut self, id: &str, cx: &mut Context<Self>) {
        self.saved_mut().toggle_pack(id);
        self.repacked(cx);
    }

    /// REMOVE PACK `id` of `target`'s map while it shows, not while one is on its way in.
    pub fn remove_pack(&mut self, target: &Target, id: &str, cx: &mut Context<Self>) -> Result<(), Failure> {
        if !self.holds(target) {
            return Ok(());
        }
        let Some(map) = self.id.clone().filter(|_| !self.packing && self.saves && self.saved.writes()) else {
            return Err(anyhow!("a pack on its way, or the state not kept on disk").into());
        };
        let files = self.paths.map_files(&map);
        self.saved_mut().remove_pack(&files, id)?;
        self.repacked(cx);
        Ok(())
    }

    /// After a pack came, went or was switched: what shows, its icons, and no card of a pin gone with it.
    fn repacked(&mut self, cx: &mut Context<Self>) {
        if self.mark.as_ref().is_some_and(|id| self.saved.pin(id).is_none()) {
            self.mark = None;
            cx.emit(BoardEvent::Selected);
        }
        self.recount();
        self.want_icons(cx);
        cx.emit(crate::map::PanelChange::Content);
        self.filtered(cx);
    }

    /// The pack in `file`, checked.
    pub fn read_pack(file: PathBuf) -> blocking::Task<Result<PackFile, Failure>> {
        unblock(move || pack::read(&file).map_err(Failure::from))
    }

    /// What taking `offer` in would do on the map shown; `None` while none is up.
    pub fn fit(&self, offer: &PackFile) -> Option<PackFit> {
        let (_, id) = self.shown()?;
        Some(self.saved.fit(offer, id))
    }

    /// Takes `offer` in on map `map`, its progress when `progress`: its media and file first, then the state, while
    /// the board still holds that map. My map's own export puts My map back as it holds it.
    pub fn import_pack(&mut self, map: Ref, offer: PackFile, progress: bool, cx: &mut Context<Self>) -> Task<Result<(), Failure>> {
        // State kept in memory only would lose the found marks, and a folder made for the pack ends the takeover of
        // an older file.
        let writes = self.saves && self.saved.writes();
        let fit = self.fit(&offer).filter(|fit| fit.takes());
        let Some(fit) = fit.filter(|_| !self.packing && writes && self.id.as_ref() == Some(&map)) else {
            return Task::ready(Err(anyhow!("not the map shown, not kept on disk, or a pack on its way").into()));
        };
        self.packing = true;
        let (media, files, own) = (self.paths.map_media(), self.paths.map_files(&map), fit == PackFit::Own);
        cx.spawn(async move |board, cx| {
            let (offer, kept) = unblock(move || {
                let kept = if own { pack::take_media(&offer, &media) } else { pack::install(&offer, &media, &files) };
                (offer, kept)
            })
            .await;
            board.update(cx, |board, cx| {
                board.packing = false;
                kept?;
                let Some((shown, id)) = board.shown() else { return Err(anyhow!("the map is loading again").into()) };
                if *id != map {
                    return Err(anyhow!("another map is shown").into());
                }
                let shown = shown.clone();
                if own {
                    board.saved_mut().restore(&shown, &offer, progress)?;
                    // An open card shows its pin as it was.
                    cx.emit(BoardEvent::MarkMoved);
                } else {
                    board.saved_mut().add_pack(&shown, &offer, progress)?;
                }
                board.repacked(cx);
                Ok(())
            })?
        })
    }
}

/// COMPARE ON MAP: the map as no pack changes it, or with the packs on and what they change marked.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Compare {
    Original,
    WithPacks,
}

/// What WITH PACKS marks: the map's pins the packs on hide, by index, and the packs' copies by id, each with the index
/// of the pin it stands in for.
pub struct Changed {
    pub hidden: Vec<usize>,
    pub copies: FxHashMap<Rc<str>, usize>,
}

/// What WITH PACKS marks of `map`.
pub(super) fn changed(map: &Map, saved: &Saved, layers: &Layers) -> Changed {
    let index: FxHashMap<&str, usize> = map.pins.iter().enumerate().map(|(at, pin)| (pin.id.as_str(), at)).collect();
    let copies: FxHashMap<Rc<str>, usize> =
        (saved.packs_on().flat_map(Pack::pins)).filter_map(|pin| Some((pin.id.clone(), *index.get(pin.stands_for()?)?))).collect();
    let replaced: FxHashSet<usize> = copies.values().copied().collect();
    // One a copy stands in for has its arrow, not a ring.
    let hidden = (0..map.pins.len()).filter(|&at| layers.hider(at) == Hide::Packs && !replaced.contains(&at)).collect();
    Changed { hidden, copies }
}
