//! Drawing inside a game's own frame: the overlay loaded into the game, which shows the textures it is given.

use futures::{future::BoxFuture, stream::BoxStream};
use serde::{Deserialize, Serialize};

use crate::{Failure, Process};

/// What goes into a game to draw there. Every call blocks.
pub trait OverlayDll: Send + Sync {
    /// Loads it into `game` unless it is there, and links to it. `Refused`: another host has the game; `Architecture`:
    /// a 32-bit game and no DLL for it, nothing went in; `SetupNeeded`: none is here.
    fn enter(&self, game: &Process, shader: Option<crate::looks::BodyCode>) -> Result<Canvas, Failure>;
    /// Draw the same shader without a game, on an offscreen device.
    fn samples(
        &self,
        _shader: &crate::looks::BodyCode,
        _values: crate::styles::Uniforms,
        _poses: &[Stand],
    ) -> Option<crate::styles::Samples> {
        None
    }
    /// Looks for the camera of `game` as `Layers::world` does, its marks in a window over the game and nothing in it.
    fn over(&self, game: &Process, known: &[String], now: bool) -> Result<World, Failure>;
    /// The release that enters the next game; `None`: none is here.
    fn release(&self) -> Option<String>;
    /// Fetches the newest release this build works with unless it is here; whether another came.
    fn renew(&self) -> Result<bool, Failure>;
}

/// The overlay inside one game. Dropping it closes what it shows and the link; the overlay stays in the game.
pub struct Canvas {
    pub layers: Box<dyn Layers>,
    /// Ends when the overlay can no longer draw: the link is lost, a texture it cannot open. A game that closes
    /// without a word may leave it open: its run's end drops the canvas.
    pub events: BoxStream<'static, CanvasEvent>,
}

/// Calls queue and return at once: they come from the UI thread, inside a draw.
pub trait Layers: Send {
    /// Shows `layer`, or moves it or gives it a new frame.
    fn show(&self, layer: u32, rect: Rect, frame: Texture);
    fn hide(&self, layer: u32);
    /// `layer` takes the mouse over its rect, and the keys once clicked; the game gets neither.
    fn interact(&self, layer: u32, on: bool);
    /// The overlay takes all of the game's input and shows the cursor.
    fn block(&self, on: bool);
    /// Raw input tells the game nothing of a mouse button, by its virtual key, until 0: it would go past our hook.
    fn hide_button(&self, button: u8);
    /// The pointer's shape over `layer`.
    fn cursor(&self, layer: u32, cursor: Cursor);
    /// Looks for the game's camera, in the place of the world before: by the ways `known` from an earlier run at once, else in the
    /// game's memory, once the game is played or `now`.
    fn world(&self, known: &[String], now: bool) -> Result<World, Failure>;
}

/// The game's own world, seen by the camera in its memory. Dropped, it takes its marks along.
pub struct World {
    pub scene: Box<dyn Scene>,
    pub sights: BoxStream<'static, Sight>,
}

/// What the camera shows of some points at one moment.
#[derive(Clone, Debug)]
pub struct Projection {
    pub camera: Camera,
    /// Focal length in pixels.
    pub focal: f32,
    /// In the order the points were given.
    pub points: Vec<Projected>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Projected {
    /// Of the game's frame, outside of it too. `None`: behind the camera.
    pub pixel: Option<[f32; 2]>,
    /// What stands there, when a body was asked for.
    pub body: Option<ProjectedBody>,
}

/// In pixels.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ProjectedBody {
    /// A camera that leans has it aside of the place.
    pub head: [f32; 2],
    pub tall: f32,
    /// To each side.
    pub half: f32,
}

/// Calls queue and return at once, as `Layers`' do.
pub trait Scene: Send {
    /// The picture the marks are cut from: BGRA, multiplied by its alpha. A part that a mark shows stays as it is.
    fn atlas(&self, size: (u32, u32), bgra: Vec<u8>);
    /// Instead of those before, back to front. Those with a body lie below all the sprites; without `body` nothing stands at them.
    fn show(&self, marks: Vec<WorldMark>, body: Option<Body>);
    /// How much of the marks that fade shows behind what stands before them.
    fn dim(&self, share: f32);
    /// Of the marks and the ring.
    fn clear(&self) {
        self.show(Vec::new(), None);
        self.aim(None);
    }
    /// Whether bodies show in this game: known with its first frame.
    fn bodies(&self) -> bool;
    /// `None` while it is looked for.
    fn camera(&self) -> Option<Camera>;
    /// `points` by one sample of the camera, and `body` as it would stand at each. `None` while the camera is looked for.
    fn project(&self, points: &[[f32; 3]], body: Option<Body>) -> Option<Projection>;
    /// The size of the game's frame, once there is one.
    fn frame(&self) -> Option<(u32, u32)>;
    /// Shows a ring over a pixel of the game's frame that lies on what is there, until `None`. Only where `pick` tells a point.
    fn aim(&self, aim: Option<WorldAim>);
    /// What lies under a pixel of the game's frame. The next question ends this one as `Nothing`.
    fn pick(&self, at: [u32; 2]) -> BoxFuture<'static, Surface>;
    /// Marks over the game; inside they are its picture.
    fn hide_from_capture(&self, on: bool);
}

/// The game's, in the coordinates of the marks.
#[derive(Clone, Copy, Debug)]
pub struct Camera {
    pub at: [f32; 3],
    /// Where it looks, a unit long.
    pub forward: [f32; 3],
    /// The screen's right, a unit long.
    pub right: [f32; 3],
    /// Which of the three axes goes up in the world.
    pub up: usize,
    /// How far its near plane is, in the game's units.
    pub near: f32,
}

