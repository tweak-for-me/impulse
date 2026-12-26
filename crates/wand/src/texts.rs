//! Wand's messages, one const per `wand-*` message of the app's `locales/en.ftl`; `checks` holds the two together.

use model::Text;

pub struct Key(&'static str);

pub const STORE_MAPS: Key = Key("wand-store-maps");
pub const STORE_MAPS_HINT: Key = Key("wand-store-maps-hint");
pub const STORE_CATALOG: Key = Key("wand-store-catalog");
pub const STORE_CATALOG_HINT: Key = Key("wand-store-catalog-hint");
pub const STORE_TRAINERS: Key = Key("wand-store-trainers");
pub const STORE_TRAINERS_HINT: Key = Key("wand-store-trainers-hint");
pub const STORE_TRAINER_FILES: Key = Key("wand-store-trainer-files");
pub const STORE_TRAINER_FILES_HINT: Key = Key("wand-store-trainer-files-hint");
pub const STORE_BROWSER: Key = Key("wand-store-browser");
pub const STORE_BROWSER_HINT: Key = Key("wand-store-browser-hint");
pub const ENGINE: Key = Key("wand-engine");
pub const MOD_BROKEN: Key = Key("wand-mod-broken");
pub const ENGINE_HINT: Key = Key("wand-engine-hint");
pub const ENGINE_ABOUT: Key = Key("wand-engine-about");
pub const ENGINE_TAG: Key = Key("wand-engine-tag");
pub const ENGINE_NEEDS: [Key; 2] = [Key("wand-engine-needs-account"), Key("wand-engine-needs-parts")];
pub const FOLDER: Key = Key("wand-folder");
pub const FOLDER_HINT: Key = Key("wand-folder-hint");
pub const FOLDER_EMPTY: Key = Key("wand-folder-empty");
pub const FOLDER_UNSET: Key = Key("wand-folder-unset");
pub const FOLDER_REAL: Key = Key("wand-folder-real");
pub const FOLDER_OURS: Key = Key("wand-folder-ours");
pub const PART_FILES: Key = Key("wand-part-files");
pub const PART_FILES_ABOUT: Key = Key("wand-part-files-about");
pub const PART_FILES_REAL: Key = Key("wand-part-files-real");
pub const PART_FILES_OURS: Key = Key("wand-part-files-ours");
pub const PART_FILES_SITE: Key = Key("wand-part-files-site");
pub const PART_BROWSER: Key = Key("wand-part-browser");
pub const PART_BROWSER_ABOUT: Key = Key("wand-part-browser-about");
pub const FILES_UNSIGNED: Key = Key("wand-files-unsigned");
pub const FILES_IN_USE: Key = Key("wand-files-in-use");
pub const BROWSER_UNFINISHED: Key = Key("wand-browser-unfinished");
pub const CATEGORY_CHALLENGE: Key = Key("wand-category-challenge");
pub const CATEGORY_ENEMIES: Key = Key("wand-category-enemies");
pub const CATEGORY_GAME: Key = Key("wand-category-game");
pub const CATEGORY_INVENTORY: Key = Key("wand-category-inventory");
pub const CATEGORY_PHYSICS: Key = Key("wand-category-physics");
pub const CATEGORY_PLAYER: Key = Key("wand-category-player");
pub const CATEGORY_STATS: Key = Key("wand-category-stats");
pub const CATEGORY_TELEPORT: Key = Key("wand-category-teleport");
pub const CATEGORY_VEHICLES: Key = Key("wand-category-vehicles");
pub const CATEGORY_WEAPONS: Key = Key("wand-category-weapons");
pub const SIGNED_OUT: Key = Key("wand-signed-out");
pub const NOT_INSTALLED: Key = Key("wand-not-installed");
pub const LOGIN_REFUSED: Key = Key("wand-login-refused");
pub const LOGIN_UNCHECKED: Key = Key("wand-login-unchecked");
pub const LOGIN_UNFINISHED: Key = Key("wand-login-unfinished");
pub const FORM_GOOGLE: Key = Key("wand-form-google");
pub const FORM_WINE: Key = Key("wand-form-wine");
pub const PROBE_FAILED: Key = Key("wand-probe-failed");
pub const PROBE_OK: Key = Key("wand-probe-ok");
pub const PROXY_MISSING: Key = Key("wand-proxy-missing");
pub const PROXY_FAILED: Key = Key("wand-proxy-failed");
pub const PROXY_RESTART: Key = Key("wand-proxy-restart");
pub const SERVICE_SILENT: Key = Key("wand-service-silent");
pub const SERVICE_TAKEN: Key = Key("wand-service-taken");
pub const ACTIVATE_UNSUPPORTED: Key = Key("wand-activate-unsupported");
pub const TRAINER_FILE_MISSING: Key = Key("wand-trainer-file-missing");

/// In the app's domain: an engine's texts show while its source is off.
pub fn app_text(key: Key) -> Text {
    Text::app(key.0)
}

pub fn text(key: Key) -> Text {
    Text::key(&crate::source(), key.0)
}

/// A trainer category's name; `None` for an id Wand's catalog does not have.
pub fn category(id: &str) -> Option<Text> {
    let key = match id {
        "challenge" => CATEGORY_CHALLENGE,
        "enemies" => CATEGORY_ENEMIES,
        "game" => CATEGORY_GAME,
        "inventory" => CATEGORY_INVENTORY,
        "physics" => CATEGORY_PHYSICS,
        "player" => CATEGORY_PLAYER,
        "stats" => CATEGORY_STATS,
        "teleport" => CATEGORY_TELEPORT,
        "vehicles" => CATEGORY_VEHICLES,
        "weapons" => CATEGORY_WEAPONS,
        _ => return None,
    };
    Some(text(key))
}
