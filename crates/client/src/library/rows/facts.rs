//! What a row shows of its game. Its name: the catalog record's, the launcher's own, the folder's. Its pictures, each
//! from the first that can show: the launcher's own (it has art of every game it installed, a catalog only of some),
//! Steam's art of the title, then the record's. The small square is the launcher's cover or icon cut small, then the
//! record's thumbnail, then a launcher icon that is a URL.

use std::path::Path;

use model::{Image, Install};

use crate::media::{self, Squares};

/// What a row shows; no name from anyone is empty.
#[derive(Debug, Default, PartialEq)]
pub(super) struct Facts {
    pub name: String,
    /// Portrait: the launcher's, else Steam's of the title.
    pub cover: Option<Image>,
    pub hero: Option<Image>,
    /// The banner's when the hero does not load: the next other hero, the cover last; never the small square.
    pub spare: Option<Image>,
    pub thumbnail: Option<Image>,
}

/// `app`: the Steam app of the install or its title (blocking: a file check per picture). A square is only found: the
/// scan makes them (`media::thumbnail`).
pub(super) fn of(app: Option<u32>, record: Option<&model::Game>, install: Option<&Install>, cache: &Path) -> Facts {
    let art = install.map(|install| &install.art);
    let usable = |image: Option<Image>| image.filter(|image| media::usable(cache, image));
    let launcher = |pick: fn(&model::Art) -> &Option<Image>| usable(art.and_then(|art| pick(art).clone()));
    let catalog = |pick: fn(&model::Game) -> &Option<String>| usable(record.and_then(|record| pick(record).clone()).map(Image::Url));
    let steam = usable(app.map(|app| Image::Url(launchers::steam_hero(app))));
    let cover = launcher(|art| &art.cover);
    let portrait = cover.clone().or_else(|| usable(app.map(|app| Image::Url(launchers::steam_cover(app)))));
    let square = art.and_then(|art| media::thumbnail(cache, art, Squares::Reuse)).map(Image::File);
    // A portrait cover is the banner's last resort: cut wide, but art all the same.
    let mut heroes = [launcher(|art| &art.hero), steam, catalog(|record| &record.cover), cover].into_iter().flatten();
    let hero = heroes.next();
    // A launcher icon that is a file, maybe an executable, is never drawn raw: only its square.
    let icon = || launcher(|art| &art.icon).filter(|icon| matches!(icon, Image::Url(_)));
    Facts {
        name: name(record, install),
        cover: portrait,
        spare: heroes.find(|next| Some(next) != hero.as_ref()),
        hero,
        thumbnail: square.or_else(|| catalog(|record| &record.thumbnail)).or_else(icon),
    }
}

