use std::{cell::OnceCell, rc::Rc, sync::Arc};

use blocking::unblock;
use client::map::world::Style;
use gpui_kit::{App, RenderImage, Task, Window};
use image::{Frame, RgbaImage};
use model::{
    Stand,
    styles::{Art, Uniforms},
};
use smallvec::SmallVec;

use super::{Blank, Detail, Emblem, GroupIcon, HashMap, Head, Images, Key, Shade, Template, WorldMarker, composed, svg};
use crate::{settings::Settings, ui::art::drop_images};

struct Batch {
    poses: SmallVec<[Stand; 8]>,
    values: Uniforms,
    job: Job<Vec<Arc<RenderImage>>>,
}

#[derive(Default)]
pub(super) struct Sprites {
    art: Option<Arc<Art>>,
    /// None of what could not be drawn.
    jobs: HashMap<Key, Job<Option<Arc<RenderImage>>>>,
    bodies: Option<Batch>,
    /// Shown until the batch is drawn.
    last: Vec<Arc<RenderImage>>,
    preview: bool,
}

struct Job<T> {
    _task: Task<()>,
    ready: Rc<OnceCell<T>>,
}

impl<'a> GroupIcon<'a> {
    pub(super) fn parts(self) -> (Head, Emblem<'a>) {
        match self {
            Self::Glyph(at, glyph) => (Head::Glyph(at), Emblem::Glyph(&glyph.path)),
            Self::Picture(face, _) => (Head::Picture(face.clone()), Emblem::Picture),
            Self::Pending | Self::Default => (Head::Default, Emblem::Default),
        }
    }
}

impl Images {
    /// Releases what the last generation drew and this one draws otherwise, with its unfinished jobs.
    pub fn pin_art(&mut self, art: Option<&Arc<Art>>, preview: bool) -> Vec<Arc<RenderImage>> {
        if self.custom.art.as_ref().map(Arc::as_ptr) == art.map(Arc::as_ptr) {
            return Vec::new();
        }
        let old = std::mem::replace(&mut self.custom.art, art.cloned());
        let both = || old.as_ref().zip(art);
        let code = |art: &Art| art.body.as_ref().map(|(code, _)| code.key);
        let mut retired = Vec::new();
        if both().is_none_or(|(old, art)| old.marks != art.marks) {
            retired.extend(self.custom.drop_marks());
        }
        if both().is_none_or(|(old, art)| code(old) != code(art)) {
            retired.extend(self.custom.drop_bodies());
        }
        self.custom.preview = preview;
        retired
    }

    /// Only the open page holds the readbacks. One offscreen pass serves all its examples.
    pub fn sample_bodies(&mut self, settings: &Settings, poses: impl Iterator<Item = Stand>, window: &mut Window, cx: &App) {
        let Some(&(ref code, values)) = self.custom.art.as_ref().and_then(|a| a.body.as_ref()) else { return };
        let poses: SmallVec<[_; 8]> = poses.collect();
        let asked = self.custom.bodies.as_ref().filter(|batch| batch.poses == poses && batch.values == values);
        let drawn = match asked {
            Some(batch) if batch.job.ready.get().is_none() => return,
            Some(_) => return drop_images(self.custom.last.drain(..), window),
            None => self.custom.bodies.as_ref().and_then(|batch| batch.job.ready.get()),
        };
        let draw = settings.pin_samples(code.clone(), values, poses.to_vec());
        if let Some(drawn) = drawn.cloned() {
            drop_images(std::mem::replace(&mut self.custom.last, drawn), window);
        }
        let ready = Rc::new(OnceCell::new());
        let out = ready.clone();
        let task = cx.spawn(async move |cx| {
            let Some(raw) = draw.await else { return };
            let images = raw
                .pixels
                .into_iter()
                .map(|pixels| {
                    let rgba = RgbaImage::from_raw(raw.side, raw.side, pixels).unwrap();
                    Arc::new(RenderImage::new([Frame::new(rgba)]))
                })
                .collect();
            let _ = out.set(images);
            cx.refresh();
        });
        self.custom.bodies = Some(Batch { poses, values, job: Job { _task: task, ready } });
    }

