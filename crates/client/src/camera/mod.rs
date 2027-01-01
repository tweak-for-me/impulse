//! Per-game camera paths, coordinate fit and third-person offset.

mod fit;
mod menu;
mod orbit;

use std::collections::HashMap;

use serde::{Deserialize, Serialize};

pub use fit::{Fit, Fitting, plausible};
pub use menu::{Menu, Seen};
pub use orbit::{Hang, Orbit};

use crate::{
    library::GameId,
    storage::{Paths, Stored},
};

#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Camera {
    /// As the overlay told them. Another build of the game may end them all: the search finds new ones.
    pub paths: Vec<String>,
    pub fit: Option<Fit>,
    /// Learned by `Orbit`; an explicit `GameProfile::behind` takes priority.
    #[serde(rename = "hang")]
    pub camera_offset: Option<Hang>,
}

#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
struct Kept {
    games: HashMap<GameId, Camera>,
}

pub struct Cameras(Stored<Kept>);

impl Cameras {
    pub fn load(paths: &Paths) -> Self {
        let mut kept = Stored::<Kept>::load(paths.cameras());
        if kept.games.values().any(|camera| camera.fit.is_some_and(|fit| !fit.is_sound())) {
            kept.get_mut().games.values_mut().for_each(|camera| camera.fit = camera.fit.filter(Fit::is_sound));
        }
        Self(kept)
    }

    pub fn of(&self, game: &GameId) -> Camera {
        self.0.games.get(game).cloned().unwrap_or_default()
    }

    pub fn edit(&mut self, game: &GameId, change: impl FnOnce(&mut Camera)) {
        self.0.edit(|kept| change(kept.games.entry(game.clone()).or_default()));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_camera_is_there_the_next_time() {
        let (paths, game) = (crate::storage::temp_paths(), GameId::exe("C:\\game.exe".as_ref()));
        Cameras::load(&paths).edit(&game, |camera| camera.paths = vec!["10,20 game.exe".into()]);
        assert_eq!(Cameras::load(&paths).of(&game).paths, ["10,20 game.exe"]);
    }

    #[test]
    fn a_damaged_fit_is_found_anew_and_the_rest_stays() {
        let paths = crate::storage::temp_paths();
        for (axes, scale, sound) in
            [("[2,0,1]", "[1,1,-1]", true), ("[3,0,1]", "[1,1,1]", false), ("[0,0,1]", "[1,1,1]", false), ("[0,1,2]", "[0,1,1]", false)]
        {
            let json = format!(
                r#"{{"version":{},"games":{{"wand:1":{{"paths":["a"],"fit":{{"axes":{axes},"scale":{scale},"arm":1}}}}}}}}"#,
                crate::storage::VERSION
            );
            std::fs::create_dir_all(paths.cameras().parent().unwrap()).unwrap();
            std::fs::write(paths.cameras(), json).unwrap();
            let camera = Cameras::load(&paths).of(&GameId::parse("wand:1").unwrap());
            assert_eq!((camera.fit.is_some(), camera.paths.len()), (sound, 1), "{axes} {scale}");
        }
    }
}
