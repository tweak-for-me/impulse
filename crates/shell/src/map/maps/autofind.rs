//! The live board supplies visits. Only the big board can mark them.

use std::{
    rc::{Rc, Weak},
    sync::Arc,
    time::{Duration, Instant},
};

use client::map::{
    Pinned,
    autofind::{Near, Settings, Visits, around},
};
use futures::future::{self, Either};
use gpui_kit::{App, Context, Task};
use model::{
    Map, Ref,
    visits::{Observation, Rule, Verdict},
};

use super::{
    super::{
        board::{Board, Then},
        screen::MapScreen,
    },
    Maps,
};

// Less than the interval between live fixes. A late worker never stalls the next batch.
const BUDGET: Duration = Duration::from_millis(100);

#[derive(Default)]
pub(super) struct Autofind {
    rule: Option<Arc<dyn Rule>>,
    map: Weak<Map>,
    run: Option<u32>,
    settings: Settings,
    visits: Visits,
    question: Option<Question>,
    stay: Option<(Instant, Task<()>)>,
}

struct Question {
    token: Rc<()>,
    until: Instant,
    count: usize,
    _task: Task<()>,
}

impl Autofind {
    pub(super) fn reset(&mut self) {
        *self = Self { rule: self.rule.take(), ..Self::default() };
    }

    fn reconsider(&mut self) {
        self.question = None;
        self.stay = None;
        self.visits.reconsider();
    }

    fn select(&mut self, rule: Option<Arc<dyn Rule>>) -> bool {
        match (&self.rule, &rule) {
            (None, None) => return false,
            (Some(old), Some(new)) if Arc::ptr_eq(old, new) => return false,
            _ => {}
        }
        self.reconsider();
        self.rule = rule;
        true
    }

    fn same(&self, map: &Rc<Map>, run: Option<u32>) -> bool {
        self.run == run && self.map.as_ptr() == Rc::as_ptr(map)
    }

    fn follow(&mut self, map: &Rc<Map>, run: Option<u32>, settings: Settings) {
        if !self.same(map, run) {
            self.reset();
            self.map = Rc::downgrade(map);
            self.run = run;
        } else if self.settings != settings {
            self.reconsider();
        }
        self.settings = settings;
    }

    fn advance(&mut self, map: &Map, live: &Board, near: &[Near], now: Instant) -> (Vec<Pinned>, Vec<Observation>) {
        if self.rule.as_ref().is_some_and(|rule| !rule.current()) {
            self.select(None);
        }
        if self.rule.is_some() {
            self.visits.observe(map, &live.saved, &live.layers, near, self.settings.within, now)
        } else {
            (self.visits.come(map, near, self.settings.within, now), Vec::new())
        }
    }

    fn ready(&self, board: &Board, id: &Ref) -> bool {
        board.ready_for(id) && (self.rule.is_none() || board.map.ready().is_some_and(|copy| self.map.as_ptr() == Rc::as_ptr(copy)))
    }

    fn may_hold(&self, watched: bool, board: &Board, id: &Ref) -> bool {
        !watched || self.ready(board, id)
    }

    fn answer(&mut self, token: &Rc<()>, reply: Option<Vec<Verdict>>, now: Instant) -> bool {
        let Some(question) = self.question.take_if(|q| Rc::ptr_eq(&q.token, token)) else { return false };
        let valid = reply
            .filter(|rows| rows.len() == question.count && now < question.until && self.rule.as_ref().is_some_and(|rule| rule.current()));
        self.visits.answer(valid.as_deref().unwrap_or_default(), self.settings.within);
        true
    }
}

impl Maps {
    pub(super) fn autofinds(cx: &App) -> bool {
        MapScreen::get(cx).autofind.on
    }

    /// One allocation per rule generation. Removing it resumes the native stay from arrival.
    pub fn set_autofind_rule(&mut self, rule: Option<Arc<dyn Rule>>, cx: &mut Context<Self>) {
        if self.autofind.select(rule) && self.current_visit(cx) {
            self.autofind(cx);
        }
    }

    pub(super) fn current_visit(&self, cx: &App) -> bool {
        let live = self.live_map.read(cx).board.read(cx);
        self.autofind.settings == MapScreen::get(cx).autofind && live.map.ready().is_some_and(|map| self.autofind.same(map, live.run_id()))
    }

    pub(super) fn autofind_changed(&mut self, cx: &mut Context<Self>) {
        self.follow_minimap(false, cx);
        self.autofind(cx);
    }

    pub(super) fn autofind(&mut self, cx: &mut Context<Self>) {
        let live = self.live_map.read(cx).board.read(cx);
        let settings = MapScreen::get(cx).autofind;
        let (Some(map), Some(id), true) = (live.map.ready(), live.id(), settings.on) else {
            return self.autofind.reset();
        };
        self.autofind.follow(map, live.run_id(), settings);
        let Some(near) = unfound_around(live, settings) else {
            // A missing fix is not evidence the player left a manually cleared pin.
            return self.autofind.reconsider();
        };
        let (found, batch) = self.autofind.advance(map, live, &near, Instant::now());
        if !found.is_empty() && !self.mark_visits(id.clone(), found, cx) {
            // Retry on a later move, not in a loop while the phone holds another map.
            return self.autofind.reset();
        }
        self.schedule(batch, cx);
    }

