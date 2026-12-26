//! The stage follows only the open game, not the highlighted search result or a hovered row.

use std::{
    path::{Path, PathBuf},
    rc::Rc,
    sync::Arc,
};

use client::{
    Registry,
    library::{Game, GameId, Support},
    media::{self, Media},
    storage::Paths,
};
use gpui_kit::{Context, Entity, IntoElement, ObjectFit, SharedString, Window, div, image_cache, img, prelude::*, retain_all};
use image::DynamicImage;
use model::Image;
use tweak_ui::{Artwork, Stage};

use super::{Page, owners::Owners};
use crate::{
    library::{Library, LibraryEvent},
    ui::art,
};

pub(super) struct Backdrop {
    stage: Entity<Stage>,
    cache: PathBuf,
    current: Option<Arc<Banner>>,
}

#[derive(PartialEq)]
struct Banner {
    game: GameId,
    hero: Image,
    spare: Option<Image>,
    grayscale: bool,
}

impl Banner {
    fn of(game: &Game) -> Option<Self> {
        Some(Self {
            game: game.id.clone(),
            hero: game.hero.clone()?,
            spare: game.spare.clone(),
            grayscale: game.support == Support::NoTrainer,
        })
    }

    fn load(&self, cache: &Path, registry: &Registry) -> Option<DynamicImage> {
        let picture = |image: &Image| {
            let bytes = match image {
                Image::File(path) => media::local_picture(path)?,
                Image::Url(url) => media::picture(cache, url, registry).ok()??,
            };
            art::picture(&bytes, 8192).ok()
        };
        let image = picture(&self.hero).or_else(|| self.spare.as_ref().and_then(picture))?;
        Some(if self.grayscale { image.grayscale() } else { image })
    }

    fn loader(self: Arc<Self>, cache: PathBuf, registry: Arc<Registry>) -> Artwork {
        Rc::new(move || {
            let (banner, cache, registry) = (self.clone(), cache.clone(), registry.clone());
            Box::pin(blocking::unblock(move || banner.load(&cache, &registry)))
        })
    }
}

pub(super) fn header(game: &Game) -> Option<impl IntoElement + use<>> {
    let Banner { game, hero, spare, grayscale } = Banner::of(game)?;
    let draw = move |image| img(art::source(image)).size_full().object_fit(ObjectFit::Cover).grayscale(grayscale);
    // A cache per game: `img`'s global one keeps every banner decoded until quit.
    let cache = image_cache(retain_all(SharedString::from(game.to_string()))).size_full();
    Some(cache.child(draw(hero).with_fallback(move || match &spare {
        Some(image) => draw(image.clone()).into_any_element(),
        None => div().into_any_element(),
    })))
}

impl Backdrop {
    pub(super) fn new(paths: &Paths, library: &Entity<Library>, window: &mut Window, cx: &mut Context<Page>) -> Self {
        cx.observe_in(library, window, |page, _, window, cx| page.refresh_artwork(window, cx)).detach();
        cx.subscribe_in(library, window, |page, library, event: &LibraryEvent, window, cx| {
            if matches!(event, LibraryEvent::Opened)
                && let Some(banner) = &page.artwork.current
                && Some(&banner.game) == library.read(cx).open_id()
            {
                page.stage().update(cx, |stage, cx| stage.retry_artwork(window, cx));
            }
        })
        .detach();
        Self { stage: cx.new(|cx| Stage::new(window, cx)), cache: Media::Pictures.dir(paths), current: None }
    }
}

impl Page {
    pub fn stage(&self) -> &Entity<Stage> {
        &self.artwork.stage
    }

    pub(super) fn refresh_artwork(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        cx.notify();
        let Owners { first_run, library, .. } = &self.owners;
        let next = if first_run.read(cx).is_up() { None } else { library.read(cx).opened().and_then(|game| Banner::of(game)) };
        let art = &mut self.artwork;
        if art.current.as_deref() == next.as_ref() {
            return;
        }
        art.current = next.map(Arc::new);
        let load = art.current.clone().map(|banner| banner.loader(art.cache.clone(), art::Router::registry(cx)));
        art.stage.update(cx, |stage, cx| stage.set_artwork(load, window, cx));
    }
}

#[cfg(test)]
mod tests {
    use std::fs;

    use super::*;

    #[test]
    fn broken_banner_uses_the_cached_spare_and_respects_grayscale() {
        let temp = tempfile::tempdir().unwrap();
        let cache = temp.path();
        let url = "https://example.invalid/art.png";
        let cover = media::file(cache, url);
        image::RgbImage::from_pixel(2, 1, image::Rgb([250, 40, 10])).save_with_format(&cover, image::ImageFormat::Png).unwrap();
        let path = cache.join("bad.jpg");
        fs::write(&path, b"broken").unwrap();
        let mut banner =
            Banner { game: GameId::exe(&path), hero: Image::File(path), spare: Some(Image::Url(url.into())), grayscale: false };
        let registry = Registry::default();
        assert_eq!(banner.load(cache, &registry).unwrap().to_rgb8().get_pixel(0, 0).0, [250, 40, 10]);
        banner.grayscale = true;
        let [r, g, b] = banner.load(cache, &registry).unwrap().to_rgb8().get_pixel(0, 0).0;
        assert_eq!((r, g), (g, b));
        banner.spare = None;
        assert!(banner.load(cache, &registry).is_none());
    }
}