    pub fn sample(&self, stand: Stand) -> Option<Arc<RenderImage>> {
        let Batch { poses, job, .. } = self.custom.bodies.as_ref()?;
        job.ready.get().unwrap_or(&self.custom.last).get(poses.iter().position(|s| *s == stand)?).cloned()
    }

    /// Some sprites are still being drawn.
    pub fn waiting(&self) -> bool {
        self.custom.jobs.values().any(|job| job.ready.get().is_none())
    }

    pub fn custom_body(&self) -> bool {
        self.custom.art.as_ref().is_some_and(|a| a.body.is_some())
    }

    pub fn head(&self, style: Style, detail: Detail) -> [f32; 2] {
        self.template(WorldMarker::Pin(style, detail)).head()
    }

    pub(super) fn template(&self, world: WorldMarker) -> Template<'_> {
        self.custom.template(world).unwrap_or_else(|| *Template::of(world))
    }
}

impl Sprites {
    fn template(&self, world: WorldMarker) -> Option<Template<'_>> {
        let WorldMarker::Pin(_, detail) = world else { return None };
        let at = match detail {
            Detail::Dot => return None,
            Detail::Small | Detail::Full => 0,
            Detail::Tracked => 1,
            Detail::Aimed => 2,
        };
        Some(Template::custom(self.art.as_ref()?.marks[at].as_ref()?, detail))
    }

    pub(super) fn sprite(&mut self, blank: Blank, icon: GroupIcon, cx: &App) -> Option<Arc<RenderImage>> {
        let template = self.template(blank.world?)?;
        let (head, emblem) = icon.parts();
        let key = Key::Marker(blank, head);
        if let Some(job) = self.jobs.get(&key) {
            return job.ready.get().cloned().flatten();
        }
        let scale = f64::from(f32::from_bits(blank.scale));
        let (width, height) = template.size();
        let svg = template.draw(blank.marker, emblem);
        let picture = match icon {
            GroupIcon::Picture(_, image) => Some((image.clone(), template.icon()?)),
            _ => None,
        };
        let (renderer, preview) = (cx.svg_renderer(), self.preview);
        let ready = Rc::new(OnceCell::new());
        let out = ready.clone();
        let task = cx.spawn(async move |cx| {
            let image = unblock(move || {
                let sprite = svg::raster(&svg, (width * scale).round() as u32, (height * scale).round() as u32, &renderer)?;
                let Some((picture, within)) = picture else { return Some(sprite) };
                let shade = if blank.marker.found { Shade::Gray } else { Shade::Plain };
                Some(composed(sprite, &picture, within, scale, shade))
            })
            .await;
            let _ = out.set(image);
            if preview {
                cx.refresh();
            }
        });
        self.jobs.insert(key, Job { _task: task, ready });
        None
    }

    fn drop_bodies(&mut self) -> Vec<Arc<RenderImage>> {
        let mut drawn = self.bodies.take().and_then(|batch| batch.job.ready.get().cloned()).unwrap_or_default();
        drawn.append(&mut self.last);
        drawn
    }

    fn drop_marks(&mut self) -> impl Iterator<Item = Arc<RenderImage>> {
        self.jobs.drain().filter_map(|(_, job)| job.ready.get().cloned().flatten())
    }

    pub(super) fn clear(&mut self) -> Vec<Arc<RenderImage>> {
        self.art = None;
        let mut retired = self.drop_bodies();
        retired.extend(self.drop_marks());
        retired
    }
}

#[cfg(test)]
mod tests {
    use model::styles::Mark;

    use super::*;

    #[test]
    fn custom_geometry_is_role_specific_and_leaves_dots_and_missing_roles_alone() {
        let mark = Mark { view: [-13., -40., 32., 40.], icon: [-2., -25., 4.], svg: "<path/>".into() };
        let art = Arc::new(Art { marks: [None, Some(mark), None], body: None });
        let mut images = Images::default();
        let head = |images: &Images| [Detail::Full, Detail::Tracked, Detail::Aimed, Detail::Dot].map(|d| images.head(Style::Round, d));
        let native = head(&images);
        images.pin_art(Some(&art), false);
        assert_eq!(head(&images), [native[0], [2., 23.], native[2], native[3]]);
        images.pin_art(None, false);
        assert_eq!(head(&images), native);
    }
}
