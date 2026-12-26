use std::{collections::HashSet, env, path::PathBuf};

use model::{Game, Install, Locator};

use super::found;
use crate::registry::{CURRENT_USER, INSTALL_LOCATION, LOCAL_MACHINE, UNINSTALL, value_any};

/// Games outside any store; the game says where to look.
pub fn apps(games: &[Game]) -> Vec<Install> {
    // Editions can share one.
    let mut seen = HashSet::new();
    games
        .iter()
        .flat_map(|game| &game.standalone)
        .filter(|app| seen.insert(app.store_id.to_ascii_lowercase()))
        .flat_map(|app| {
            let launcher = &app.launcher;
            let store_id = &app.store_id;
            app.locators
                .iter()
                .filter_map(locate)
                .filter(move |dir| dir.join(launcher).is_file())
                .filter_map(move |location| found(store_id, location))
        })
        .collect()
}

fn locate(locator: &Locator) -> Option<PathBuf> {
    let raw = match locator {
        Locator::Directory(dir) => dir.clone(),
        Locator::RegistryValue(value) => strip_icon_index(&registry_value(value)?),
        Locator::UninstallKey(key) => strip_icon_index(&value_any(LOCAL_MACHINE, &format!(r"{UNINSTALL}\{key}"), INSTALL_LOCATION)?),
    };
    let clean = raw.replace('"', "");
    Some(expand(&clean).replace('/', "\\").into())
}

// Registry values can be quoted and/or carry a trailing icon index: `"C:\Game\game.exe",0`.
fn strip_icon_index(raw: &str) -> String {
    match raw.rsplit_once(',') {
        Some((path, index))
            if !index.trim().is_empty() && index.trim().strip_prefix('-').unwrap_or(index.trim()).bytes().all(|b| b.is_ascii_digit()) =>
        {
            path.to_owned()
        }
        _ => raw.to_owned(),
    }
}

// `HIVE\path\to\key\ValueName`, tried in the 64-bit view, then the 32-bit one.
fn registry_value(full: &str) -> Option<String> {
    let (key, name) = full.rsplit_once('\\')?;
    let (hive, path) = key.split_once('\\')?;
    let root = match hive {
        "HKEY_LOCAL_MACHINE" => LOCAL_MACHINE,
        "HKEY_CURRENT_USER" => CURRENT_USER,
        _ => return None,
    };
    value_any(root, path, name)
}

/// Expands `%VAR%`; unknown variables stay as written.
fn expand(s: &str) -> String {
    let mut out = String::new();
    let mut rest = s;
    while let Some(start) = rest.find('%') {
        let after = &rest[start + 1..];
        let Some(end) = after.find('%') else {
            break;
        };
        out.push_str(&rest[..start]);
        match env::var(&after[..end]) {
            Ok(v) => out.push_str(&v),
            Err(_) => out.push_str(&rest[start..start + end + 2]),
        }
        rest = &after[end + 1..];
    }
    out.push_str(rest);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn expands_known_variables_only() {
        let windir = env::var("windir").unwrap();
        assert_eq!(expand(r"%WINDIR%\x"), format!(r"{windir}\x"));
        assert_eq!(expand("%NO_SUCH_VAR_IMPULSE%/a"), "%NO_SUCH_VAR_IMPULSE%/a");
        assert_eq!(expand("50% off"), "50% off");
    }

    #[test]
    fn directory_commas_stay_and_all_matching_locators_are_emitted() {
        let temp = tempfile::tempdir().unwrap();
        let base = temp.path();
        let first = base.join("First, Deluxe");
        let second = base.join("Second");
        std::fs::create_dir_all(&first).unwrap();
        std::fs::create_dir_all(&second).unwrap();
        std::fs::write(first.join("launcher.exe"), b"").unwrap();
        std::fs::write(second.join("launcher.exe"), b"").unwrap();
        let mut game = crate::tests::game("t", None, &[]);
        game.standalone.push(model::Standalone {
            store_id: "standalone:g".into(),
            launcher: "launcher.exe".into(),
            locators: vec![Locator::Directory(first.display().to_string()), Locator::Directory(second.display().to_string())],
        });
        let found: Vec<_> = apps(&[game]).into_iter().map(|a| a.location).collect();
        assert_eq!(found, [first, second]);
        assert_eq!(strip_icon_index(r#""C:\Game, Deluxe\game.exe",0"#), r#""C:\Game, Deluxe\game.exe""#);
    }
}
