//! A controller in the hands of someone at Impulse's own window: what was pressed, held and let go, the stick as a pad.
//! XInput tells nothing by itself, so it is asked, and only while a `Watch` lives.

mod reader;

use std::{
    io,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    thread,
    time::{Duration, Instant},
};

use windows::Win32::UI::Input::XboxController::{XINPUT_STATE, XInputGetState, XUSER_MAX_COUNT};

use reader::{Raw, Reader};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Button {
    Up,
    Down,
    Left,
    Right,
    A,
    B,
    X,
    Y,
    Lb,
    Rb,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Event {
    Pressed(Button),
    /// A direction still held.
    Repeated(Button),
    Released(Button),
}

const ASK: Duration = Duration::from_millis(8);
/// An empty slot is slow to ask, so a missing controller is looked for seldom.
const LOOK: Duration = Duration::from_secs(2);

/// Dropping it ends the watch, without waiting for its thread.
pub struct Watch(Arc<AtomicBool>);

impl Watch {
    /// `on_event` runs on the watch's thread: forward it to a channel. What is already down when it starts is no press.
    pub fn start(mut on_event: impl FnMut(Event) + Send + 'static) -> io::Result<Self> {
        let ended = Arc::new(AtomicBool::new(false));
        let end = ended.clone();
        thread::Builder::new().name("gamepad".into()).spawn(move || {
            let mut pads: [Option<Reader>; XUSER_MAX_COUNT as usize] = Default::default();
            let mut looked: Option<Instant> = None;
            while !end.load(Ordering::Relaxed) {
                let now = Instant::now();
                let look = looked.is_none_or(|at| now - at >= LOOK);
                if look {
                    looked = Some(now);
                }
                for (slot, pad) in pads.iter_mut().enumerate() {
                    if pad.is_none() && !look {
                        continue;
                    }
                    match (ask(slot as u32), &mut *pad) {
                        (Some(raw), Some(reader)) => reader.read(raw, now, &mut on_event),
                        (Some(raw), None) => *pad = Some(Reader::new(raw)),
                        (None, Some(reader)) => {
                            reader.read(Raw::default(), now, &mut on_event);
                            *pad = None;
                        }
                        (None, None) => {}
                    }
                }
                thread::sleep(if pads.iter().any(Option::is_some) { ASK } else { Duration::from_millis(200) });
            }
        })?;
        Ok(Self(ended))
    }
}

impl Drop for Watch {
    fn drop(&mut self) {
        self.0.store(true, Ordering::Relaxed);
    }
}

fn ask(slot: u32) -> Option<Raw> {
    let mut state = XINPUT_STATE::default();
    // SAFETY: `state` outlives the call, and a slot past the last is an error, not undefined.
    let code = unsafe { XInputGetState(slot, &mut state) };
    let pad = state.Gamepad;
    (code == 0).then_some(Raw { buttons: pad.wButtons.0, x: pad.sThumbLX, y: pad.sThumbLY })
}
