//! Bind one generation to its UI owners. Only a completed, current view can displace native content.

use std::{collections::HashMap, rc::Rc};

use client::library::GameId;
use gpui_kit::{App, Context, Entity, WeakEntity, Window, prelude::*};
use model::extensions::Slot;
use tweak_ui::{
    Role,
    widgets::{Spotted, spot, toast},
};

use super::{Page, owners::Owners};
use crate::{
    automation::{Asked, Topics},
    discovery,
    home::{Left, Shown},
    hotkeys::{ExtraKey, ExtraPressed},
    library::{Actions, GameChosen, Library},
    map::{MapChange, MapsEvent},
    plugins::{
        Request,
        mount::{Mount, Ready, Refused},
        part::{Ask, Part, Seen},
    },
    run::RunEvent,
    search,
    settings::{ExtraTab, SettingsLink, SettingsTab},
    ui::{
        Credit, anchor, key, say,
        text::{t, tf},
    },
};

#[derive(Default)]
pub(super) struct Extensions {
    mounts: Vec<(String, Entity<Mount>)>,
    finders: Vec<(String, u64, Option<String>, Entity<discovery::Search>)>,
    search: Option<tweak_ui::widgets::DialogHandle>,
    /// In the status bar, in their order.
    pub(super) status: Vec<Part>,
    pub(super) layers: super::layers::Layers,
    after_overlay: Option<WeakEntity<Mount>>,
    /// The game whose map opens once its source has answered.
    map_of: Option<GameId>,
    spotted: Option<Spotted>,
    bound: bool,
}

impl Page {
    pub(super) fn bind_extensions(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        cx.observe_global_in::<crate::ui::Look>(window, Self::dress).detach();
        // Settings cannot open until the overlay has given the window back.
        cx.observe(&self.owners.layer, |page, layer, cx| {
            if !layer.read(cx).is_over()
                && let Some(mount) = page.extensions.after_overlay.take()
            {
                _ = mount.update(cx, |_, cx| cx.emit(Ask::Why));
            }
        })
        .detach();
        self.owners.plugins.update(cx, |p, cx| {
            p.listen(cx);
            p.notice(window, cx);
        });
        cx.subscribe_in(&self.owners.plugins, window, |page, plugins, request: &Request, window, cx| match request {
            Request::CheckApp => page.owners.updates.update(cx, |u, cx| u.check(cx)),
            Request::Resources => page.open_at(crate::settings::SettingsLink::Tab(crate::settings::SettingsTab::Resources), window, cx),
            Request::Extra(id) => page.open_at(crate::settings::SettingsLink::Extra(id.clone().into()), window, cx),
            Request::FindTables => page.extensions.search = discovery::open(&page.owners.library, None, window, cx),
            Request::ChooseTables => {
                let library = &page.owners.library;
                if library.read(cx).import_kinds().is_empty() {
                    page.open_at(SettingsLink::Tab(SettingsTab::Sources), window, cx);
                } else if let Some(game) = library.read(cx).opened().cloned() {
                    crate::library::choose_for(library, &game.id, window, cx);
                } else {
                    say(toast(t(cx, key::DROP_OPEN)), window, cx);
                }
            }
            Request::Active => page.refresh_extensions(window, cx),
            Request::Browse(kind, id) => plugins.update(cx, |plugins, cx| plugins.open_browser(*kind, id.clone(), window, cx)),
            Request::Where(part) => page.show_where(part, window, cx),
            Request::CountMaps => page.owners.maps.update(cx, |maps, cx| maps.read_titles(cx)),
            Request::OpenMap(game) => page.open_map(game, window, cx),
            Request::Installed | Request::Repositories | Request::Places | Request::Present(..) => {
                page.open_at(SettingsLink::Tab(SettingsTab::Plugins), window, cx)
            }
        })
        .detach();
        cx.observe_in(&self.owners.agreements, window, |page, _, window, cx| page.refresh_extensions(window, cx)).detach();
        cx.observe_in(&self.owners.first_run, window, |page, _, window, cx| page.refresh_extensions(window, cx)).detach();
        cx.subscribe(&self.owners.maps, |page, maps, event: &MapsEvent, cx| {
            if matches!(event, MapsEvent::Titled) {
                page.owners.plugins.update(cx, |plugins, cx| {
                    let Some(source) = plugins.brings_maps() else { return };
                    let games = maps.read(cx).mapped_by(source, cx);
                    plugins.set_mapped(games, cx);
                });
            }
        })
        .detach();
        cx.subscribe_in(&self.owners.maps, window, |page, _, change: &MapChange, window, cx| {
            if matches!(change, MapChange::Offers)
                && let Some(game) = page.extensions.map_of.take()
                // Another game chosen meanwhile is the later wish.
                && page.owners.library.read(cx).opened().is_some_and(|opened| opened.id == game)
            {
                page.open_map(&game, window, cx);
            }
        })
        .detach();
        cx.subscribe(&self.home, |page, _, Left(id): &Left, cx| {
            if let Some((_, mount)) = page.extensions.mounts.iter().find(|(key, _)| key == id) {
                mount.update(cx, Mount::cancel);
            }
        })
        .detach();
        cx.subscribe(&self.owners.hotkeys, |page, _, key: &ExtraPressed, cx| {
            if let Some((_, mount)) =
                page.extensions.mounts.iter().find(|(id, m)| id == &key.id && m.read(cx).active.life.generation == key.generation)
            {
                mount.update(cx, Mount::press);
            }
        })
        .detach();
        // What the page on the screen is about, for what a plugin's failure is told with.
        cx.subscribe(&self.owners.library, |page, _, _: &GameChosen, cx| page.note_playing(cx)).detach();
        cx.subscribe(&self.owners.runs, |page, _, event: &RunEvent, cx| {
            if event.changes_state() {
                page.note_playing(cx);
            }
        })
        .detach();
        self.note_playing(cx);
        self.refresh_extensions(window, cx);
    }

