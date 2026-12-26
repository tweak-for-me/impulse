//! The first start's own view, over the whole window until Finish: the engines to run, the agreements, each engine's
//! setup. Its steps and the engines picked; the agreements are `Settings`', the engines' switch `Engines`'.

mod agree;
mod set_up;
mod view;

use std::collections::BTreeSet;

use gpui_kit::{App, Context, Entity};
use model::EngineId;

use crate::engines::Engines;
pub use agree::account_line;
pub use view::{FirstRunView, Parts};

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Step {
    Engines,
    Agree,
    SetUp,
}

/// Every step in order; Engines shows only with more than one engine here.
const STEPS: [Step; 3] = [Step::Engines, Step::Agree, Step::SetUp];

pub struct FirstRun {
    engines: Entity<Engines>,
    up: bool,
    step: Step,
    /// Every engine here at first; kept through Back.
    picked: BTreeSet<EngineId>,
    /// The choice went to the engines: Agree follows its switch.
    choosing: bool,
}

impl FirstRun {
    /// `up`: this is a first start.
    pub fn new(up: bool, engines: Entity<Engines>, cx: &mut Context<Self>) -> Self {
        cx.observe(&engines, |first_run, _, cx| first_run.chosen(cx)).detach();
        let picked = engines.read(cx).list().iter().map(|(engine, _)| engine.id.clone()).collect();
        let mut first_run = Self { engines, up, step: Step::Engines, picked, choosing: false };
        // One engine here: nothing to pick, it is chosen.
        if up && !first_run.picks(cx) {
            first_run.next(cx);
        }
        first_run
    }

    pub fn is_up(&self) -> bool {
        self.up
    }

    pub fn step(&self) -> Step {
        self.step
    }

    /// More than one engine here: the Engines step shows.
    fn picks(&self, cx: &App) -> bool {
        self.engines.read(cx).list().len() > 1
    }

    /// The steps shown, in order.
    pub fn steps(&self, cx: &App) -> &'static [Step] {
        &STEPS[usize::from(!self.picks(cx))..]
    }

    /// The step's place among those shown; the first while one engine here is chosen.
    pub fn at(&self, cx: &App) -> usize {
        self.steps(cx).iter().position(|&step| step == self.step).unwrap_or_default()
    }

    pub fn picked(&self) -> &BTreeSet<EngineId> {
        &self.picked
    }

    /// Continue on Engines: something is picked, and no choice is switching.
    pub fn can_choose(&self) -> bool {
        !self.choosing && !self.picked.is_empty()
    }

    /// Not while the choice switches: Agree would follow engines other than those shown.
    pub fn toggle(&mut self, id: &EngineId, cx: &mut Context<Self>) {
        if self.choosing {
            return;
        }
        if !self.picked.remove(id) {
            self.picked.insert(id.clone());
        }
        cx.notify();
    }

    /// Engines: the choice is made, Agree follows its switch. Then the next step shown; after the last, the window is
    /// the app's.
    pub fn next(&mut self, cx: &mut Context<Self>) {
        match self.step {
            Step::Engines if !self.can_choose() => return,
            Step::Engines => {
                self.choosing = true;
                let picked = self.picked.clone();
                self.engines.update(cx, |engines, cx| engines.choose(picked, cx));
            }
            _ => match self.steps(cx).get(self.at(cx) + 1) {
                Some(&step) => self.step = step,
                None => self.up = false,
            },
        }
        cx.notify();
    }

    pub fn back(&mut self, cx: &mut Context<Self>) {
        if let Some(at) = self.at(cx).checked_sub(1) {
            self.step = self.steps(cx)[at];
            cx.notify();
        }
    }

    /// The engines' switch ended: on to Agree, unless the choice was refused (said on the Engines step).
    fn chosen(&mut self, cx: &mut Context<Self>) {
        let engines = self.engines.read(cx);
        if !self.choosing || engines.switching() {
            return;
        }
        self.choosing = false;
        if engines.choice_refused().is_none() {
            self.step = Step::Agree;
        }
        cx.notify();
    }
}
