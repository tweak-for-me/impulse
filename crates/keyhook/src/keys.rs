//! What each key does as the hook reports it: what its handler sees, and whether the other apps do.

use windows_sys::Win32::UI::Input::KeyboardAndMouse::GetAsyncKeyState;

type Handler = Box<dyn FnMut(Stroke) -> bool>;

/// One key or button change, as the hook saw it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Stroke {
    /// A virtual key, or `model::mouse`'s code for a button or a wheel notch.
    pub vk: u8,
    pub down: bool,
    /// Autorepeat of a key whose first down was shown to the handler.
    pub repeat: bool,
    /// A key already down as the hook started (`down` too): held from now on, nothing fires on it.
    pub held: bool,
    /// The keyboard's scan code; 0 for a mouse code.
    pub scan: u16,
}

#[derive(Clone, Copy, PartialEq)]
enum State {
    Up,
    Shown,
    Hidden,
    /// Down before the hook: its repeats go nowhere, its release comes.
    Held,
}

/// The hook reports autorepeat as more downs: a repeat and the release keep the first down's verdict.
pub(crate) struct Keys {
    handler: Handler,
    state: [State; 256],
    /// Whether the system has a key up.
    up: fn(u8) -> bool,
}

impl Keys {
    pub fn new(handler: impl FnMut(Stroke) -> bool + 'static) -> Self {
        Self { handler: Box::new(handler), state: [State::Up; 256], up: is_up }
    }

    /// Whether the key is hidden from the other apps.
    pub fn key(&mut self, vk: u8, down: bool, scan: u16) -> bool {
        let current = self.state[usize::from(vk)];
        if down && (current == State::Up || stale(self.up, vk, current)) {
            self.release_stale();
        }
        let state = &mut self.state[usize::from(vk)];
        let stroke = |repeat| Stroke { vk, down, repeat, held: false, scan };
        match (down, *state) {
            (true, State::Up) => {
                let hide = (self.handler)(stroke(false));
                *state = if hide { State::Hidden } else { State::Shown };
                hide
            }
            (true, shown @ (State::Shown | State::Hidden)) => {
                (self.handler)(stroke(true));
                shown == State::Hidden
            }
            (true, State::Held) | (false, State::Up) => false,
            (false, was) => {
                *state = State::Up;
                (self.handler)(stroke(false));
                // The system never saw its down.
                was == State::Hidden
            }
        }
    }

    /// A key down before the hook.
    pub fn seed(&mut self, vk: u8) {
        self.state[usize::from(vk)] = State::Held;
        (self.handler)(Stroke { vk, down: true, repeat: false, held: true, scan: 0 });
    }

    /// A key let go where the hook does not see (the lock screen, a UAC prompt) would stay held. Only the
    /// shown ones: a hidden down never reached the system's state.
    fn release_stale(&mut self) {
        for vk in 1..=u8::MAX {
            let state = &mut self.state[usize::from(vk)];
            if stale(self.up, vk, *state) {
                *state = State::Up;
                (self.handler)(Stroke { vk, down: false, repeat: false, held: false, scan: 0 });
            }
        }
    }
}

/// Down as far as the hook knows, yet up for the system.
fn stale(up: fn(u8) -> bool, vk: u8, state: State) -> bool {
    matches!(state, State::Shown | State::Held) && !model::mouse::is_mouse(vk) && up(vk)
}

fn is_up(vk: u8) -> bool {
    // SAFETY: a plain query of the system's key state.
    (unsafe { GetAsyncKeyState(i32::from(vk)) }) >= 0
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use parking_lot::Mutex;

    use super::*;

    #[test]
    fn a_hidden_key_hides_its_repeats_and_release_and_stray_releases_are_dropped() {
        let seen = Arc::new(Mutex::new(Vec::new()));
        let log = seen.clone();
        let handler = move |stroke: Stroke| {
            log.lock().push((stroke.vk, stroke.down, stroke.repeat));
            stroke.vk == 0x70
        };
        let mut keys = Keys { up: |_| false, ..Keys::new(handler) };
        let verdicts: Vec<bool> = [(0x41, false), (0x70, true), (0x70, true), (0x70, false), (0x41, true), (0x41, true)]
            .into_iter()
            .map(|(vk, down)| keys.key(vk, down, 0))
            .collect();
        assert_eq!(verdicts, [false, true, true, true, false, false]);
        let strokes = [(0x70, true, false), (0x70, true, true), (0x70, false, false), (0x41, true, false), (0x41, true, true)];
        assert_eq!(*seen.lock(), strokes);
    }

    // Each stroke's key, down and held.
    type Log = Arc<Mutex<Vec<(u8, bool, bool)>>>;

    fn logged(up: fn(u8) -> bool) -> (Keys, Log) {
        let seen = Arc::new(Mutex::new(Vec::new()));
        let log = seen.clone();
        let handler = move |stroke: Stroke| {
            log.lock().push((stroke.vk, stroke.down, stroke.held));
            false
        };
        (Keys { up, ..Keys::new(handler) }, seen)
    }

    #[test]
    fn a_key_held_before_the_hook_comes_as_held_then_only_at_its_release() {
        let (mut keys, seen) = logged(|_| false);
        keys.seed(0x41);
        assert_eq!([keys.key(0x41, true, 0), keys.key(0x41, false, 0)], [false, false]);
        assert_eq!(*seen.lock(), [(0x41, true, true), (0x41, false, false)]);
    }

    #[test]
    fn a_shown_key_the_system_has_up_is_released_at_the_next_press() {
        // Nobody holds F23 or F24 while the tests run.
        let (mut keys, seen) = logged(is_up);
        keys.key(0x86, true, 0);
        keys.key(0x87, true, 0);
        assert_eq!(*seen.lock(), [(0x86, true, false), (0x86, false, false), (0x87, true, false)]);
    }

    #[test]
    fn a_stale_shown_key_pressed_first_reconciles_instead_of_repeating() {
        let seen = Arc::new(Mutex::new(Vec::new()));
        let log = seen.clone();
        let handler = move |s: Stroke| {
            log.lock().push((s.vk, s.down, s.repeat));
            false
        };
        let mut keys = Keys { up: |vk| vk == 0x86, ..Keys::new(handler) };
        keys.key(0x86, true, 0);
        // Same key pressed again while system sees it up (release happened on lock screen).
        keys.key(0x86, true, 0);
        assert_eq!(*seen.lock(), [(0x86, true, false), (0x86, false, false), (0x86, true, false)]);
    }
}
