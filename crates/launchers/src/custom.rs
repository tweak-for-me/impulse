//! Installs inferred from executables the user picked.

use std::{
    collections::{HashMap, HashSet},
    fs,
    path::{Path, PathBuf},
};

use anyhow::Result;
use model::{Game, Install, Match, Origin, normalize_folder};

use crate::{
    Found,
    command::{Command, passed},
    matching::{apart, matched, rank, settled},
    paths::{present, same_path},
    stores::xbox::{self, Manifest},
};

/// Folders above a picked executable tried as the install or its package: `Binaries\Win64\x.exe` is three down.
const DEPTH: usize = 5;

/// The games whose `exe` is in a folder at or above `exe`, with that folder, closest first (blocking).
pub fn owners<'a>(games: impl IntoIterator<Item = &'a Game>, exe: &Path) -> Vec<(&'a Game, PathBuf)> {
    // A folder's entries pick the few games to look for, by the first part of their `exe`.
    let mut by_head = HashMap::<String, Vec<&Game>>::new();
    for game in games {
        let Some(path) = game.exe.as_deref().filter(|path| !path.is_empty()) else { continue };
        let head = path.split(['\\', '/']).next().unwrap_or_default();
        by_head.entry(head.to_lowercase()).or_default().push(game);
    }
    let (mut found, mut seen) = (Vec::new(), HashSet::new());
    for dir in above(exe) {
        for entry in fs::read_dir(dir).into_iter().flatten().flatten() {
            let head = entry.file_name().to_string_lossy().to_lowercase();
            for game in by_head.get(&head).into_iter().flatten() {
                let path = game.exe.as_deref().unwrap_or_default();
                if present(&dir.join(path)) && seen.insert(&game.id) {
                    found.push((*game, dir.to_owned()));
                }
            }
        }
    }
    found
}

/// The executable in its own folder, or its store package, which starts no other way (a GDK game's stub exits at once).
pub(crate) fn command(exe: &Path, arguments: Option<&str>) -> Result<Command> {
    if let Some(Manifest { family: Some(family), first_app, .. }) = above(exe).find_map(xbox::package_in) {
        return Ok(xbox::open(&family, first_app.as_deref()));
    }
    let params = arguments.map(passed).transpose()?.map(str::to_owned);
    Ok(Command { target: exe.into(), params, dir: exe.parent().map(Path::to_owned) })
}

/// The folders above a picked executable that may hold its install, closest first.
fn above(exe: &Path) -> impl Iterator<Item = &Path> {
    exe.ancestors().skip(1).take(DEPTH)
}

/// The record a user who picks `exe` means: `game`, or the one of `games` `apart` from it whose version file it is.
pub fn edition<'a>(game: &'a Game, games: impl IntoIterator<Item = &'a Game>, exe: &Path) -> &'a Game {
    let exe = normalize_folder(exe);
    let named = |game: &Game| {
        let file = normalize_folder(Path::new(game.exe.as_deref()?));
        exe.strip_suffix(&file).is_some_and(|folder| folder.ends_with('\\')).then_some(file.len())
    };
    // `x64\game.exe` ends with `game.exe` too: the longest is the one.
    let own = (named(game), game);
    let others = games.into_iter().filter(|other| apart(game, other)).map(|other| (named(other), other));
    others.fold(own, |best, next| if next.0 > best.0 { next } else { best }).1
}

