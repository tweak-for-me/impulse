use std::rc::Rc;

use client::looks::Selected;
use gpui_kit::{App, Context, Subscription, Task, Window};
use model::looks::{At, Code};
use tweak_ui::{Artwork, effects};

use super::Page;
use crate::ui::art;

#[derive(Default)]
pub(super) struct Layers {
    selected: Option<Selected>,
    programs: Option<Vec<Code>>,
    pending: Option<Task<()>>,
    opening: Option<Subscription>,
}

impl Page {
    /// Both a change of look and a new generation of its plugin can replace the stack.
    pub(super) fn dress(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let next = self.owners.settings.read(cx).drawn_plugin().and_then(|id| {
            let client = self.owners.plugins.read(cx).client();
            Selected::find(&client.active(), &id)
        });
        let layers = &mut self.extensions.layers;
        match (&layers.selected, &next) {
            (None, None) => return,
            (Some(old), Some(new)) if old.current(new) => return,
            (Some(old), Some(new)) if old.same_files(new) && layers.programs.is_some() => {
                layers.selected = next;
                layers.show(cx);
                return;
            }
            _ => (),
        }
        let mut layers = Layers { selected: next.clone(), ..Default::default() };
        effects::set_layers(cx, vec![]);
        let load = next.as_ref().filter(|s| s.has_background()).map(background);
        let supplied = load.is_some();
        self.stage().update(cx, |stage, cx| stage.set_background(load, window, cx));
        // A warm shader cache can beat the decode. Don't light an empty street.
        if supplied && self.stage().read(cx).opening() {
            layers.opening = Some(cx.observe(self.stage(), |page, stage, cx| {
                if !stage.read(cx).opening() {
                    let layers = &mut page.extensions.layers;
                    layers.opening = None;
                    layers.show(cx);
                }
            }));
        }
        if let Some(selection) = next {
            layers.pending = Some(cx.spawn(async move |page, cx| {
                let read = selection.clone();
                let ready = blocking::unblock(move || read.prepare()).await;
                let _ = page.update(cx, |page, cx| {
                    let layers = &mut page.extensions.layers;
                    if layers.selected.as_ref().is_some_and(|current| current.current(&selection)) {
                        match ready {
                            Ok(programs) => {
                                layers.programs = Some(programs);
                                layers.show(cx);
                            }
                            Err(error) => log::warn!("look effects not shown: {error:#}"),
                        }
                    }
                });
            }));
        }
        self.extensions.layers = layers;
    }
}

fn background(selection: &Selected) -> Artwork {
    let selection = selection.clone();
    Rc::new(move || {
        let selection = selection.clone();
        Box::pin(blocking::unblock(move || {
            let picture = selection.background().and_then(|bytes| art::picture(&bytes, 8192));
            picture.inspect_err(|error| log::warn!("a look's background not shown: {error:#}")).ok()
        }))
    })
}

impl Layers {
    fn show(&self, cx: &mut App) {
        let (None, Some(selection), Some(programs)) = (&self.opening, &self.selected, &self.programs) else { return };
        if !selection.live() {
            return;
        }
        let layers = selection.layers(programs).map(|layer| effects::Layer {
            at: match layer.at {
                At::Behind => effects::At::Behind,
                At::Over => effects::At::Over,
                At::Button => effects::At::Button,
                At::Panel => effects::At::Panel,
                At::Callout => effects::At::Callout,
                At::Dialog => effects::At::Dialog,
            },
            vertex: layer.code.vertex,
            pixel: layer.code.pixel,
            count: layer.count,
            numbers: layer.numbers,
        });
        effects::set_layers(cx, layers.collect());
    }
}
