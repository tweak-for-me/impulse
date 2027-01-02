//! What of a plugin runs on this PC, and how it stands beside what is installed.

use std::cmp::Ordering;

use model::{
    Installed, Replaced,
    market::{Listed, Needs, Part, Release, System, Withdrawn, later},
};
use semver::Version;

use super::Problem;

/// This Impulse and what it runs on.
#[derive(Clone, Debug)]
pub struct Here {
    pub version: Version,
    pub system: System,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Runs {
    Yes,
    NeedsNewer(Version),
    /// Only on these.
    NotHere(Vec<System>),
}

/// How a listed plugin stands on this PC.
#[derive(Clone, Debug, PartialEq)]
pub enum Standing {
    /// It can be installed.
    New,
    Installed,
    Off,
    Update(Version),
    /// `older`: a version of it that runs on this Impulse.
    NeedsNewer {
        needs: Version,
        older: Option<Version>,
    },
    NotHere(Vec<System>),
    Withdrawn(Withdrawn),
}

/// A newer version of an installed plugin, by what its repository says: the package has the last word.
#[derive(Clone, Debug, PartialEq)]
pub struct Update {
    pub release: Release,
    /// What changes against what the user approved.
    pub replaces: Replaced,
}

impl Update {
    /// It asks for nothing the user has not approved.
    pub fn quiet(&self) -> bool {
        !self.replaces.widens()
    }
}

impl Here {
    pub(in crate::plugins) fn now() -> Self {
        let version = Version::parse(env!("CARGO_PKG_VERSION")).expect("the app's version");
        Self { version, system: if agent::wine() { System::Linux } else { System::Windows } }
    }

    pub fn runs(&self, needs: &Needs) -> Runs {
        if !needs.systems.is_empty() && !needs.systems.contains(&self.system) {
            return Runs::NotHere(needs.systems.clone());
        }
        // A pre-release of a version has what the version has.
        let numbers = |version: &Version| (version.major, version.minor, version.patch);
        match &needs.impulse {
            Some(oldest) if numbers(oldest) > numbers(&self.version) => Runs::NeedsNewer(oldest.clone()),
            _ => Runs::Yes,
        }
    }

    /// An `Err` when what needs this does not run here; `older`: a version that does.
    pub(super) fn admits(&self, needs: &Needs, older: Option<Version>) -> Result<(), Problem> {
        match self.runs(needs) {
            Runs::Yes => Ok(()),
            Runs::NotHere(systems) => Err(Problem::NotHere { systems }),
            Runs::NeedsNewer(needs) => Err(Problem::NeedsNewer { needs, older }),
        }
    }

    /// The version to install: the newest that runs here, a pre-release only when there is nothing else.
    pub fn best<'a>(&self, listed: &'a Listed) -> Option<&'a Release> {
        newest(listed, |release| self.runs(&release.needs) == Runs::Yes)
    }

    /// `installed`: the plugin as it is here, when it is.
    pub(super) fn standing(&self, listed: &Listed, installed: Option<&Installed>) -> Standing {
        if let Some(installed) = installed {
            return match (self.update(listed, installed), withdrawn(listed, &installed.version)) {
                (Some(update), _) => Standing::Update(update.release.version),
                (None, Some(withdrawn)) => Standing::Withdrawn(withdrawn.clone()),
                (None, None) if installed.enabled => Standing::Installed,
                (None, None) => Standing::Off,
            };
        }
        let Some(offered) = newest(listed, |_| true) else {
            let withdrawn = listed.releases.iter().find_map(|release| release.withdrawn.clone());
            return withdrawn.map_or(Standing::New, Standing::Withdrawn);
        };
        match self.runs(&offered.needs) {
            Runs::Yes => Standing::New,
            Runs::NotHere(systems) => Standing::NotHere(systems),
            Runs::NeedsNewer(needs) => Standing::NeedsNewer { needs, older: self.best(listed).map(|release| release.version.clone()) },
        }
    }

    pub(super) fn update(&self, listed: &Listed, installed: &Installed) -> Option<Update> {
        let release = self.best(listed)?;
        if later(&release.version.to_string(), &installed.version) != Ordering::Greater {
            return None;
        }
        let replaces = Replaced {
            version: installed.version.clone(),
            access: release.access.since(&installed.access),
            parts: Part::since(&release.adds, &installed.parts),
        };
        Some(Update { release: release.clone(), replaces })
    }
}

fn newest(listed: &Listed, fits: impl Fn(&Release) -> bool) -> Option<&Release> {
    let offered = || listed.releases.iter().filter(|release| release.withdrawn.is_none() && fits(release));
    offered().find(|release| release.version.pre.is_empty()).or_else(|| offered().next())
}

pub(super) fn withdrawn<'a>(listed: &'a Listed, version: &str) -> Option<&'a Withdrawn> {
    let release = listed.releases.iter().find(|release| later(&release.version.to_string(), version) == Ordering::Equal)?;
    release.withdrawn.as_ref()
}
