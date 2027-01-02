//! What the app fetches for a plugin: its own files, and what is on its hosts. A pack without a script has this alone.

use std::{sync::Arc, time::Duration};

use model::{Downloads, Failure, FailureKind, Files, Ref, Source, SourceId, Text, extensions::Lifetime};

use crate::{
    assets::Assets,
    runtime::{self, Net},
};

const MOST: u64 = 64 << 20;
const TIME: Duration = Duration::from_secs(60);

pub struct Media {
    pub source: SourceId,
    pub name: String,
    pub texts: Files,
    pub assets: Assets,
    pub net: Net,
    pub life: Arc<Lifetime>,
}

impl Source for Media {
    fn id(&self) -> SourceId {
        self.source.clone()
    }

    fn texts(&self) -> Files {
        self.texts.clone()
    }

    fn name(&self) -> Text {
        Text::Plain(self.name.clone())
    }
}

impl Downloads for Media {
    fn download(&self, url: &str) -> Result<Vec<u8>, Failure> {
        let gone = || Failure::new(FailureKind::Refused);
        if !self.life.live() {
            return Err(gone());
        }
        let bytes = match self.assets.named(url) {
            Some(name) => self.assets.read(&name)?,
            None => {
                let ours = Ref::parse(url).filter(|url| url.source() == &self.source && url.id().starts_with("//"));
                let Some(ours) = ours else {
                    let detail = format!("{}: not a URL of this plugin", self.source.as_str());
                    return Err(Failure { detail, ..gone() });
                };
                (self.net)(&format!("https:{}", ours.id()), MOST, TIME).map_err(runtime::guest)?
            }
        };
        self.life.live().then_some(bytes).ok_or_else(gone)
    }
}