/// Games in metres have the near plane at a few hundredths to a third; those in centimetres, as Unreal's, at 1 to 10.
const CENTIMETRES: f32 = 0.5;

impl Camera {
    /// Game units in a metre.
    pub fn metre(&self) -> f32 {
        if self.near > CENTIMETRES { 100. } else { 1. }
    }

    /// So many metres on, the way it looks, and to its right: at the player it hangs behind.
    pub fn ahead(self, metres: f32, right: f32) -> Self {
        let way = |i: usize| (self.forward[i] * metres + self.right[i] * right) * self.metre();
        Self { at: std::array::from_fn(|i| self.at[i] + way(i)), ..self }
    }
}

/// A part of the atlas. `anchor` is the pixel of it, or beside it, that lies on the place it marks.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sprite {
    pub corner: [u16; 2],
    pub size: [u16; 2],
    pub anchor: [i16; 2],
}

/// `at` is a point of the game's world as its camera has it: a trainer may tell the same place otherwise.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WorldMark {
    pub at: [f32; 3],
    pub sprite: Sprite,
    /// Inside a game whose depth is known it fades behind what is nearer by more than this, in the marks' units. 0: it never does. Marks
    /// of one place fade together.
    pub slack: f32,
    pub stand: Stand,
}

/// How a mark stands at its place.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Stand {
    #[default]
    Flat,
    /// The sprite's anchor is on the head of the body that stands there.
    Over,
    /// The `Body` stands there, with the sprite for its icon.
    Body {
        /// Red, green and blue.
        colour: [u8; 3],
        /// Dim and still.
        quiet: bool,
        /// With a beam over it and rings on the ground.
        target: bool,
        aimed: bool,
    },
}

/// What stands at the marks that have a body: the same at all of them.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Body {
    pub solid: Solid,
    pub custom: Option<crate::styles::Uniforms>,
    /// Candidate bodies before projection and grouping.
    pub count: usize,
    /// In the marks' units.
    pub metre: f32,
    /// Of its own size.
    pub share: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Solid {
    Medal,
    Beacon,
    Chevrons,
}

impl Solid {
    /// Whether the mark's sprite is seen on it.
    pub fn has_icon(self) -> bool {
        self == Self::Medal
    }
}

/// A ring of dots with one in the middle: those of its edge lie below those of its line.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WorldAim {
    /// The pixel.
    pub at: [u32; 2],
    pub edge: Sprite,
    pub line: Sprite,
    pub middle: Sprite,
    pub distance: Option<WorldDistance>,
    /// Farther from the camera than this, in its units, nothing is shown.
    pub reach: f32,
}

/// How far what a ring lies on is, beside it: it follows the aim in every frame, so the overlay in the game counts it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WorldDistance {
    /// Of its plate: where it starts and where it ends.
    pub ends: [Sprite; 2],
    /// From 0.
    pub digits: [Sprite; 10],
    /// In the marks' coordinates, and what a unit along each axis of those counts.
    pub from: [f32; 3],
    pub scale: [f32; 3],
}

/// What a pixel of the game's frame shows.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Surface {
    /// In the marks' coordinates.
    Point([f32; 3]),
    /// The sky, or not told this time.
    Nothing,
    /// Never told: the overlay is not in the game, or cannot read its depth.
    Unsupported,
}

/// How the search for the game's camera goes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Sight {
    /// Play alone did not tell the camera: the player has to look around for a few seconds.
    Turn,
    Found,
    /// The ways to it, to keep for the next run.
    Paths(Vec<String>),
    /// Looked for again.
    Lost,
    /// Given up, but for the known ways.
    Unfound,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Cursor {
    #[default]
    Arrow,
    Text,
    Cross,
    Hand,
    ResizeLeftRight,
    ResizeUpDown,
    /// Up-left and down-right.
    ResizeFalling,
    /// Up-right and down-left.
    ResizeRising,
    NotAllowed,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CanvasEvent {
    /// The overlay in the game answered: layers show from now on. Its size follows once known.
    Ready,
    /// The game draws on another GPU than the app: no layer ever shows.
    OtherGpu,
    /// The game's frame as the overlay draws in it, in the game's pixels: a layer placed by it moves.
    Resized { width: u32, height: u32 },
    /// A Win32 input message to an interactive layer as the game got it, its point relative to the layer's rect.
    Input { layer: u32, message: u32, wparam: usize, lparam: isize },
}

/// In the game's frame, its pixels.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Rect {
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
}

/// A drawn frame in a GPU texture another process opens by its shared handle.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Texture {
    /// The legacy (KMT) shared handle, a number valid in any process.
    pub handle: usize,
    pub width: u32,
    pub height: u32,
    /// `None`: complete already, or the system has no fences.
    pub ready: Option<Fence>,
}

/// When a frame is complete: who copies it in this process waits for it on the GPU, else it may copy the one before.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Fence {
    /// An `ID3D11Fence`'s shared handle.
    pub handle: usize,
    pub value: u64,
}

#[cfg(test)]
mod tests {
    use super::Camera;

    #[test]
    fn a_camera_goes_ahead_in_the_units_of_its_game() {
        for (near, metre) in [(0.05, 1.), (10., 100.)] {
            let camera = Camera { at: [10., 20., 30.], forward: [0., 1., 0.], right: [1., 0., 0.], up: 2, near };
            assert_eq!(camera.ahead(4., 0.5).at, [10. + 0.5 * metre, 20. + 4. * metre, 30.]);
        }
    }
}