/// The record's name, else the launcher's, else the folder's.
pub(in crate::library) fn name(record: Option<&model::Game>, install: Option<&Install>) -> String {
    let folder = |install: &Install| install.location.file_name().map(|name| name.to_string_lossy().into_owned());
    let local = install.into_iter().flat_map(|install| [install.label.clone(), folder(install)]).flatten();
    record.map(|record| record.name.clone()).into_iter().chain(local).find(|name| !name.trim().is_empty()).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use std::fs;

    use model::{Art, Origin, StoreId};

    use super::*;

    fn install(label: Option<&str>, location: &str) -> Install {
        let origin = Origin::Launcher(StoreId::parse("rockstar:1").unwrap());
        let label = label.map(str::to_owned);
        Install { label, ..Install::new(origin, location.into()) }
    }

    const CACHE: &str = "no-art-cache";

    fn url(url: &str) -> Option<Image> {
        Some(Image::Url(url.into()))
    }

    #[test]
    fn a_record_names_the_game_before_the_launcher_and_the_folder_and_steam_art_leads_the_records() {
        let mut record = crate::library::tests::record("wand:1", "t", "steam:1", None);
        (record.cover, record.thumbnail) = (Some("cover".into()), Some("thumb".into()));
        let local = install(Some("Launcher's"), r"C:\Games\Folder");
        let facts = of(Some(7), Some(&record), Some(&local), Path::new(CACHE));
        let expected = Facts {
            name: "Chained Echoes".into(),
            cover: url(&launchers::steam_cover(7)),
            hero: url(&launchers::steam_hero(7)),
            spare: url("cover"),
            thumbnail: url("thumb"),
        };
        assert_eq!(facts, expected);
        assert_eq!(of(None, Some(&record), Some(&local), Path::new(CACHE)).hero, url("cover"));
    }

    #[test]
    fn the_launchers_own_art_leads_and_its_local_cover_gives_the_square() {
        let temp = tempfile::tempdir().unwrap();
        let cache = temp.path();
        let cover = cache.join("library_600x900.jpg");
        image::RgbImage::new(6, 9).save_with_format(&cover, image::ImageFormat::Jpeg).unwrap();
        let mut record = crate::library::tests::record("wand:1", "t", "steam:1", None);
        (record.cover, record.thumbnail) = (Some("cover".into()), Some("thumb".into()));
        let art = Art { hero: url("hero"), cover: Some(Image::File(cover.clone())), icon: url("icon") };
        let local = Install { art, ..install(None, r"C:\Games\Folder") };
        assert_eq!(of(None, Some(&record), Some(&local), cache).thumbnail, url("thumb"), "no square until the scan made it");
        let square = media::thumbnail(cache, &local.art, Squares::Make);
        let facts = of(None, Some(&record), Some(&local), cache);
        assert_eq!((facts.hero, facts.spare), (url("hero"), url("cover")), "the launcher's hero, the record's next");
        assert_eq!(facts.thumbnail, square.map(Image::File));
        let gone = Install { art: Art { cover: Some(Image::File(cache.join("gone.jpg"))), ..local.art.clone() }, ..local.clone() };
        assert_eq!(of(None, Some(&record), Some(&gone), cache).thumbnail, url("thumb"), "a cover gone: the record's");
        assert_eq!(of(None, None, Some(&gone), cache).thumbnail, url("icon"), "then the launcher's icon");
    }

    #[test]
    fn an_icon_file_shows_only_as_its_square_which_leads_the_records_thumbnail() {
        let temp = tempfile::tempdir().unwrap();
        let cache = temp.path();
        let icon = cache.join("icon.png");
        image::RgbaImage::new(8, 8).save_with_format(&icon, image::ImageFormat::Png).unwrap();
        let mut record = crate::library::tests::record("wand:1", "t", "steam:1", None);
        record.thumbnail = Some("thumb".into());
        let art = Art { icon: Some(Image::File(icon)), ..Art::default() };
        let local = Install { art, ..install(None, r"C:\Games\Folder") };
        assert_eq!(of(None, None, Some(&local), cache).thumbnail, None, "a file icon is never drawn raw");
        assert_eq!(of(None, Some(&record), Some(&local), cache).thumbnail, url("thumb"));
        let square = media::thumbnail(cache, &local.art, Squares::Make).map(Image::File);
        assert!(square.is_some());
        assert_eq!(of(None, Some(&record), Some(&local), cache).thumbnail, square);
    }

    #[test]
    fn a_picture_the_server_lacks_gives_way_to_the_next() {
        let temp = tempfile::tempdir().unwrap();
        let cache = temp.path();
        fs::write(media::file(cache, "hero"), b"").unwrap();
        let local = Install { art: Art { hero: url("hero"), ..Art::default() }, ..install(None, r"C:\Games\Folder") };
        assert_eq!(of(Some(7), None, Some(&local), cache).hero, url(&launchers::steam_hero(7)));
    }

    #[test]
    fn the_spare_is_another_picture_and_a_cover_alone_still_makes_a_banner() {
        let steam = launchers::steam_hero(7);
        let same = Install { art: Art { hero: url(&steam), cover: url("cover"), ..Art::default() }, ..install(None, r"C:\G") };
        let facts = of(Some(7), None, Some(&same), Path::new(CACHE));
        assert_eq!((facts.hero, facts.spare), (url(&steam), url("cover")), "the title's Steam hero is the same picture");
        let cover_only = Install { art: Art { cover: url("cover"), ..Art::default() }, ..install(None, r"C:\G") };
        assert_eq!(of(None, None, Some(&cover_only), Path::new(CACHE)).hero, url("cover"));
    }

    #[test]
    fn without_a_record_the_launchers_name_then_the_folders_shows() {
        let name = |label, location| of(None, None, Some(&install(label, location)), Path::new(CACHE)).name;
        assert_eq!(name(Some("Red Dead"), r"C:\Games\RDR2"), "Red Dead");
        assert_eq!(name(Some(" "), r"C:\Games\RDR2\"), "RDR2");
        assert_eq!(of(None, None, Some(&install(None, r"C:\")), Path::new(CACHE)), Facts::default());
    }
}
