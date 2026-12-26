//! Small copies of the user's kept pictures (`client::map::media`), one for every view that draws them: decoded off the
//! UI thread once some view wants one, gone once none does. A window's atlas holds one copy for all its views: a view
//! drops from its window only what no other view there draws.

use std::{path::PathBuf, rc::Rc, sync::Arc};

use blocking::unblock;
use client::map::media;
use gpui_kit::{Context, EntityId, RenderImage, Task, WindowId};
use rustc_hash::{FxHashMap, FxHashSet};

use crate::ui::art;

// A copy at most `SMALL` across: the full picture is decoded only for the lightbox.
const SMALL: u32 = 640;

enum Slot {
    // Dropped with its slot: a picture no view wants stops loading.
    Loading { _load: Task<()> },
    Ready(Arc<RenderImage>),
    Failed,
}

pub struct KeptPictures {
    dir: PathBuf,
    // Each view's window and what it draws there.
    wants: FxHashMap<EntityId, (WindowId, Vec<Rc<str>>)>,
    slots: FxHashMap<Rc<str>, Slot>,
}

impl KeptPictures {
    pub fn new(dir: PathBuf) -> Self {
        Self { dir, wants: FxHashMap::default(), slots: FxHashMap::default() }
    }

    /// `name`'s small copy, once decoded.
    pub fn get(&self, name: &str) -> Option<Arc<RenderImage>> {
        match self.slots.get(name)? {
            Slot::Ready(image) => Some(image.clone()),
            Slot::Loading { .. } | Slot::Failed => None,
        }
    }

    /// What `view` draws in `window` from now on; a clip is no picture. Each loads once while some view wants it, one
    /// that failed again as a view asks anew. What `window` draws no more comes back, for the view to drop there.
    pub fn want(&mut self, view: EntityId, window: WindowId, names: Vec<Rc<str>>, cx: &mut Context<Self>) -> Vec<Arc<RenderImage>> {
        let names: Vec<_> = names.into_iter().filter(|name| !media::is_clip(name)).collect();
        let before = match names.is_empty() {
            true => self.wants.remove(&view),
            false => self.wants.insert(view, (window, names)),
        };
        let drawn: FxHashSet<&Rc<str>> = self.wants.values().filter(|(at, _)| *at == window).flat_map(|(_, names)| names).collect();
        let gone = before.iter().flat_map(|(_, names)| names).filter(|name| !drawn.contains(name)).filter_map(|name| self.get(name));
        let gone = gone.collect();
        self.settle(cx);
        gone
    }

    /// `view` goes, and what only it wanted with it.
    pub fn release(&mut self, view: EntityId, cx: &mut Context<Self>) {
        if self.wants.remove(&view).is_some() {
            self.settle(cx);
        }
    }

    /// Files came (sync): a wanted picture that failed loads again.
    pub fn arrived(&mut self, cx: &mut Context<Self>) {
        self.settle(cx);
    }

    fn settle(&mut self, cx: &mut Context<Self>) {
        let wanted: FxHashSet<&Rc<str>> = self.wants.values().flat_map(|(_, names)| names).collect();
        self.slots.retain(|name, slot| wanted.contains(name) && !matches!(slot, Slot::Failed));
        let missing: Vec<Rc<str>> = wanted.into_iter().filter(|name| !self.slots.contains_key(*name)).cloned().collect();
        for name in missing {
            let load = self.load(name.clone(), cx);
            self.slots.insert(name, Slot::Loading { _load: load });
        }
    }

    fn load(&self, name: Rc<str>, cx: &mut Context<Self>) -> Task<()> {
        let (dir, file) = (self.dir.clone(), name.to_string());
        cx.spawn(async move |pictures, cx| {
            let small = unblock(move || art::small(&media::read(&dir, &file)?, SMALL)).await;
            pictures
                .update(cx, |pictures, cx| {
                    let Some(slot) = pictures.slots.get_mut(&name) else { return };
                    *slot = match small {
                        Ok(small) => Slot::Ready(small),
                        Err(e) => {
                            log::warn!("pin picture not shown: {e:#}");
                            Slot::Failed
                        }
                    };
                    cx.notify();
                })
                .ok();
        })
    }
}