/// The install `exe` gives `game` (none: no record), with the ones of `games` `apart` from it that are there: the folder
/// that holds the game's `exe`, else the executable's own. `None` once the file is gone; one that refuses reading is
/// there (blocking).
pub fn install(game: Option<&Game>, games: &[Game], exe: &Path) -> Option<Found> {
    if !present(exe) {
        return None;
    }
    let owner = game.and_then(|game| owners([game], exe).pop());
    let location = owner.map(|(_, dir)| dir).or_else(|| exe.parent().map(Path::to_owned))?;
    let install = Install::new(Origin::Picked(exe.to_owned()), location);
    let mut exes: Vec<&str> = game.and_then(|game| game.exe.as_deref()).into_iter().collect();
    let mut matches: Vec<Match> = game.map(|game| matched(game, &install)).into_iter().collect();
    let others = game.into_iter().flat_map(|game| games.iter().filter(move |other| apart(game, other)));
    // As in a launcher's install, one with no build is not there.
    let mut others: Vec<_> = others.map(|other| (other, matched(other, &install))).filter(|(_, matched)| matched.build.is_some()).collect();
    rank(&mut others);
    for (other, matched) in others {
        let file = other.exe.as_deref().unwrap_or_default();
        if !exes.iter().any(|had| same_path(Path::new(had), Path::new(file))) {
            exes.push(file);
            matches.push(matched);
        }
    }
    Some(Found { install: settled(install, &exes), matches })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn game(id: &str, exe: &str) -> Game {
        crate::tests::game(id, Some(exe), &[])
    }

    fn part(id: &str, edition: Option<&str>, exe: &str) -> Game {
        Game { edition: edition.map(str::to_owned), ..crate::tests::game(id, Some(exe), &["steam:1"]) }
    }

    /// An executable with a build.
    fn write_exe(path: &Path) {
        let mut image = [0u8; 0x98];
        image[..2].copy_from_slice(b"MZ");
        image[60] = 0x80;
        image[0x80..0x84].copy_from_slice(b"PE\0\0");
        image[0x88] = 7;
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, image).unwrap();
    }

    #[test]
    fn a_picked_executable_brings_the_titles_other_games_of_its_store_that_are_there() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path();
        let (one, two, three) = (r"Game\ME1\Win64\One.exe", r"Game\ME2\Win64\Two.exe", r"Game\ME3\Win64\Three.exe");
        write_exe(&root.join(one));
        write_exe(&root.join(two));
        write_exe(&root.join("Shared.exe"));
        let games = [
            part("1", Some("ME1"), one),
            part("2", Some("ME2"), two),
            part("gone", Some("ME3"), three),
            part("twin", Some("ME1, again"), one),
            // The same game: another store's file, and one the source does not tell apart.
            Game { edition: Some("X".into()), ..crate::tests::game("store", Some("Shared.exe"), &["gog:1"]) },
            part("build", Some("ME2"), "Shared.exe"),
            Game { title_id: "other".into(), ..part("title", Some("Y"), "Shared.exe") },
        ];
        let read = |game: &Game, exe: &str| {
            let found = install(Some(game), &games, &root.join(exe)).unwrap();
            assert_eq!(found.install.location, root);
            found.matches.into_iter().map(|matched| (matched.record.id().to_owned(), matched.build)).collect::<Vec<_>>()
        };
        let matches = |ids: [(&str, Option<u32>); 2]| ids.map(|(id, build)| (id.to_owned(), build)).to_vec();
        // The record it was picked as leads, whichever file it is.
        assert_eq!(read(&games[1], two), matches([("2", Some(7)), ("1", Some(7))]));
        assert_eq!(read(&games[1], one), matches([("2", Some(7)), ("1", Some(7))]));
        // With the record's own file gone, the picked one's folder, as with one game.
        fs::remove_file(root.join(two)).unwrap();
        let alone = install(Some(&games[1]), &games, &root.join(one)).unwrap();
        assert_eq!((alone.install.location.as_path(), alone.matches.len()), (root.join(one).parent().unwrap(), 1));
        assert_eq!(edition(&games[1], &games, &root.join(one)).id, games[0].id);
        assert_eq!(edition(&games[1], &games, &root.join("Launcher.exe")).id, games[1].id);
    }

    #[test]
    fn the_longest_file_names_the_edition_and_a_base_game_needs_no_name() {
        let games = [part("32", None, "Game.exe"), part("64", Some("64Bit"), r"x64\Game.exe"), part("same", None, r"x64\Game.exe")];
        let read = |at: usize, exe: &str| edition(&games[at], &games, Path::new(exe)).id.id().to_owned();
        assert_eq!((read(0, r"C:\G\x64\game.exe"), read(1, r"C:\G\x64\game.exe")), ("64".into(), "64".into()));
        assert_eq!((read(0, r"C:\G\Game.exe"), read(1, r"C:\G\Game.exe")), ("32".into(), "32".into()));
        assert!(!apart(&games[0], &games[2]) && apart(&games[1], &games[0]));
    }

    #[test]
    fn owners_are_found_above_the_executable() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path();
        let bin = root.join("Binaries").join("Win64");
        fs::create_dir_all(&bin).unwrap();
        fs::write(bin.join("Game.exe"), []).unwrap();
        fs::write(root.join("GameAssembly.dll"), []).unwrap();
        let games = [
            game("deep", r"Binaries\Win64\game.exe"),
            game("unity", "GameAssembly.dll"),
            game("other", r"Binaries\Win64\Other.exe"),
            crate::tests::game("none", None, &[]),
        ];
        let found: Vec<_> = owners(&games, &bin.join("Game.exe")).into_iter().map(|(game, dir)| (game.id.id(), dir)).collect();
        assert_eq!(found, [("deep", root.to_owned()), ("unity", root.to_owned())]);

        let installed = install(Some(&games[0]), &games, &bin.join("Game.exe")).unwrap();
        assert_eq!(installed.install.location, root);
        assert_eq!(installed.install.origin, Origin::Picked(bin.join("Game.exe")));
        assert_eq!(installed.matches[0].record, games[0].id);
        // Without its `exe` around, the picked file's folder is the install.
        assert_eq!(install(Some(&games[2]), &games, &bin.join("Game.exe")).unwrap().install.location, bin);
        let unnamed = install(None, &games, &bin.join("Game.exe")).unwrap();
        assert!(unnamed.install.location == bin && unnamed.matches.is_empty(), "with no record, the executable's folder");
        assert!(install(Some(&games[0]), &games, &bin.join("Gone.exe")).is_none());
    }
}
