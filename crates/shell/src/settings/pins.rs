use std::{cell::OnceCell, collections::HashMap, rc::Rc, sync::Arc};

use blocking::unblock;
use client::map::world;
use gpui_kit::{App, Context, SharedString, Task, WeakEntity};
use model::{
    Solid, SourceId, Stand,
    extensions::{Active, Lifetime},
    looks::{BodyCode, LookSource},
    styles::{Art, Samples, Style, Uniforms},
};

use super::Settings;
use crate::ui::{key, text::t};

#[derive(Default)]
pub(super) struct Packs {
    all: Vec<Pack>,
    pages: HashMap<SourceId, Vec<usize>>,
    labels: Rc<[SharedString]>,
    selected: Option<usize>,
}

pub struct Pack {
    pub style: Style,
    life: Arc<Lifetime>,
    digest: String,
    source: Option<Arc<dyn LookSource>>,
    load: OnceCell<Task<()>>,
    ready: Rc<OnceCell<Option<Arc<Art>>>>,
}

impl Pack {
    fn new(active: &Active, style: &Style) -> Self {
        Self {
            digest: active.digest.clone(),
            style: style.clone(),
            life: active.life.clone(),
            source: active.look_source.clone(),
            load: OnceCell::new(),
            ready: Rc::default(),
        }
    }

    pub fn load(&self, settings: WeakEntity<Settings>, cx: &App) {
        if !self.style.has_art() || !self.life.live() || self.ready.get().is_some() {
            return;
        }
        let Some(source) = &self.source else { return };
        self.load.get_or_init(|| {
            let (style, source, life) = (self.style.clone(), source.clone(), self.life.clone());
            let ready = self.ready.clone();
            cx.spawn(async move |cx| {
                let art = unblock(move || source.art(&style)).await;
                if life.live() {
                    let _ = ready.set(art.inspect_err(|e| log::warn!("pin style: {e}")).ok().map(Arc::new));
                    settings.update(cx, |_, cx| cx.notify()).ok();
                }
            })
        });
    }

    pub fn art(&self) -> Option<&Arc<Art>> {
        self.ready.get()?.as_ref().filter(|_| self.life.live())
    }

    fn rebind(self, active: &Active, style: &Style) -> Self {
        if Arc::ptr_eq(&self.life, &active.life) {
            return self;
        }
        let next = Self::new(active, style);
        if self.digest == active.digest
            && let Some(Some(art)) = self.ready.get()
        {
            let mut art = art.clone();
            if style.body != self.style.body
                && let Some(body) = &style.body
                && let Some((_, values)) = &mut Arc::make_mut(&mut art).body
            {
                *values = body.uniforms();
            }
            let _ = next.ready.set(Some(art));
        }
        next
    }
}

impl Settings {
    pub fn pin_samples(&self, code: BodyCode, values: Uniforms, poses: Vec<Stand>) -> impl Future<Output = Option<Samples>> + use<> {
        let preview = self.preview.clone();
        unblock(move || preview.samples(&code, values, &poses))
    }

    pub fn set_pin_styles(&mut self, active: &[Arc<Active>], cx: &mut Context<Self>) {
        let next = active.iter().flat_map(|a| a.styles.iter().map(move |style| (a, style)));
        let pins = &mut self.pins;
        if pins.all.iter().map(|p| (&p.style.id, p.life.generation)).eq(next.clone().map(|(a, s)| (&s.id, a.life.generation))) {
            return;
        }
        let mut old: HashMap<_, _> = pins.all.drain(..).map(|p| (p.style.id.clone(), p)).collect();
        pins.pages.clear();
        for (a, style) in next {
            if style.has_art() {
                pins.pages.entry(a.id.clone()).or_default().push(pins.all.len());
            }
            let pack = old.remove(&style.id).map_or_else(|| Pack::new(a, style), |p| p.rebind(a, style));
            pins.all.push(pack);
        }
        self.name_pins(cx);
        self.load_pins(cx);
        cx.notify();
    }