    fn note_playing(&self, cx: &App) {
        let library = self.owners.library.read(cx);
        let game = self.owners.runs.read(cx).live_game().and_then(|id| library.game(id)).or(library.opened());
        self.owners.plugins.read(cx).client().playing(game.map(|game| game.name.as_ref()));
    }

    fn refresh_extensions(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let owners = &self.owners;
        let client = owners.plugins.read(cx).client().clone();
        let active = if owners.agreements.read(cx).ahead(cx) { Vec::new() } else { client.active() };
        if active.is_empty() && self.extensions.mounts.is_empty() && self.extensions.finders.is_empty() && !self.extensions.bound {
            return;
        }
        self.extensions.bound = !active.is_empty();
        owners.settings.update(cx, |settings, cx| {
            settings.plugin_texts(&active, cx);
            settings.set_plugin_looks(active.iter().flat_map(|a| a.looks.iter().cloned()).collect(), cx);
            settings.set_pin_styles(&active, cx);
        });
        let mut previous: HashMap<_, _> = std::mem::take(&mut self.extensions.mounts).into_iter().collect();
        let mut old_finders = std::mem::take(&mut self.extensions.finders);
        let mut keys = vec![];
        let mut rule = None;
        for plugin in active {
            let generation = plugin.life.generation;
            let mut topics = previous
                .values()
                .find(|mount| mount.read(cx).active.life.generation == generation)
                .map(|mount| mount.read(cx).topics.clone());
            for item in plugin.items.iter().filter(|item| client.chosen(&plugin.id, item.slot, &item.id)) {
                let id = item.key(&plugin.id);
                match item.slot {
                    Slot::Autofind => {
                        rule = plugin.rule.clone();
                        continue;
                    }
                    Slot::Tables => {
                        if let Some(finder) = &plugin.finder {
                            let view =
                                if let Some(at) = old_finders.iter().position(|(key, gen_id, _, _)| *key == id && *gen_id == generation) {
                                    old_finders.swap_remove(at).3
                                } else {
                                    let credit = Credit::new(&plugin.name, client.icon(&plugin));
                                    cx.new(|cx| discovery::Search::new(finder.clone(), credit, owners.library.clone(), cx))
                                };
                            let tab = finder.sites().iter().any(|site| site.host.is_some()).then(|| item.title.clone());
                            self.extensions.finders.push((id, generation, tab, view));
                        }
                        continue;
                    }
                    Slot::Command | Slot::Menu => keys.push(ExtraKey { id: id.clone(), label: item.title.clone().into(), generation }),
                    _ => {}
                }
                let mount = previous.remove(&id).filter(|m| m.read(cx).active.life.generation == generation).unwrap_or_else(|| {
                    let topics = topics.get_or_insert_with(|| {
                        let topics = cx.new(|cx| {
                            Topics::new(
                                owners.library.clone(),
                                owners.trainers.clone(),
                                owners.runs.clone(),
                                owners.maps.clone(),
                                owners.settings.clone(),
                                &plugin.permissions,
                                cx,
                            )
                        });
                        cx.subscribe_in(&topics, window, |page, _, asked: &Asked, window, cx| page.asked(asked, window, cx)).detach();
                        topics
                    });
                    let credit = Credit::new(&plugin.name, client.icon(&plugin));
                    let mount = cx.new(|cx| Mount::new(plugin.clone(), item.clone(), topics.clone(), credit, cx));
                    cx.subscribe_in(&mount, window, Self::on_ready).detach();
                    cx.subscribe_in(&mount, window, Self::on_refused).detach();
                    cx.subscribe(&mount, Self::on_ask).detach();
                    cx.subscribe(&mount, Self::on_seen).detach();
                    mount
                });
                self.extensions.mounts.push((id, mount));
            }
        }
        owners.hotkeys.update(cx, |hotkeys, cx| hotkeys.set_extras(keys, cx));
        owners.maps.update(cx, |maps, cx| maps.set_autofind_rule(rule, cx));
        self.dress(window, cx);
        self.place_views(window, cx);
    }

