//! Whether a menu lies over the game. No game says so: some show the system's cursor there, some draw one of their own, and in none
//! does the mouse turn the camera. Told only of a game where the camera goes with the cursor hidden: others are played with it.

use std::time::Duration;

use model::Camera;

/// Times in a row that the cursor shows, for one may blink.
const SHOWN: u32 = 2;
/// The mouse turns nothing: so many times and pixels, for a camera may lag.
const DEAD: (u32, f32) = (5, 60.);
/// Pixels of the mouse that are no jitter.
const MOVED: f32 = 2.;
/// Pixels the picture sways by itself, what it follows the mouse by at the least, for the slowest has three times as much, and the
/// pixels that are a turn after any way of the mouse.
const SWAY: (f32, f32, f32) = (2., 0.05, 10.);
/// Metres: farther the player walks.
const WALKED: f32 = 0.5;
/// Metres between two times that are a walk's.
const STEP: f32 = 0.025;
/// How much more often the camera went on with the cursor hidden than with it shown, that it tells of a game played so. Bounded: a
/// main menu may have its camera fly for an hour.
const PLAYED: i32 = 100;
const BOUNDS: (i32, i32) = (-200, 600);
/// Times after a pause: a cursor of ours goes a little later than what showed it.
const SETTLES: u32 = 6;

/// One sample per `Menu::INTERVAL`.
#[derive(Clone, Copy)]
pub struct Seen {
    pub camera: Camera,
    /// Focal length in pixels.
    pub focal: f32,
    /// Where the system's cursor is across the screen, hidden too. Only across: looking up and down has an end.
    pub cursor: i32,
    pub shown: bool,
}

#[derive(Default)]
pub struct Menu {
    last: Option<Seen>,
    settles: u32,
    /// Where the camera was as it last answered, and how often and how far the mouse went since.
    from: Option<Camera>,
    moves: u32,
    mouse: f32,
    shown: u32,
    played: i32,
}

fn apart(a: [f32; 3], b: [f32; 3]) -> f32 {
    (0..3).map(|i| (a[i] - b[i]).powi(2)).sum::<f32>().sqrt()
}

impl Menu {
    /// The thresholds count samples at 20 Hz.
    pub const INTERVAL: Duration = Duration::from_millis(50);

    /// Whether one is open. `None`: nobody plays.
    pub fn add(&mut self, seen: Option<Seen>) -> bool {
        let Some((now, last)) = seen.map(|now| (now, self.last.replace(now).unwrap_or(now))) else {
            *self = Self { played: self.played, settles: SETTLES, ..Self::default() };
            return false;
        };
        if self.settles > 0 {
            self.settles -= 1;
            return false;
        }
        // A menu's animation is not evidence that the player uses a visible cursor.
        if now.shown && self.shown == SHOWN {
            return true;
        }
        let turned = |from: Camera| apart(now.camera.forward, from.forward) * now.focal;
        let walked = |from: Camera| apart(now.camera.at, from.at) / now.camera.metre();
        if turned(last.camera) > SWAY.0 || walked(last.camera) > STEP {
            self.played = (self.played + if now.shown { -1 } else { 1 }).clamp(BOUNDS.0, BOUNDS.1);
        }
        self.shown = if now.shown && self.played >= PLAYED { self.shown + 1 } else { 0 };

        let moved = (now.cursor - last.cursor).abs() as f32;
        if moved >= MOVED {
            self.moves += 1;
            self.mouse += moved;
        }
        let from = *self.from.get_or_insert(now.camera);
        if now.shown || turned(from) > (SWAY.0 + SWAY.1 * self.mouse).min(SWAY.2) || walked(from) > WALKED {
            (self.from, self.moves, self.mouse) = (Some(now.camera), 0, 0.);
        }
        self.open()
    }

    pub fn open(&self) -> bool {
        let dead = self.moves >= DEAD.0 && self.mouse >= DEAD.1;
        self.shown == SHOWN || self.played >= PLAYED && dead
    }

    /// The mouse is ours for a while. The game gets nothing meanwhile, so a menu told by its cursor stays open.
    pub fn pause(&mut self) -> bool {
        self.shown == SHOWN || self.add(None)
    }

