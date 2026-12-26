//! The anti-cheat an install shows signs of on disk: marker names in a few named folders, never a walk.

use std::{
    collections::HashSet,
    fs,
    path::{Path, PathBuf},
};

use model::{AntiCheat, Install, normalize_folder};

use crate::paths::{inside, start_exe};

/// The anti-cheat the marker names in `install`'s folders show: its location, its start executable's folder, the
/// folder of each of `record_exes` (the version files of the records it matches), and an Unreal game's
/// `<game>\Binaries\Win64`. Sorted, without repeats (blocking).
pub fn read(install: &Install, record_exes: &[&str]) -> Vec<AntiCheat> {
    let location = &install.location;
    let start = start_exe(install);
    // A record's path is remote data: only one inside the install is read.
    let versions = record_exes.iter().filter_map(|exe| inside(exe)).map(|exe| location.join(exe));
    let root = children(location);
    let mut found: Vec<AntiCheat> = root.iter().filter_map(|(name, dir)| marker(name, *dir)).collect();
    let mut seen = HashSet::from([normalize_folder(location)]);
    let parents = start.into_iter().chain(versions).filter_map(|file| file.parent().map(Path::to_owned));
    for folder in parents.chain(unreal_binaries(location, &root)) {
        if seen.insert(normalize_folder(&folder)) {
            found.extend(children(&folder).iter().filter_map(|(name, dir)| marker(name, *dir)));
        }
    }
    found.sort();
    found.dedup();
    found
}

/// A folder's children, each name and whether it is a folder; none when it cannot be read.
fn children(folder: &Path) -> Vec<(String, bool)> {
    let Ok(entries) = fs::read_dir(folder) else { return Vec::new() };
    entries
        .flatten()
        .map(|entry| (entry.file_name().to_string_lossy().into_owned(), entry.file_type().is_ok_and(|kind| kind.is_dir())))
        .collect()
}

/// For a folder with an `Engine` child (Unreal), where each other child's binaries are.
fn unreal_binaries(location: &Path, entries: &[(String, bool)]) -> Vec<PathBuf> {
    if !entries.iter().any(|(name, dir)| *dir && name.eq_ignore_ascii_case("Engine")) {
        return Vec::new();
    }
    let others = entries.iter().filter(|(name, dir)| *dir && !name.eq_ignore_ascii_case("Engine"));
    others.map(|(name, _)| location.join(name).join("Binaries").join("Win64")).filter(|path| path.is_dir()).collect()
}