    pub(super) fn leave_finders(&self, cx: &mut Context<Self>) {
        for (id, _, _, view) in &self.extensions.finders {
            if self.settings_view.read(cx).active_extra(cx) != Some(id.as_str()) {
                view.update(cx, discovery::Search::leave);
            }
        }
    }

    fn place_views(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let mut tabs: Vec<_> = self
            .extensions
            .finders
            .iter()
            .filter_map(|(id, _, title, view)| Some(ExtraTab { id: id.clone(), title: title.clone()?.into(), view: view.clone().into() }))
            .collect();
        let (mut settings, mut panels, mut docks, mut status) = (vec![], vec![], vec![], vec![]);
        let (mut session, mut home) = (None, None);
        for (id, mount) in &self.extensions.mounts {
            let Some(part) = Part::of(id, mount, cx) else { continue };
            let mount = mount.read(cx);
            match (mount.item.slot, mount.panel()) {
                (Slot::Settings, _) => settings.push(ExtraTab { id: id.clone(), title: part.title, view: part.mount.into() }),
                // Without a view the desktop stays, and nothing of the plugin is in the way.
                (Slot::Home, Some(panel)) => {
                    let title = tf(cx, key::HOME_OPEN, &[("name", i18n::Arg::Str(&part.title))]);
                    home = Some(Shown { id: id.clone(), title, credit: part.credit, panel });
                }
                (Slot::Session, _) => session = Some(part),
                (Slot::Panel | Slot::Info, _) => panels.push(part),
                (Slot::Dock, _) => docks.push(part),
                (Slot::Status, Some(_)) => status.push(part),
                _ => {}
            }
        }
        let client = self.owners.plugins.read(cx).client().clone();
        client.arrange(Slot::Tables, &mut tabs, |tab| &tab.id);
        client.arrange(Slot::Settings, &mut settings, |tab| &tab.id);
        tabs.extend(settings);
        for (slot, parts) in [(Slot::Panel, &mut panels), (Slot::Dock, &mut docks), (Slot::Status, &mut status)] {
            client.arrange(slot, parts, |part| &part.id);
            Part::line_up(parts);
        }
        self.settings_view.update(cx, |settings, cx| settings.set_extra_tabs(tabs, cx));
        self.pane.update(cx, |pane, cx| pane.set_contributions(session, panels, cx));
        self.hud.update(cx, |hud, cx| hud.set_contributions(docks, cx));
        self.home.update(cx, |view, cx| view.set(home, window, cx));
        self.extensions.status = status;
        cx.notify();
    }

    fn on_ready(&mut self, mount: &Entity<Mount>, _: &Ready, window: &mut Window, cx: &mut Context<Self>) {
        let here = mount.read(cx);
        // A home has no card on the desktop to say why it is not there.
        if here.item.slot == Slot::Home
            && here.panel().is_none()
            && let Some(trouble) = here.trouble()
        {
            let (title, weak) = (here.credit.of(&here.item.title, cx), mount.downgrade());
            let why = if trouble.late { key::PLUGINS_PART_LATE } else { key::PLUGINS_PART_FAILED };
            let again = move |_: &mut Window, cx: &mut App| _ = weak.update(cx, Mount::retry);
            say(toast(title).description(t(cx, why)).role(Role::Danger).action(t(cx, key::PLUGINS_TRY_AGAIN), again), window, cx);
        }
        self.place_views(window, cx);
    }

    fn on_refused(&mut self, mount: &Entity<Mount>, _: &Refused, window: &mut Window, cx: &mut Context<Self>) {
        let args = [("plugin", i18n::Arg::Str(&mount.read(cx).credit.name))];
        say(toast(tf(cx, key::PLUGINS_PART_REFUSED, &args)).role(Role::Warning), window, cx);
    }

