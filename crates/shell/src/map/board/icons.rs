//! My icons: an upload kept off the UI thread and added to the map it was asked on, the pictures of those the map's
//! state holds, and a pin's own icon.

use std::{path::PathBuf, rc::Rc};

use anyhow::Result;
use blocking::unblock;
use client::map::{
    media,
    state::{IconRef, PinEdit},
};
use gpui_kit::{Context, Task};
use image::RgbaImage;

use super::{Board, Target};
use crate::map::pictures::icons;

impl Board {
    /// The pin wears `icon`; `None`, its group's.
    pub fn set_icon(&mut self, target: &Target, icon: Option<IconRef>, cx: &mut Context<Self>) {
        let Some(id) = target.id().filter(|_| self.holds(target)) else { return };
        self.content_mut(cx).edit_pin(&id, PinEdit::Icon(icon));
        self.recount();
        self.save(cx);
        cx.notify();
    }

    /// The icon `file` among My icons of `target`'s map, once kept; `None`: no icon, or the board moved on.
    pub fn import_icon(&mut self, target: Target, file: PathBuf, cx: &mut Context<Self>) -> Task<Option<IconRef>> {
        let dir = self.paths.map_media();
        let kept = unblock(move || -> Result<(String, RgbaImage)> {
            let bytes = media::read_icon(&file)?;
            let icon = icons::decode(&bytes)?;
            Ok((media::keep_icon(&dir, &bytes)?, icon))
        });
        cx.spawn(async move |board, cx| {
            let (name, icon) = kept.await.map_err(|e| log::warn!("icon not kept: {e:#}")).ok()?;
            board.update(cx, |board, cx| board.imported(&target, name.into(), icon, cx)).ok().flatten()
        })
    }

    fn imported(&mut self, target: &Target, name: Rc<str>, icon: RgbaImage, cx: &mut Context<Self>) -> Option<IconRef> {
        if !self.holds(target) {
            return None;
        }
        if let Some((icons, _)) = &self.icons {
            icons.update(cx, |icons, cx| icons.insert(name.clone(), icon, cx));
        }
        let icon = self.saved_mut().add_icon(&name);
        self.save(cx);
        cx.notify();
        Some(icon)
    }

    /// Files came from another PC: My icons that did not load load again.
    pub fn files_came(&self, cx: &mut Context<Self>) {
        let Some((icons, _)) = &self.icons else { return };
        icons.update(cx, |icons, _| icons.retry());
        self.want_icons(cx);
    }

    /// My icons' pictures, for a copy just shown or a state another board changed.
    pub(super) fn want_icons(&self, cx: &mut Context<Self>) {
        let Some((icons, _)) = &self.icons else { return };
        let saved = self.saved.clone().effective();
        let (dir, names) = (self.paths.map_media(), saved.icons().map(|icon| icon.media.clone()).collect::<Vec<_>>());
        icons.update(cx, |icons, cx| icons.want(&dir, names, cx));
    }
}
