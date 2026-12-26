//! What the pane shows in place of a game: the scan, an empty list, a catalog that could not be read.

use gpui_kit::{App, Div};
use model::Failure;

use super::Library;
use crate::ui::{
    key, notice_card,
    text::{failed, t},
};

/// The pane before there is a game to open.
pub fn vacant(library: &Library, cx: &App) -> Div {
    match (library.list(), library.catalog_failure()) {
        (None, _) => notice_card(t(cx, key::LIBRARY_SCANNING_TAG), t(cx, key::LIBRARY_SCANNING), t(cx, key::LIBRARY_SCANNING_BODY), cx),
        (Some(_), Some(failure)) => catalog_failed(failure, cx),
        (Some(_), None) => notice_card(t(cx, key::LIBRARY_EMPTY_TAG), t(cx, key::LIBRARY_EMPTY), t(cx, key::LIBRARY_EMPTY_BODY), cx),
    }
}

/// The notice where a catalog record would show: the catalog could not be read.
pub fn catalog_failed(failure: &Failure, cx: &App) -> Div {
    notice_card(t(cx, key::CATALOG_FAILED_TAG), t(cx, key::CATALOG_FAILED), failed(cx, key::CATALOG_FAILED_BODY, failure), cx)
}
