use std::collections::BTreeMap;

use serde::{Deserialize, Deserializer, Serialize};

use super::Patch;

/// `theme.json`: a seasonal preset can stand in for the user's look, never overwrite it.
#[derive(Clone, Default, Serialize)]
pub struct Theme {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub extension: Option<String>,
    look: Option<Patch>,
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    seasons: BTreeMap<String, Seasonal>,
}

#[derive(Clone, Default, Serialize, Deserialize)]
struct Seasonal {
    #[serde(skip_serializing_if = "Option::is_none")]
    look: Option<Patch>,
    /// Only the choice expires. The patch is kept for the next occurrence.
    #[serde(skip_serializing_if = "Option::is_none")]
    chosen: Option<(i32, bool)>,
}

impl Theme {
    pub fn patch(&self, season: Option<&str>) -> Option<&Patch> {
        match season {
            Some(id) => self.seasons.get(id)?.look.as_ref(),
            None => self.look.as_ref(),
        }
    }

    pub fn keep(&mut self, season: Option<&str>, patch: Patch) {
        let slot = match season {
            Some(id) => &mut self.seasons.entry(id.into()).or_default().look,
            None => &mut self.look,
        };
        *slot = Some(patch);
    }

    pub fn choose(&mut self, id: &str, year: i32, on: bool) {
        self.seasons.entry(id.into()).or_default().chosen = Some((year, on));
    }

    pub fn choice(&self, id: &str, year: i32) -> Option<bool> {
        let (start, on) = self.seasons.get(id)?.chosen?;
        (start == year).then_some(on)
    }
}

impl<'de> Deserialize<'de> for Theme {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        // Early builds kept the first season's two fields at the top level.
        #[derive(Deserialize)]
        struct File {
            extension: Option<String>,
            look: Option<Patch>,
            #[serde(default)]
            seasons: BTreeMap<String, Seasonal>,
            winter: Option<Patch>,
            chosen: Option<(i32, bool)>,
        }
        let File { extension, look, mut seasons, winter, chosen } = File::deserialize(deserializer)?;
        if winter.is_some() || chosen.is_some() {
            seasons.entry("winter".into()).or_insert(Seasonal { look: winter, chosen });
        }
        Ok(Self { extension, look, seasons })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn choices_expire_independently_of_patches_and_each_other() {
        let mut theme: Theme = serde_json::from_value(json!({"look":{"mode":"dark"}})).unwrap();
        assert_eq!(theme.choice("winter", 2026), None);
        theme.choose("winter", 2026, false);
        theme.choose("halloween", 2026, true);
        theme.keep(Some("halloween"), serde_json::from_value(json!({"radius":4})).unwrap());
        let theme: Theme = serde_json::from_value(serde_json::to_value(theme).unwrap()).unwrap();
        assert_eq!(theme.choice("winter", 2026), Some(false));
        assert_eq!(theme.choice("halloween", 2026), Some(true));
        assert_eq!(theme.choice("halloween", 2027), None);
        assert_eq!(theme.patch(Some("halloween")).unwrap()["radius"], 4);
        assert_eq!(theme.patch(Some("winter")), None);
        assert_eq!(theme.patch(None).unwrap()["mode"], "dark");
    }

    #[test]
    fn the_old_season_is_read_but_only_the_catalog_format_is_written() {
        let old = json!({"winter":{"radius":8},"chosen":[2026,false]});
        let theme: Theme = serde_json::from_value(old).unwrap();
        let saved = serde_json::to_value(theme).unwrap();
        assert_eq!(saved, json!({"look":null,"seasons":{"winter":{"look":{"radius":8},"chosen":[2026,false]}}}));
    }
}
