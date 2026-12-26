//! Real notes in the four default dock sizes. No account, source or game.

use std::{
    cell::Cell,
    io::Write,
    rc::Rc,
    time::{Duration, Instant},
};

use anyhow::{Result, ensure};
use gpui_kit::{App, AppContext, AsyncApp, Entity, MirrorFrame};
use tweak_ui::widgets::{EdgeToasts, Side};

use super::{
    Area, KINDS, Kind,
    atlas::{Atlas, Layout, options},
    card::Card,
    docks, fill, place, px, size,
};
use crate::{
    Assets,
    overlay::{cards::notes, over::inside},
    ui::{fonts, text::Texts},
};

/// Run alone in release on an interactive Windows desktop. GLANCE_BENCH selects the producer.
#[test]
#[ignore]
fn glance_frames() {
    let result = Rc::new(Cell::new(None));
    let done = result.clone();
    gpui_kit::application().with_assets(Assets).run(move |cx| {
        gpui_kit::init(cx);
        fonts::init(Vec::new(), cx);
        cx.set_global(Texts::new(i18n::Language::english(), &[], &[]));
        tweak_ui::look::open(cx, None, None, |_, _| {});
        cx.spawn(async move |cx| {
            done.set(Some(measure(cx).await));
            cx.update(|cx| cx.quit());
        })
        .detach();
    });
    result.take().unwrap().unwrap();
}

fn note(cx: &mut App) -> Entity<EdgeToasts> {
    let rail = cx.new(|_| EdgeToasts::default());
    let ready = notes::ready("Shift+Tab".into(), cx);
    let pin = notes::pinned("Map".into(), None, cx);
    rail.update(cx, |rail, cx| {
        for (key, toast) in [("ready", ready), ("pin", pin)] {
            rail.push(key, toast.timeout(Duration::from_secs(120)), cx);
        }
    });
    rail
}

#[derive(Default)]
struct Frames {
    count: Cell<usize>,
    waiting: Cell<u8>,
    last: Cell<Option<Instant>>,
}

impl Frames {
    fn record(&self, at: usize, rect: Area, frame: MirrorFrame) {
        if (frame.width, frame.height) == (rect.width, rect.height) && frame.handle != 0 && frame.ready.is_some() {
            self.count.set(self.count.get() + 1);
            if self.waiting.get() & (1 << at) != 0 {
                self.waiting.set(self.waiting.get() & !(1 << at));
                self.last.set(Some(Instant::now()));
            }
        }
    }
}

fn rect(kind: Kind) -> Area {
    let bounds = docks::below_header((kind.dock().first)(size(px(1920.), px(1080.)))).to_device_pixels(1.);
    Area { left: 0, top: 0, width: bounds.size.width.0 as u32, height: bounds.size.height.0 as u32 }
}

async fn hud(rails: &[Entity<EdgeToasts>], frames: Rc<Frames>, cx: &mut AsyncApp) -> Result<()> {
    let rail = rails[0].clone();
    let window = cx.open_window(options(), move |_, cx| cx.new(|_| Card::Toasts(rail))).await?;
    let hwnd = window.update(cx, |_, window, _| crate::hwnd(window).unwrap())?;
    let rect = Area { left: 0, top: 0, width: 1920, height: 1080 };
    place::passive(hwnd, true);
    ensure!(place::cloak(hwnd, true), "no application cloak");
    foreground::restore(hwnd);
    ensure!(fill(hwnd, rect), "the window resized");
    window.update(cx, |_, window, cx| {
        window.hold_active(true, cx);
        inside::mirror(window, Box::new(move |frame| frames.record(0, rect, frame)));
        window.refresh();
    })
}

