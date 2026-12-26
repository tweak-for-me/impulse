//! The player's position, through the variables Wand's maps use.

use anyhow::{Result, anyhow, ensure};
use futures::future;
use model::{Failure, FailureKind};

use super::{Outcome, Session};

const AXES: [&str; 3] = ["wm_coord_x", "wm_coord_y", "wm_coord_z"];
pub(super) const TRACKED_KEYS: [&str; 5] = ["wm_coord_x", "wm_coord_y", "wm_coord_z", "wm_coord_get", "wm_coord_set"];

impl Session {
    /// In the game's own coordinates; an axis the trainer never sent is NaN: some send no height, and which axis is
    /// up is the map's to say.
    pub async fn position(&self) -> Result<[f64; 3]> {
        let _turn = self.coords.lock().await;
        {
            // Clear prior axes so an incomplete response never mixes stale height or coordinates.
            let mut values = self.shared.values.lock();
            for axis in AXES {
                values.remove(axis);
            }
        }
        self.signal("wm_coord_get").await?;
        let values = self.shared.values.lock();
        let position = AXES.map(|name| values.get(name).copied().unwrap_or(f64::NAN));
        // All zeros is no player yet, as in the main menu; a NaN is not above zero either.
        ensure!(position.iter().any(|axis| axis.abs() > 0.), "the trainer sent no position");
        ensure!(position.iter().all(|axis| !axis.is_infinite()), "the trainer sent an invalid position");
        Ok(position)
    }

    pub async fn teleport(&self, to: [f64; 3], valid: &(dyn Fn() -> bool + Sync)) -> Result<()> {
        let _turn = self.coords.lock().await;
        ensure!(valid(), Failure::new(FailureKind::Refused));
        let sets = AXES.iter().zip(to).map(|(name, value)| self.set_value(name, value));
        let outcomes = future::try_join_all(sets).await?;
        if outcomes.iter().any(|outcome| *outcome != Outcome::Set) {
            return Err(anyhow!("the trainer refused the position").context(Failure::new(FailureKind::Refused)));
        }
        ensure!(valid(), Failure::new(FailureKind::Refused));
        self.signal("wm_coord_set").await
    }

    /// Sets a request variable to -1: the trainer acts on it, then answers by setting it to 1.
    async fn signal(&self, name: &'static str) -> Result<()> {
        // So an earlier answer does not count for this request.
        self.shared.values.lock().insert(name, -1.);
        let outcome = self.set_value(name, -1.).await?;
        let answered = self.shared.values.lock().get(name) == Some(&1.);
        ensure!(outcome == Outcome::Changed && answered, "the trainer did not act on {name}");
        Ok(())
    }
}
