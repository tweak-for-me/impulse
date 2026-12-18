pub const TILE: usize = 256;
pub const MAX_LEVEL: u8 = 4;
pub const SIDE: usize = TILE << MAX_LEVEL;

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum Tile {
    Whole,
    Part(u8, u32, u32),
}

impl Tile {
    pub fn filename(self) -> String {
        match self {
            Self::Whole => "whole.jpg".into(),
            Self::Part(z, x, y) => format!("{z}-{x}-{y}.jpg"),
        }
    }
}