async fn packed(rails: &[Entity<EdgeToasts>], frames: Rc<Frames>, cx: &mut AsyncApp) -> Result<()> {
    let atlas = Atlas::open(cx).await?;
    let layout = Layout::pack(KINDS.map(|kind| Some(rect(kind))), (1920, 1080), (0, 0), 0).unwrap();
    foreground::restore(atlas.hwnd);
    ensure!(fill(atlas.hwnd, layout.host), "atlas resized");
    atlas.window.update(cx, |sheet, window, cx| {
        let mut rails = rails.iter();
        sheet.set(layout, window, cx, |_, _| Card::Toasts(rails.next().unwrap().clone()));
        window.mirror_regions(
            layout.slots().map(|(_, slot)| slot.crop).collect(),
            Box::new(move |batch| {
                for ((at, slot), frame) in layout.slots().zip(batch) {
                    frames.record(at, slot.place, *frame);
                }
            }),
        );
    })
}

async fn measure(cx: &mut AsyncApp) -> Result<()> {
    let mode = std::env::var("GLANCE_BENCH").unwrap_or_else(|_| "atlas".into());
    let motion = cx.update(|cx| {
        let motion = tweak_ui::tokens(cx).motion;
        tweak_ui::look::tweak(cx, |k| k.motion = tweak_theme::Motion::None);
        motion
    });
    let frames = Rc::new(Frames::default());
    let count = if mode == "hud" { 1 } else { 4 };
    let rails: Vec<_> = (0..count).map(|_| cx.update(note)).collect();
    match mode.as_str() {
        "atlas" => packed(&rails, frames.clone(), cx).await?,
        "hud" => hud(&rails, frames.clone(), cx).await?,
        _ => anyhow::bail!("unknown GLANCE_BENCH mode"),
    }
    let mut out = std::io::stdout();
    cx.background_executor().timer(Duration::from_secs(1)).await;
    writeln!(out, "MEM {} {mode}", std::process::id())?;
    frames.count.set(0);
    cx.background_executor().timer(Duration::from_secs(2)).await;
    writeln!(out, "idle (motion off) callbacks: {}", frames.count.get())?;
    ensure!(frames.count.get() == 0, "unexpected idle callbacks");
    for (name, mask) in [("all", (1 << count) - 1), ("one", 1)] {
        frames.count.set(0);
        let mut times = Vec::with_capacity(100);
        writeln!(out, "START {name}")?;
        let start = Instant::now();
        for i in 0..100 {
            let requested = Instant::now();
            frames.waiting.set(mask);
            let side = if i % 2 == 0 { Side::Left } else { Side::Right };
            for (at, rail) in rails.iter().enumerate() {
                if mask & (1 << at) != 0 {
                    rail.update(cx, |rail, cx| rail.set_side(side, cx));
                }
            }
            cx.background_executor().timer(Duration::from_millis(50)).await;
            if frames.waiting.get() == 0 {
                times.push((frames.last.get().unwrap() - requested).as_micros());
            }
        }
        let elapsed = start.elapsed();
        ensure!(times.len() == 100, "only {} complete changes in 100", times.len());
        times.sort_unstable();
        writeln!(
            out,
            "END {name} {elapsed:.2?} callbacks={} complete={}/100 p50={} p95={} p99={} max={} us",
            frames.count.get(),
            times.len(),
            times[49],
            times[94],
            times[98],
            times[99]
        )?;
        if count == 1 {
            return Ok(());
        }
    }
    for (kind, rail) in KINDS.into_iter().zip(&rails) {
        rail.update(cx, |rail, cx| match kind {
            Kind::Toasts => rail.dismiss("pin", cx),
            _ => rail.clear(cx),
        });
    }
    cx.update(|cx| tweak_ui::look::tweak(cx, |k| k.motion = motion));
    cx.background_executor().timer(Duration::from_secs(1)).await;
    frames.count.set(0);
    writeln!(out, "START motion")?;
    cx.background_executor().timer(Duration::from_secs(3)).await;
    writeln!(out, "END one default-motion note, 3s callbacks={}", frames.count.get())?;
    Ok(())
}