    fn on_ask(&mut self, mount: Entity<Mount>, ask: &Ask, cx: &mut Context<Self>) {
        let (source, slot, part) = {
            let here = mount.read(cx);
            (here.active.id.clone(), here.item.slot, here.item.id.clone())
        };
        if slot == Slot::Dock && matches!(ask, Ask::Why) && self.owners.layer.read(cx).is_over() {
            self.extensions.after_overlay = Some(mount.downgrade());
            self.owners.layer.read(cx).leave();
            return;
        }
        self.owners.plugins.update(cx, |plugins, cx| match ask {
            Ask::Why => plugins.present(&source, Some(&part), cx),
            Ask::Own => plugins.use_own(slot, cx),
            Ask::Off => plugins.choose(source, slot, part, false, cx),
            Ask::Past(other, side) => {
                let id = mount.read(cx).item.key(&source).into();
                plugins.pass(slot, id, other.clone(), *side, cx);
            }
        });
    }

    /// Points a part out where it shows, or says when it would: a dock without a game is pointed out in Places.
    fn show_where(&mut self, id: &str, window: &mut Window, cx: &mut Context<Self>) {
        let Some((_, mount)) = self.extensions.mounts.iter().find(|(key, _)| key == id) else { return };
        let slot = mount.read(cx).item.slot;
        let at = |parts: &[Part]| parts.iter().position(|part| part.id == id);
        let shown = match slot {
            Slot::Status => at(&self.extensions.status).map(|at| anchor::PLUGIN_LINE.item(at)),
            Slot::Panel | Slot::Info => self.pane.read(cx).panel_at(id, cx).map(|at| anchor::PLUGIN_PANEL.item(at)),
            _ => None,
        };
        if let Some(anchor) = shown {
            self.clear(window, cx);
            self.home.update(cx, |home, cx| home.leave(cx));
            self.extensions.spotted = Some(spot(anchor, window, cx));
        } else if slot == Slot::Dock && self.owners.runs.read(cx).live_game().is_some() {
            self.clear(window, cx);
            self.hud.update(cx, |hud, cx| hud.show_dock(id, cx));
            self.owners.layer.read(cx).enter();
        } else {
            let (title, hint) = crate::plugins::shows(slot);
            let hint = if slot == Slot::Dock {
                self.owners.plugins.update(cx, |_, cx| cx.emit(Request::Places));
                hint
            } else {
                key::PLUGINS_WHERE_EMPTY
            };
            say(toast(t(cx, title)).description(t(cx, hint)), window, cx);
        }
    }

    /// The game's page, then its map: at once, or when the source has listed it.
    fn open_map(&mut self, game: &GameId, window: &mut Window, cx: &mut Context<Self>) {
        let Owners { library, maps, .. } = &self.owners;
        let (library, maps) = (library.clone(), maps.clone());
        self.home.update(cx, |home, cx| home.leave(cx));
        if library.read(cx).opened().is_none_or(|opened| opened.id != *game) {
            self.clear(window, cx);
            self.extensions.map_of = Some(game.clone());
            library.update(cx, |library, cx| library.open(game.clone(), cx));
        } else if maps.read(cx).offers_map(game) {
            self.extensions.map_of = None;
            self.clear(window, cx);
            self.map.update(cx, |map, cx| map.show(window, cx));
        } else {
            self.extensions.map_of = Some(game.clone());
        }
    }

    fn on_seen(&mut self, mount: Entity<Mount>, _: &Seen, cx: &mut Context<Self>) {
        let client = self.owners.plugins.read(cx).client().clone();
        let (source, part) = (mount.read(cx).active.id.clone(), mount.read(cx).item.id.clone());
        cx.background_spawn(blocking::unblock(move || client.note_shown(&source, &part))).detach();
    }

    /// A plugin's press names the game, the page has the questions it may need.
    fn asked(&mut self, asked: &Asked, window: &mut Window, cx: &mut Context<Self>) {
        let Owners { library, runs, ask, .. } = &self.owners;
        let (Asked::Open(id) | Asked::Play(id)) = asked else {
            return self.home.update(cx, |home, cx| home.leave(cx));
        };
        self.home.update(cx, |home, _| home.asks(id.clone()));
        let (run, Some(game)) = (runs.read(cx), library.read(cx).game(id)) else { return };
        match asked {
            Asked::Open(_) => library.update(cx, |library, cx| library.open(id.clone(), cx)),
            Asked::Play(_) if run.live_game() == Some(id) => bring_to_front(run.pid(), cx),
            Asked::Play(_) if !game.trained() && run.plays_alone(game) => ask.update(cx, |ask, cx| ask.play_alone(id, window, cx)),
            Asked::Play(_) if game.trained() && run.launchable(game) => {
                let support = game.support;
                ask.update(cx, |ask, cx| ask.launch(id.clone(), support, window, cx));
            }
            _ => {}
        }
    }
}