    fn mark_visits(&mut self, id: Ref, mut found: Vec<Pinned>, cx: &mut Context<Self>) -> bool {
        if !self.autofind.may_hold(self.watched, self.board.read(cx), &id)
            || !self.hold(&id, false, cx)
            || !self.autofind.ready(self.board.read(cx), &id)
        {
            return false;
        }
        self.board.update(cx, |board, cx| {
            if self.autofind.rule.is_some() {
                let live = &self.live_map.read(cx).board.read(cx).saved;
                if !Rc::ptr_eq(&board.saved, live) {
                    // The source copy is unchanged, but a saved pin may have moved since the fix.
                    let saved = board.saved.clone().effective();
                    found.retain(|pin| match pin {
                        Pinned::Map(id) => !saved.found(id),
                        Pinned::Mine(id) => {
                            live.pin(id).zip(saved.pin(id)).is_some_and(|(old, pin)| old.updated == pin.updated && !saved.found_mine(pin))
                        }
                    });
                }
            }
            if !found.is_empty() {
                board.then(&id, Then::Mark(found, true), cx);
            }
        });
        true
    }

    fn schedule(&mut self, batch: Vec<Observation>, cx: &mut Context<Self>) {
        if !batch.is_empty()
            && let Some(rule) = &self.autofind.rule
        {
            let token = Rc::new(());
            let (key, count, until) = (token.clone(), batch.len(), Instant::now() + BUDGET);
            let timeout = cx.background_executor().timer(BUDGET);
            let answer = rule.decide(crate::ui::text::content_locale(cx), batch);
            let task = cx.spawn(async move |maps, cx| {
                let reply = match future::select(answer, timeout).await {
                    Either::Left((reply, _)) => reply,
                    Either::Right(_) => None,
                };
                let _ = maps.update(cx, |maps, cx| {
                    if maps.current_visit(cx) && maps.autofind.answer(&key, reply, Instant::now()) {
                        maps.autofind(cx);
                    }
                });
            });
            self.autofind.question = Some(Question { token, until, count, _task: task });
        } else if self.autofind.question.is_some() && !self.autofind.visits.asking() {
            self.autofind.question = None;
        }
        let deadline = self.autofind.visits.deadline();
        if self.autofind.stay.as_ref().map(|(at, _)| *at) != deadline {
            self.autofind.stay = deadline.map(|at| {
                let timer = cx.background_executor().timer(at.saturating_duration_since(Instant::now()));
                let task = cx.spawn(async move |maps, cx| {
                    timer.await;
                    let _ = maps.update(cx, |maps, cx| {
                        if maps.current_visit(cx) && maps.autofind.stay.take_if(|(due, _)| *due == at).is_some() {
                            maps.autofind(cx);
                        }
                    });
                });
                (at, task)
            });
        }
    }

    pub(super) fn autofind_skips(&mut self, cx: &mut Context<Self>) {
        let live = self.live_map.read(cx).board.read(cx);
        let settings = MapScreen::get(cx).autofind;
        if let (Some(near), Some(map)) = (unfound_around(live, settings), live.map.ready()) {
            self.autofind.follow(map, live.run_id(), settings);
            self.autofind.visits.skip(map, &near, settings.within);
            self.schedule(Vec::new(), cx);
        }
    }
}

