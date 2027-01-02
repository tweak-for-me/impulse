//! The desktop owns picks, approval and the session's folder watch. The client orders all activation.

mod access;
mod add;
mod adds;
mod approval;
mod authors;
mod browse;
mod fields;
mod local;
pub mod mount;
mod navigation;
mod next;
mod opened;
pub mod part;
mod pins;
mod places;
mod problem;
mod repositories;
mod updates;
mod view;
mod watch;

#[cfg(test)]
pub(crate) use navigation::test_window;

use std::{collections::VecDeque, sync::Arc};

use blocking::unblock;
use client::{
    library::GameId,
    plugins::{Overview, Plugins as Client},
};
use gpui_kit::{Context, Entity, SharedString};
use model::{Failure, SourceId, Value, extensions::Slot};
use tweak_ui::widgets::DialogHandle;

use approval::Card;
pub use navigation::Request;
pub use next::shows;
use part::Side;
pub use view::PluginsView;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Origin {
    Folder,
    Zip,
    Watch,
}

type Command = Box<dyn FnOnce(&Client) -> Result<Option<watch::Start>, Failure> + Send>;

pub struct Plugins {
    settings: Entity<crate::settings::Settings>,
    plugins: Arc<Client>,
    overview: Arc<Overview>,
    warning: Option<tweak_ui::widgets::ToastHandle>,
    browser: Option<DialogHandle>,
    adding: Option<DialogHandle>,
    revision: usize,
    updates: usize,
    quiet: Arc<[SourceId]>,
    order: u64,
    approval: Option<DialogHandle>,
    added: Option<SourceId>,
    /// The games that have a map with it.
    mapped: Vec<(GameId, SharedString)>,
    failure: Option<Failure>,
    /// Until the last of `waiting` is done.
    busy: bool,
    waiting: VecDeque<(Option<approval::Install>, Command)>,
    refresh_pending: bool,
    pick_id: u64,
    watch: Option<watch::Watch>,
}

impl Plugins {
    pub fn new(plugins: Arc<Client>, settings: Entity<crate::settings::Settings>) -> Self {
        Self {
            settings,
            plugins,
            overview: Arc::default(),
            warning: None,
            browser: None,
            adding: None,
            revision: 0,
            updates: 0,
            quiet: Arc::default(),
            order: 0,
            approval: None,
            added: None,
            mapped: Vec::new(),
            failure: None,
            busy: false,
            waiting: VecDeque::new(),
            refresh_pending: false,
            pick_id: 0,
            watch: None,
        }
    }

    pub fn client(&self) -> &Arc<Client> {
        &self.plugins
    }

    pub fn choose(&mut self, id: SourceId, slot: Slot, part: String, on: bool, cx: &mut Context<Self>) {
        self.run(move |plugins| plugins.choose(&id, slot, &part, on), cx);
    }

    pub fn use_own(&mut self, slot: Slot, cx: &mut Context<Self>) {
        self.run(move |plugins| plugins.choose_own(slot), cx);
    }

    /// Puts the part `id` on the other side of its neighbour `other`, past any that show nothing between them.
    pub fn pass(&mut self, slot: Slot, id: SharedString, other: SharedString, side: Side, cx: &mut Context<Self>) {
        self.run(
            move |plugins| {
                let mut ids: Vec<_> = plugins.place(slot, &[]).into_iter().map(|placed| placed.id).filter(|at| *at != id).collect();
                let Some(at) = ids.iter().position(|at| *at == other) else { return Ok(()) };
                ids.insert(at + usize::from(side == Side::After), id.to_string());
                plugins.reorder(slot, ids)
            },
            cx,
        );
    }

    pub fn update_count(&self) -> usize {
        self.updates
    }

    pub fn failure(&self) -> Option<&Failure> {
        self.failure.as_ref()
    }

    pub fn on_stops(&mut self, cx: &mut Context<Self>) {
        let stopped = self.plugins.stopped();
        if self.overview.plugins.iter().any(|p| p.plugin.failure.is_none() && stopped.contains(&p.plugin.id)) {
            self.refresh(cx);
        }
    }

    /// A save can finish while an earlier list read is already in flight.
    pub fn refresh(&mut self, cx: &mut Context<Self>) {
        self.refresh_pending = true;
        if !self.busy {
            self.next(cx);
        }
    }

    fn stop(&mut self, cx: &mut Context<Self>) {
        self.watch = None;
        self.plugins.stop_watching();
        cx.notify();
    }

    /// The client ends a watch, for a reason its page tells; the folder's watcher goes with it.
    fn end_watch(&mut self) {
        self.watch.take_if(|watch| self.plugins.watching().as_ref() != Some(&watch.id));
    }

    fn set_enabled(&mut self, id: SourceId, on: bool, cx: &mut Context<Self>) {
        self.change(id, move |plugins, id| plugins.set_enabled(id, on), cx);
    }