/// Outside this update: Windows calls our window's procedure from in there.
fn bring_to_front(pid: Option<u32>, cx: &mut App) {
    cx.spawn(async move |_| {
        if let Some(window) = pid.and_then(foreground::first_window_of) {
            foreground::open(window);
        }
    })
    .detach();
}

pub(super) struct Commands(pub WeakEntity<Page>);

impl search::Provider for Commands {
    fn find(&self, cx: &App) -> search::Found {
        let Some(page) = self.0.upgrade() else { return search::Found::default() };
        let page = page.read(cx);
        let library = &page.owners.library;
        let mut result = search::Found::default();
        for (_, mount) in &page.extensions.mounts {
            let row = mount.read(cx);
            if !row.active.life.live() {
                continue;
            }
            if row.item.slot == Slot::Search {
                for entry in &row.results {
                    let weak = mount.downgrade();
                    let selected = entry.clone();
                    let run = Rc::new(move |_: &mut Window, cx: &mut App| {
                        let _ = weak.update(cx, |mount, cx| mount.pick(&selected, cx));
                    });
                    result.items.push(search::Item::credited(entry.title.clone().into(), &row.item.title, &row.credit, run));
                }
            }
            let (about, run): (&str, crate::ui::Run) = match row.item.slot {
                Slot::Menu => {
                    let Some(game) = library.read(cx).opened() else { continue };
                    (&game.name, Rc::new(game_action(mount, library, &game.id)))
                }
                Slot::Command => {
                    let weak = mount.downgrade();
                    let press = move |_: &mut Window, cx: &mut App| _ = weak.update(cx, Mount::press);
                    ("", Rc::new(press))
                }
                _ => continue,
            };
            result.items.push(search::Item::credited(row.item.title.clone().into(), about, &row.credit, run));
        }
        let home = page.home.read(cx);
        if home.up(cx).is_none()
            && let Some((title, credit)) = home.entry()
        {
            let home = page.home.clone();
            let run: crate::ui::Run = Rc::new(move |window, cx| {
                home.update(cx, |home, cx| {
                    if home.up(cx).is_none() {
                        home.toggle(window, cx);
                    }
                })
            });
            result.items.push(search::Item::credited(title, "", credit, run));
        }
        if !result.items.is_empty() {
            result.groups.push((t(cx, key::PLUGINS_GROUP), (0..result.items.len()).collect()));
        }
        result
    }
}

fn game_action(mount: &Entity<Mount>, library: &Entity<Library>, game: &GameId) -> impl Fn(&mut Window, &mut App) + use<> {
    let (mount, library, id) = (mount.downgrade(), library.clone(), game.clone());
    move |_, cx| {
        if library.read(cx).opened().is_some_and(|game| game.id == id) {
            let _ = mount.update(cx, Mount::press);
        }
    }
}

pub(super) type GameMenu = Rc<dyn Fn(&GameId, &App) -> Vec<tweak_ui::widgets::Item>>;

/// Both game menus end with the same plugin actions, for the open game only.
pub(super) fn menu(actions: &mut Actions, page: WeakEntity<Page>) -> GameMenu {
    let extra: GameMenu = Rc::new(move |id, cx| {
        let Some(page) = page.upgrade() else { return vec![] };
        let page = page.read(cx);
        let library = &page.owners.library;
        if library.read(cx).open_id() != Some(id) {
            return vec![];
        }
        let rows = page.extensions.mounts.iter().map(|(_, mount)| (mount, mount.read(cx)));
        let offered = rows.filter(|(_, row)| row.item.slot == Slot::Menu && row.active.life.live());
        offered
            .enumerate()
            .map(|(at, (mount, row))| {
                let item = row.credit.item(row.item.title.clone()).meta(row.credit.name.clone()).on_pick(game_action(mount, library, id));
                if at == 0 { item.group(t(cx, key::PLUGINS_GROUP)) } else { item }
            })
            .collect()
    });
    let native = std::mem::replace(&mut actions.menu, Box::new(|_, _| vec![]));
    let more = extra.clone();
    actions.menu = Box::new(move |id, cx| {
        let mut items = native(id, cx);
        items.extend(more(id, cx));
        items
    });
    extra
}
