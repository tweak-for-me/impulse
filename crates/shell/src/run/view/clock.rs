//! The live run's time as its own view: its tick redraws it, not every view that reads `Runs`.

use std::time::{Duration, Instant};

use gpui_kit::{Context, IntoElement, Render, SharedString, Task, Window};

pub struct Clock {
    since: Instant,
    // To the next second. Armed by a draw: a clock nobody draws (another page, the tray, a minimized window) wakes no one.
    tick: Option<Task<()>>,
}

impl Clock {
    pub fn new(since: Instant) -> Self {
        Self { since, tick: None }
    }
}

impl Render for Clock {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let time = self.since.elapsed();
        self.tick.get_or_insert_with(|| {
            cx.spawn(async move |clock, cx| {
                cx.background_executor().timer(Duration::from_secs(1) - Duration::from_nanos(time.subsec_nanos().into())).await;
                _ = clock.update(cx, |clock, cx| {
                    clock.tick = None;
                    cx.notify();
                });
            })
        });
        print(time)
    }
}

/// `01:02:03`.
pub fn print(time: Duration) -> SharedString {
    let secs = time.as_secs();
    format!("{:02}:{:02}:{:02}", secs / 3600, secs / 60 % 60, secs % 60).into()
}