    fn remove(&mut self, id: SourceId, keep: bool, cx: &mut Context<Self>) {
        self.change(id, move |plugins, id| plugins.remove(id, keep), cx);
    }

    pub fn set_value(&mut self, id: SourceId, setting: String, value: Value, cx: &mut Context<Self>) {
        self.change(id, move |plugins, id| plugins.set_value(id, &setting, value), cx);
    }

    fn change(
        &mut self,
        id: SourceId,
        command: impl FnOnce(&Client, &SourceId) -> Result<(), Failure> + Send + 'static,
        cx: &mut Context<Self>,
    ) {
        self.run(move |plugins| command(plugins, &id), cx);
    }

    fn run(&mut self, command: impl FnOnce(&Client) -> Result<(), Failure> + Send + 'static, cx: &mut Context<Self>) {
        self.execute(None, move |plugins| command(plugins).map(|()| None), cx);
    }

    /// In the order asked: a field that saves as it loses the focus must not swallow the press that took it.
    fn execute(
        &mut self,
        install: Option<approval::Install>,
        command: impl FnOnce(&Client) -> Result<Option<watch::Start>, Failure> + Send + 'static,
        cx: &mut Context<Self>,
    ) {
        self.waiting.push_back((install, Box::new(command)));
        if !self.busy {
            self.failure = None;
            self.next(cx);
        }
    }

    fn next(&mut self, cx: &mut Context<Self>) {
        let refresh = || -> Command {
            Box::new(|plugins| {
                plugins.refresh();
                Ok(None)
            })
        };
        let command = self.waiting.pop_front().or_else(|| std::mem::take(&mut self.refresh_pending).then(|| (None, refresh())));
        self.busy = command.is_some();
        cx.notify();
        let Some((install, command)) = command else { return };
        let plugins = self.plugins.clone();
        cx.spawn(async move |this, cx| {
            let done = unblock(move || command(&plugins)).await;
            this.update(cx, |this, cx| {
                let values = |this: &Self| this.brings_maps().and_then(|id| this.installed(id)).map(|plugin| plugin.values.clone());
                let before = values(this);
                this.snapshot(cx);
                // Maps may wait for a key: what it lists is asked again with each value.
                if install.is_none() && before.is_some() && before != values(this) {
                    cx.emit(Request::CountMaps);
                }
                if let Some(install) = install {
                    if done.is_ok() {
                        this.added = install.from.is_none().then(|| install.id.clone());
                        this.mapped.clear();
                        if this.brings_maps().is_some() {
                            cx.emit(Request::CountMaps);
                        }
                        if install.local {
                            this.present(&install.id, None, cx);
                        }
                        cx.emit(install);
                    } else if install.local {
                        cx.emit(Request::Installed);
                    }
                }
                match done {
                    Ok(Some(start)) => {
                        this.watch = Some(start.listen(this.plugins.clone(), cx));
                        this.end_watch();
                    }
                    Ok(None) => {}
                    Err(failure) => this.failure = Some(failure),
                }
                this.next(cx);
            })
            .ok();
        })
        .detach();
    }
}

/// Plugin patches extend the same base in a tile as on the screen.
pub(crate) fn miniature(patch: &client::looks::Patch) -> gpui_kit::ImageSource {
    let (knobs, overrides) = tweak_theme::read(&[&tweak_theme::base(), patch]);
    tweak_ui::widgets::miniature(&tweak_theme::resolve(&knobs, &overrides, None))
}

fn brand() -> gpui_kit::ImageSource {
    static MARK: std::sync::LazyLock<Arc<gpui_kit::Image>> =
        std::sync::LazyLock::new(|| Arc::new(gpui_kit::Image::from_bytes(gpui_kit::ImageFormat::Svg, logo::svg().into_bytes())));
    MARK.clone().into()
}

pub struct TryLook(pub SourceId, pub usize);
impl gpui_kit::EventEmitter<TryLook> for Plugins {}
impl Plugins {
    pub fn settings(&self) -> impl Iterator<Item = (&model::Installed, &model::Setting)> {
        self.overview.plugins.iter().flat_map(|row| row.plugin.settings.iter().map(move |field| (&row.plugin, field)))
    }
    pub fn installed(&self, id: &SourceId) -> Option<&model::Installed> {
        self.overview.row(id).map(|row| &row.plugin)
    }
    pub fn looks(&self) -> impl Iterator<Item = (&model::Installed, &model::looks::Look)> {
        self.overview
            .plugins
            .iter()
            .map(|r| &r.plugin)
            .filter(|p| p.enabled && p.failure.is_none() && !self.plugins.safe_mode())
            .flat_map(|p| p.looks.iter().map(move |look| (p, look)))
    }
    pub fn icon(&self, p: &model::Installed) -> Option<gpui_kit::ImageSource> {
        p.about.icon.as_ref().map(|art| gpui_kit::SharedString::from(self.plugins.own_picture(p, art)).into())
    }
}