/// The anti-cheat a direct child of a folder names, by its name alone, ASCII case apart. Names adapted from SteamDB's
/// FileDetectionRuleSets (MIT, (c) 2021 SteamDB): https://github.com/SteamDatabase/FileDetectionRuleSets
/// Not a sign by itself, so left out: `pb`, `SGuard`, `Settings.json`, `*_BE.exe`, `*_EAC.exe`,
/// `start_protected_game.exe`, `__Installer`.
fn marker(name: &str, dir: bool) -> Option<AntiCheat> {
    let name = name.to_ascii_lowercase();
    if dir {
        return match name.as_str() {
            "easyanticheat" => Some(AntiCheat::EasyAntiCheat),
            "battleye" => Some(AntiCheat::BattlEye),
            "anticheatexpert" | "aceantibotclient" => Some(AntiCheat::Ace),
            "gameguard" => Some(AntiCheat::GameGuard),
            "xigncode" => Some(AntiCheat::Xigncode),
            "blackcipher" => Some(AntiCheat::BlackCipher),
            "hshield" => Some(AntiCheat::HackShield),
            "punkbuster" => Some(AntiCheat::PunkBuster),
            "eaanticheat" => Some(AntiCheat::EaAntiCheat),
            _ => None,
        };
    }
    match name.as_str() {
        "easyanticheat_setup.exe" | "easyanticheat_eos_setup.exe" | "easyanticheat.dll" | "easyanticheat_x64.dll" | "eac_server64.dll" => {
            Some(AntiCheat::EasyAntiCheat)
        }
        "beservice.exe" | "beservice_x64.exe" => Some(AntiCheat::BattlEye),
        "eaanticheat.installer.exe" | "eaanticheat.gameservicelauncher.exe" => Some(AntiCheat::EaAntiCheat),
        "equ8_conf.json" => Some(AntiCheat::Equ8),
        "neacsafe64.sys" | "neacsafe64_ex.sys" | "nep2.dll" => Some(AntiCheat::NetEase),
        "gameguard.des" => Some(AntiCheat::GameGuard),
        "pnkbstra.exe" | "pbsvc.exe" | "pbsv.dll" => Some(AntiCheat::PunkBuster),
        "randgrid.sys" => Some(AntiCheat::Ricochet),
        "blackcall.aes" | "blackcall64.aes" | "blackcat64.sys" => Some(AntiCheat::BlackCipher),
        _ if name.ends_with(".xem") => Some(AntiCheat::Xigncode),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use model::Origin;

    use super::*;

    fn install(location: &Path) -> Install {
        crate::stores::found("steam:1", location.to_owned()).unwrap()
    }

    fn touch(path: &Path) {
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, []).unwrap();
    }

    #[test]
    fn a_marker_folder_in_the_install_is_found_whatever_its_case() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path();
        fs::create_dir_all(root.join("easyanticheat")).unwrap();
        touch(&root.join("BESERVICE.EXE"));
        assert_eq!(read(&install(root), &[]), [AntiCheat::EasyAntiCheat, AntiCheat::BattlEye]);
    }

    #[test]
    fn an_xem_file_is_xigncode() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path();
        touch(&root.join("a.XEM"));
        assert_eq!(read(&install(root), &[]), [AntiCheat::Xigncode]);
    }

    #[test]
    fn an_unreal_games_battleye_is_found_under_binaries() {
        let temp = tempfile::tempdir().unwrap();
        let (unreal, plain) = (temp.path().join("unreal"), temp.path().join("plain"));
        fs::create_dir_all(unreal.join("Engine")).unwrap();
        touch(&unreal.join("Game").join("Binaries").join("Win64").join("BEService_x64.exe"));
        // Not under the named path: not read.
        touch(&unreal.join("Game").join("Content").join("EasyAntiCheat.dll"));
        assert_eq!(read(&install(&unreal), &[]), [AntiCheat::BattlEye]);

        touch(&plain.join("Game").join("Binaries").join("Win64").join("BEService_x64.exe"));
        assert_eq!(read(&install(&plain), &[]), []);
    }

    #[test]
    fn a_picks_own_folder_and_a_records_version_folder_are_read() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path();
        let (bin, other) = (root.join("bin"), root.join("other"));
        touch(&bin.join("game.exe"));
        touch(&bin.join("EasyAntiCheat.dll"));
        touch(&other.join("version.dll"));
        touch(&other.join("pbsvc.exe"));
        let picked = Install::new(Origin::Picked(bin.join("game.exe")), root.to_owned());
        assert_eq!(read(&picked, &[]), [AntiCheat::EasyAntiCheat]);
        assert_eq!(read(&picked, &[r"other\version.dll"]), [AntiCheat::EasyAntiCheat, AntiCheat::PunkBuster]);
        let launched = Install { exe: Some(r"bin\game.exe".into()), ..install(root) };
        assert_eq!(read(&launched, &[]), [AntiCheat::EasyAntiCheat]);
        let inner = install(&bin);
        let outside = other.join("version.dll").display().to_string();
        assert_eq!(
            read(&inner, &[r"..\other\version.dll", &outside]),
            [AntiCheat::EasyAntiCheat],
            "a record's path never leaves the install"
        );
    }

    #[test]
    fn names_that_are_no_sign_by_themselves_find_nothing() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path();
        fs::create_dir_all(root.join("pb")).unwrap();
        fs::create_dir_all(root.join("__Installer")).unwrap();
        for file in ["SGuard64.exe", "Settings.json", "Game_BE.exe", "Game_EAC.exe", "start_protected_game.exe"] {
            touch(&root.join(file));
        }
        assert_eq!(read(&install(root), &[]), []);
        assert_eq!(read(&install(&root.join("missing")), &[]), [], "a folder that cannot be read adds nothing");
    }

    #[test]
    fn a_folder_met_twice_is_read_once_and_the_signs_are_sorted_without_repeats() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path();
        touch(&root.join("GameGuard.des"));
        touch(&root.join("EasyAntiCheat_x64.dll"));
        touch(&root.join("eac_server64.dll"));
        fs::create_dir_all(root.join("GameGuard")).unwrap();
        let picked = Install::new(Origin::Picked(root.join("game.exe")), root.to_owned());
        let found = read(&picked, &["game.exe", "game.exe"]);
        assert_eq!(found, [AntiCheat::EasyAntiCheat, AntiCheat::GameGuard]);
    }
}
