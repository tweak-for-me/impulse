//! A game's page to open in a store the user does not have it from.

use model::StoreId;

use crate::{
    registry::{self, CLASSES_ROOT, View},
    stores::{BATTLENET, STORES, Store, ea, epic, gog, rockstar, steam, ubisoft, xbox},
};

/// The store apps' page routes; any other app link is refused: the links come from a remote catalog.
const APP_PAGES: [(&str, &Store); 5] = [
    ("steam://store/", &steam::STORE),
    ("com.epicgames.launcher://store/", &epic::STORE),
    (gog::PAGE, &gog::STORE),
    (xbox::PAGE, &xbox::STORE),
    ("msxbox://game/", &xbox::STORE),
];

/// The stores' web hosts: a page elsewhere would show under a store's name.
const WEB_STORES: [(&str, &Store); 13] = [
    ("store.steampowered.com", &steam::STORE),
    ("www.epicgames.com", &epic::STORE),
    ("store.epicgames.com", &epic::STORE),
    ("www.gog.com", &gog::STORE),
    ("www.microsoft.com", &xbox::STORE),
    ("apps.microsoft.com", &xbox::STORE),
    ("www.xbox.com", &xbox::STORE),
    ("store.ubi.com", &ubisoft::STORE),
    ("store.ubisoft.com", &ubisoft::STORE),
    ("www.origin.com", &ea::STORE),
    ("www.ea.com", &ea::STORE),
    ("store.rockstargames.com", &rockstar::STORE),
    ("shop.battle.net", &BATTLENET),
];

/// The launcher's name and the URI of the game's page in it, for the stores that have one.
pub fn page(store_id: &StoreId) -> Option<(&'static str, String)> {
    let id = store_id.id();
    Some(match store_id.store() {
        "steam" => ("Steam", steam::page(store_id.steam_app()?)),
        "gog" => ("GOG Galaxy", gog::page(id)?),
        "uwp" => ("Microsoft Store", xbox::page(id)?),
        _ => return None,
    })
}

/// How well a link leads to the game, the best last.
#[derive(Clone, Copy, PartialEq, PartialOrd)]
enum Page {
    Search,
    Web,
    App,
}

/// One page of the game `name` per store of `uris`: its app's when Windows has the app (blocking: the registry), else
/// its web page.
pub fn store_links<'a>(name: &str, uris: impl IntoIterator<Item = &'a str>) -> Vec<(&'static Store, String)> {
    links(name, uris, handled)
}

fn classify(uri: &str, handled: &impl Fn(&str) -> bool) -> Option<(&'static Store, Page)> {
    // A quote or a space would reach the app's command line.
    if !uri.bytes().all(|b| b.is_ascii_graphic() && !br#""<>\^`{|}"#.contains(&b)) {
        return None;
    }
    if let Some((_, store)) = APP_PAGES.iter().find(|(page, _)| uri.starts_with(page)) {
        if uri.split_once("://").is_some_and(|(scheme, _)| handled(scheme)) {
            return Some((store, Page::App));
        }
        // The catalog has no web page of GOG's games.
        return uri.starts_with(gog::PAGE).then_some((store, Page::Search));
    }
    let rest = uri.strip_prefix("https://")?;
    let host = rest.split('/').next().unwrap_or_default();
    WEB_STORES.iter().find(|(known, _)| known.eq_ignore_ascii_case(host)).map(|(_, store)| (*store, Page::Web))
}

fn links<'a>(name: &str, uris: impl IntoIterator<Item = &'a str>, handled: impl Fn(&str) -> bool) -> Vec<(&'static Store, String)> {
    let mut best: [Option<(Page, &str)>; STORES.len()] = Default::default();
    for uri in uris {
        let Some((store, page)) = classify(uri, &handled) else { continue };
        let Some(at) = STORES.iter().position(|known| *known == store) else { continue };
        if best[at].as_ref().is_none_or(|(kept, _)| *kept < page) {
            best[at] = Some((page, uri));
        }
    }
    let link = |(page, uri): (Page, &str)| if page == Page::Search { gog::search(name) } else { uri.to_owned() };
    STORES.into_iter().zip(best).filter_map(|(store, best)| Some((store, link(best?)))).collect()
}

/// Windows opens links of `scheme` with an app.
fn handled(scheme: &str) -> bool {
    registry::open(CLASSES_ROOT, scheme, View::Wow64).is_some_and(|key| key.get_string("URL Protocol").is_ok())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn named(uris: &[&'static str], handled: impl Fn(&str) -> bool) -> Vec<(&'static str, String)> {
        links("Baldur's Gate 3", uris.iter().copied(), handled).into_iter().map(|(store, link)| (store.name, link)).collect()
    }

    fn link(store: &'static str, uri: &str) -> (&'static str, String) {
        (store, uri.to_owned())
    }

    #[test]
    fn the_store_app_opens_its_page_when_windows_has_it_else_the_web() {
        let steam = ["steam://store/1", "https://store.steampowered.com/app/1"];
        assert_eq!(named(&steam, |scheme| scheme == "steam"), [link("STEAM", "steam://store/1")]);
        assert_eq!(named(&steam, |_| false), [link("STEAM", "https://store.steampowered.com/app/1")]);
        assert_eq!(named(&["https://Store.SteamPowered.com/app/1"], |_| false), [link("STEAM", "https://Store.SteamPowered.com/app/1")]);
    }

    #[test]
    fn gog_without_galaxy_is_searched_by_name_unless_a_web_page_is_known() {
        let galaxy = "goggalaxy://openGameView/2";
        assert_eq!(named(&[galaxy], |_| true), [link("GOG", galaxy)]);
        assert_eq!(named(&[galaxy], |_| false), [link("GOG", "https://www.gog.com/en/games?query=Baldur%27s%20Gate%203")]);
        assert_eq!(named(&[galaxy, "https://www.gog.com/game/x"], |_| false), [link("GOG", "https://www.gog.com/game/x")]);
    }

    #[test]
    fn a_link_of_another_kind_or_with_a_quote_never_passes() {
        let odd = [
            "steam://run/1",
            "ms-msdt:/id",
            "file:///c:/x.exe",
            "https://store.steampowered.com/\"x",
            "http://store.steampowered.com/app/1",
            "https://store.steampowered.com.example/app/1",
            "https://elsewhere.example/app/1",
        ];
        assert!(named(&odd, |_| true).is_empty());
    }

    #[test]
    fn each_store_has_one_page_in_their_own_order() {
        let mixed =
            ["https://www.gog.com/game/x", "https://store.steampowered.com/app/1", "steam://store/1", "https://www.gog.com/en/game/x"];
        assert_eq!(
            named(&mixed, |scheme| scheme == "steam"),
            [link("STEAM", "steam://store/1"), link("GOG", "https://www.gog.com/game/x")]
        );
    }

    #[test]
    fn pages_only_for_plain_ids_of_known_launchers() {
        let page = |id: &str| page(&StoreId::parse(id).unwrap());
        assert_eq!(page("steam:1203620").unwrap().1, "steam://nav/games/details/1203620");
        assert_eq!(page("uwp:Game.Name_8wekyb3d8bbwe").unwrap().0, "Microsoft Store");
        for id in ["steam:", "steam:12&x", "gog:1 2", "uwp:a/b", "epic:Fortnite"] {
            assert!(page(id).is_none(), "{id}");
        }
    }
}