    /// Losing the camera says nothing about a cursor that is still visible.
    pub fn without_camera(&mut self, shown: bool) -> bool {
        if shown { self.pause() } else { self.add(None) }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Game {
        menu: Menu,
        yaw: f32,
        at: f32,
        seen: Seen,
    }

    impl Game {
        fn new() -> Self {
            let camera = Camera { at: [0.; 3], forward: [1., 0., 0.], right: [0., 1., 0.], up: 2, near: 0.1 };
            Self { menu: Menu::default(), yaw: 0., at: 0., seen: Seen { camera, focal: 1000., cursor: 500, shown: false } }
        }

        /// So many times: what the mouse goes, what the picture does, both in pixels, and how far the player walks. Those with a menu.
        fn run(&mut self, times: usize, mouse: i32, picture: f32, walk: f32) -> usize {
            let one = |time| {
                // To and fro, or the cursor would leave the screen.
                let way = if time / 8 % 2 == 0 { 1 } else { -1 };
                self.yaw += picture * way as f32 / 1000.;
                self.at += walk;
                self.seen.cursor += mouse * way;
                self.seen.camera.forward = [self.yaw.cos(), self.yaw.sin(), 0.];
                self.seen.camera.at = [self.at, 0., 0.];
                self.menu.add(Some(self.seen))
            };
            (0..times).map(one).filter(|open| *open).count()
        }

        fn played() -> Self {
            let mut game = Self::new();
            assert_eq!(game.run(200, 20, 24., 0.), 0);
            game
        }
    }

    #[test]
    fn a_cursor_that_shows_is_a_menu_until_it_hides() {
        let mut game = Game::played();
        game.seen.shown = true;
        assert_eq!(game.run(10, 0, 0., 0.), 9);
        assert_eq!(game.run(10, 20, 0., 0.), 10);
        game.seen.shown = false;
        assert_eq!(game.run(10, 0, 0., 0.), 0, "one who stands still has them back too");
    }

    #[test]
    fn a_mouse_that_turns_nothing_is_a_menu_until_the_camera_turns_or_goes() {
        for (picture, walk) in [(24., 0.), (0., 0.2)] {
            let mut game = Game::played();
            assert_eq!(game.run(10, 0, 0., 0.), 0, "nobody touches it");
            assert_eq!(game.run(10, 20, 0., 0.), 6);
            assert_eq!(game.run(400, 90, 0., 0.), 400);
            assert_eq!(game.run(10, 0, 0.1, 0.), 10, "it stays while the mouse rests");
            assert!(game.run(10, 0, picture, walk) <= 2, "however far the mouse went");
        }
    }

    #[test]
    fn a_slow_mouse_an_end_of_looking_up_and_a_captured_cursor_are_play() {
        let mut game = Game::played();
        assert_eq!(game.run(80, 10, 1.7, 0.), 0, "a slow one");
        assert_eq!(game.run(80, 0, 0., 0.), 0, "only up and down");
        assert_eq!(game.run(80, 0, 24., 0.), 0, "the game puts it back each frame");
    }

    #[test]
    fn a_game_played_with_its_cursor_shown_has_no_menus() {
        let mut game = Game::new();
        game.seen.shown = true;
        assert_eq!(game.run(200, 20, 0., 0.) + game.run(200, 0, 0., 0.2), 0, "a strategy");
        // Its cursor hides as the camera is turned by a button.
        game.seen.shown = false;
        assert_eq!(game.run(80, 0, 24., 0.), 0);
        game.seen.shown = true;
        assert_eq!(game.run(200, 20, 0., 0.2), 0);
    }

    #[test]
    fn a_pause_forgets_only_the_moment_and_waits_for_the_cursor_to_go() {
        let mut game = Game::played();
        game.seen.shown = true;
        assert_eq!(game.run(5, 0, 0., 0.), 4);
        assert!(!game.menu.add(None));
        assert_eq!(game.run(5, 0, 0., 0.), 0);
        assert_eq!(game.run(5, 0, 0., 0.), 3);
    }

    #[test]
    fn a_menu_open_before_our_own_cursor_is_open_after_it() {
        let mut game = Game::played();
        assert!(!game.menu.pause());
        game.seen.shown = true;
        assert_eq!(game.run(6, 0, 0., 0.), 0, "ours may still show");
        assert_eq!(game.run(10, 0, 0., 0.), 9);
        assert!((0..50).all(|_| game.menu.pause()));
        assert_eq!(game.run(10, 0, 0., 0.), 10, "no moment without it");
        game.menu.pause();
        game.seen.shown = false;
        assert_eq!(game.run(1, 0, 0., 0.), 0, "closed meanwhile");
        assert!(game.run(10, 20, 0., 0.) > 0);
        assert!(!game.menu.pause(), "a mouse that turned nothing has to be seen anew");
    }

    #[test]
    fn an_animated_menu_stays_open_until_the_cursor_hides() {
        let mut game = Game::played();
        game.seen.shown = true;
        assert_eq!(game.run(9999, 0, 24., 0.), 9998);
        assert!(game.menu.without_camera(true));
        assert_eq!(game.run(10, 0, 24., 0.), 10);
        game.seen.shown = false;
        assert_eq!(game.run(1, 20, 24., 0.), 0);
        game.seen.shown = true;
        assert_eq!(game.run(10, 0, 24., 0.), 9, "reopened immediately");
    }
}
