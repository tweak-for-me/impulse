//! The source's messages, one const per `tables-*` message of the app's `locales/en.ftl`; `checks` holds the two
//! together.

use model::Text;

pub struct Key(&'static str);

pub const NAME: Key = Key("tables-name");
pub const KIND: Key = Key("tables-kind");
pub const FOLDER: Key = Key("tables-folder");
pub const FOLDER_HINT: Key = Key("tables-folder-hint");
pub const FOLDER_EMPTY: Key = Key("tables-folder-empty");
pub const PART_ABOUT: Key = Key("tables-part-about");
pub const PART_SITE: Key = Key("tables-part-site");
pub const READ_FAILED: Key = Key("tables-read-failed");
pub const NOT_A_TABLE: Key = Key("tables-not-a-table");
pub const CE_CLOSED: Key = Key("tables-ce-closed");
pub const SET_REFUSED: Key = Key("tables-set-refused");
pub const UNREACHED: Key = Key("tables-unreached");
pub const UNGROUPED: Key = Key("tables-ungrouped");

pub fn text(key: Key) -> Text {
    Text::key(&crate::source(), key.0)
}