fn unfound_around(live: &Board, settings: Settings) -> Option<Vec<Near<'_>>> {
    if !settings.on {
        return None;
    }
    let (map, fix) = (live.map.ready()?, live.fix()?);
    let listing = live.listing(map);
    let unfound = listing.unfound();
    let mut near = around(map, &live.saved, fix.position, fix.height, settings.within);
    near.retain(|near| unfound(&near.place));
    Some(near)
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use client::{
        Load,
        map::{autofind::STAY, state::Layers},
        storage::Paths,
    };
    use futures::future::BoxFuture;
    use model::{Locale, Pin};

    use super::*;
    use crate::{
        map::fixture::{blank, pin},
        run::Fix,
    };

    struct Pending;

    impl Rule for Pending {
        fn current(&self) -> bool {
            true
        }

        fn decide(&self, _: Locale, _: Vec<Observation>) -> BoxFuture<'static, Option<Vec<Verdict>>> {
            Box::pin(future::pending())
        }
    }

    fn live(exact: bool) -> Board {
        let pin = Pin { id: "chest".into(), position: exact.then_some([0.; 3]), ..pin(0., 0.) };
        let map = Rc::new(Map { pins: vec![pin], ..blank() });
        let mut live = Board::live(Paths::new(""), PathBuf::new());
        live.layers = Rc::new(Layers::new(&map, &live.saved));
        live.map = Load::Ready(map);
        live.player = Some(Fix { position: [0.; 3], bearing: None, height: true });
        live.fixed = true;
        live
    }

    fn step(finder: &mut Autofind, live: &Board, now: Instant) -> (Vec<Pinned>, Vec<Observation>) {
        let near = unfound_around(live, finder.settings).unwrap();
        finder.advance(live.map.ready().unwrap(), live, &near, now)
    }

    fn asked(live: &Board, now: Instant) -> (Autofind, Rc<()>) {
        let mut finder = Autofind::default();
        finder.select(Some(Arc::new(Pending)));
        finder.follow(live.map.ready().unwrap(), Some(1), Settings { on: true, within: 5 });
        let (found, batch) = step(&mut finder, live, now);
        assert!(found.is_empty());
        assert_eq!(batch.len(), 1);
        let token = Rc::new(());
        finder.question = Some(Question { token: token.clone(), until: now + BUDGET, count: batch.len(), _task: Task::ready(()) });
        (finder, token)
    }

    #[test]
    fn disabling_a_pending_rule_resumes_the_original_stay_or_marks_once() {
        let now = Instant::now();
        for exact in [false, true] {
            let live = live(exact);
            let (mut finder, token) = asked(&live, now);
            assert!(finder.select(None));
            let disabled = now + BUDGET / 2;
            assert!(!finder.answer(&token, Some(vec![Verdict::Skip]), disabled));
            assert_eq!(step(&mut finder, &live, disabled).0.len(), usize::from(exact));
            assert_eq!(finder.visits.deadline(), (!exact).then_some(now + STAY));
            assert_eq!(step(&mut finder, &live, now + STAY).0.len(), usize::from(!exact));
            assert!(step(&mut finder, &live, now + STAY).0.is_empty());
        }
    }

    #[test]
    fn clearing_found_while_a_rule_is_pending_skips_the_whole_visit() {
        let mut live = live(true);
        let now = Instant::now();
        let (mut finder, token) = asked(&live, now);
        for on in [true, false] {
            Rc::make_mut(&mut live.saved).set_found("chest", on);
            let near = unfound_around(&live, finder.settings).unwrap();
            finder.visits.skip(live.map.ready().unwrap(), &near, finder.settings.within);
            assert!(!finder.visits.asking());
        }
        finder.select(None);
        assert!(!finder.answer(&token, Some(vec![Verdict::Find]), now));
        let fix = live.player.take();
        assert!(unfound_around(&live, finder.settings).is_none());
        finder.reconsider();
        live.player = fix;
        assert!(step(&mut finder, &live, now).0.is_empty());
        live.player.as_mut().unwrap().position[0] = 20.;
        assert!(step(&mut finder, &live, now).0.is_empty());
        live.player.as_mut().unwrap().position[0] = 0.;
        assert_eq!(step(&mut finder, &live, now).0.len(), 1);
    }

    #[test]
    fn a_replaced_map_copy_run_or_radius_rejects_the_pending_reply() {
        let live = live(true);
        let now = Instant::now();
        let map = live.map.ready().unwrap();
        let fresh = Rc::new(map.as_ref().clone());
        for (copy, run, within) in [(&fresh, 1, 5), (map, 2, 5), (map, 1, 10)] {
            let (mut finder, token) = asked(&live, now);
            finder.follow(copy, Some(run), Settings { on: true, within });
            assert!(!finder.visits.asking());
            assert!(!finder.answer(&token, Some(vec![Verdict::Find]), now));
        }
    }

    #[test]
    fn a_late_or_wrong_sized_reply_falls_back_once() {
        let live = live(true);
        let now = Instant::now();
        for (at, reply) in [(now + BUDGET, Some(vec![Verdict::Skip])), (now, Some(vec![])), (now, None)] {
            let (mut finder, token) = asked(&live, now);
            assert!(!finder.answer(&Rc::new(()), None, now));
            assert!(finder.answer(&token, reply, at));
            assert!(!finder.answer(&token, None, at));
            assert_eq!(step(&mut finder, &live, at).0, [Pinned::Map("chest".into())]);
            assert_eq!(step(&mut finder, &live, at), (vec![], vec![]));
        }
    }

    #[test]
    fn a_phone_watch_blocks_taking_a_board_not_ready_for_the_target() {
        let board = Board::new(Paths::new(""), PathBuf::new());
        let target = Ref::parse("test:bay").unwrap();
        let mut finder = Autofind::default();
        for rule in [None, Some(Arc::new(Pending) as Arc<dyn Rule>)] {
            finder.select(rule);
            assert!(!finder.may_hold(true, &board, &target));
            assert!(finder.may_hold(false, &board, &target));
            assert!(!finder.ready(&board, &target));
        }
    }
}
