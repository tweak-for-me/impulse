//! Whose a thing is: a framed picture is a plugin's, a bare glyph is Impulse's own.

use gpui_kit::{App, ImageSource, SharedString};
use i18n::Arg;
use tweak_ui::widgets::{Item, Picture, picture};

use super::{key, text::tf};

/// The plugin something is from, as the user knows it.
#[derive(Clone, Debug, PartialEq)]
pub struct Credit {
    pub name: SharedString,
    /// The address of its icon.
    icon: Option<SharedString>,
}

impl Credit {
    pub fn new(name: &str, icon: Option<String>) -> Self {
        Self { name: name.to_owned().into(), icon: icon.map(Into::into) }
    }

    fn art(&self) -> Option<ImageSource> {
        self.icon.clone().map(ImageSource::from)
    }

    /// Beside the plugin's words: assistive tech is told these alone.
    pub fn picture(&self, side: f32) -> Picture {
        picture(self.name.clone(), self.art()).size(side).decoration()
    }

    /// A menu's item in the plugin's frame.
    pub fn item(&self, label: impl Into<SharedString>) -> Item {
        Item::new(label).picture(self.name.clone(), self.art())
    }

    /// `part` and the plugin it is from, in one line; one name when they share it.
    pub fn of(&self, part: &str, cx: &App) -> SharedString {
        if self.name == part {
            return self.name.clone();
        }
        tf(cx, key::PLUGINS_FROM, &[("part", Arg::Str(part)), ("plugin", Arg::Str(&self.name))])
    }
}