    pub(super) fn name_pins(&mut self, cx: &App) {
        self.pins.labels =
            std::iter::once(t(cx, key::PLUGINS_OWN)).chain(self.pins.all.iter().map(|p| p.style.title.clone().into())).collect();
    }

    pub fn pin_choices(&self) -> (&Rc<[SharedString]>, usize) {
        (&self.pins.labels, self.pins.selected.map_or(0, |i| i + 1))
    }

    pub fn pick_pins(&mut self, labels: &Rc<[SharedString]>, at: usize, cx: &mut Context<Self>) {
        if Rc::ptr_eq(labels, &self.pins.labels) {
            let id = at.checked_sub(1).and_then(|i| self.pins.all.get(i)).map(|p| p.style.id.clone());
            self.edit(|prefs| prefs.pin_style = id, cx);
        }
    }

    pub fn pin_page(&self, id: &SourceId, page: usize) -> Option<(&Pack, usize)> {
        let pages = self.pins.pages.get(id)?;
        Some((&self.pins.all[*pages.get(page)?], pages.len()))
    }

    pub fn pin_pack(&self) -> Option<&Pack> {
        self.pins.all.get(self.pins.selected?).filter(|p| p.life.live())
    }

    pub(super) fn load_pins(&mut self, cx: &Context<Self>) {
        self.pins.selected = self.prefs.pin_style.as_ref().and_then(|id| self.pins.all.iter().position(|p| p.style.id == *id));
        if let Some(pack) = self.pin_pack() {
            pack.load(cx.weak_entity(), cx);
        }
    }

    pub fn pin_shader(&self) -> Option<&BodyCode> {
        Some(&self.pin_pack()?.art()?.body.as_ref()?.0)
    }

    pub fn awaiting_body(&self) -> bool {
        self.pin_pack().is_some_and(|p| p.style.body.is_some() && p.ready.get().is_none())
    }

    pub fn world(&self) -> world::Settings {
        let mut world = self.prefs.world;
        // One whose files do not open leaves the user's own.
        if let Some(pack) = self.pin_pack().filter(|pack| !matches!(pack.ready.get(), Some(None))) {
            let design = pack.style.design;
            world.style = design.normal;
            world.design = Some(design);
            world.solid = design.solid.or_else(|| pack.style.body.as_ref().map(|_| Solid::Chevrons));
        }
        world
    }
}

#[cfg(test)]
mod tests {
    use model::{looks::Number, styles::Distance};

    use super::*;

    #[test]
    fn setting_edits_keep_the_shader_but_changed_files_and_stopped_generations_never_draw_it() {
        let active = || Active::new(SourceId::plugin("trail").unwrap(), Arc::default());
        let first = active();
        let mut style = Style {
            id: "plugin-trail/stones".into(),
            title: "Stones".into(),
            description: None,
            design: Default::default(),
            marks: Default::default(),
            body: Some(Distance { shader: "assets/trail.wgsl".into(), size: [0.4, 1.], numbers: vec![Number::Constant(1.)] }),
        };
        let pack = Pack::new(&first, &style);
        let code = BodyCode { key: [6; 32], bytes: Arc::from([42]) };
        let art = Art { body: Some((code.clone(), style.body.as_ref().unwrap().uniforms())), ..Art::default() };
        pack.ready.set(Some(Arc::new(art))).unwrap();
        first.life.retire();
        assert!(pack.art().is_none());
        style.body.as_mut().unwrap().numbers[0] = Number::Constant(7.);
        let second = active();
        let pack = pack.rebind(&second, &style);
        let (shader, values) = pack.art().unwrap().body.as_ref().unwrap();
        assert!(Arc::ptr_eq(&code.bytes, &shader.bytes));
        assert_eq!(values.numbers[0], 7.);
        second.life.stop();
        assert!(pack.art().is_none());
        let mut updated = active();
        updated.digest = "different".into();
        assert!(pack.rebind(&updated, &style).art().is_none());
    }
}
