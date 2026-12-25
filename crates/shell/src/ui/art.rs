//! GPUI's side of the media cache (`client::media`): the registry as a global, the http client `img(url)` loads
//! through, and pictures decoded within bounds.

use std::{io::Cursor, path::PathBuf, sync::Arc};

use anyhow::{Result, bail};
use futures::future::BoxFuture;
use gpui_kit::{
    App, Global, ImageSource, RenderImage, Window,
    http_client::{AsyncBody, HttpClient, Request, Response, StatusCode, Url, http::HeaderValue},
};
use image::{DynamicImage, Frame, ImageFormat, ImageReader, Limits};

use client::{Registry, media};
use model::Image;

/// The registry for the fetches that run off the UI thread: read it on the UI thread, move the `Arc` into the closure.
pub struct Router(Arc<Registry>);

impl Global for Router {}

impl Router {
    pub fn set(registry: Arc<Registry>, cx: &mut App) {
        cx.set_global(Self(registry));
    }

    pub fn registry(cx: &App) -> Arc<Registry> {
        cx.global::<Self>().0.clone()
    }
}

/// Lets `img(url)` load art through the disk cache and the native CDN client; a source's URL goes to the registry.
pub struct CdnClient {
    pub cache: PathBuf,
    pub registry: Arc<Registry>,
}

impl HttpClient for CdnClient {
    fn user_agent(&self) -> Option<&HeaderValue> {
        None
    }

    fn proxy(&self) -> Option<&Url> {
        None
    }

    fn send(&self, req: Request<AsyncBody>) -> BoxFuture<'static, anyhow::Result<Response<AsyncBody>>> {
        let url = req.uri().to_string();
        let (cache, registry) = (self.cache.clone(), self.registry.clone());
        Box::pin(async move {
            let found = blocking::unblock(move || media::picture(&cache, &url, &registry)).await?;
            // One the server lacks is a 404, which `img` takes as an answer, not an error.
            Ok(match found {
                Some(bytes) => Response::new(AsyncBody::from_bytes(bytes.into())),
                None => Response::builder().status(StatusCode::NOT_FOUND).body(AsyncBody::empty())?,
            })
        })
    }
}

/// What `img` draws of `image`: a file goes as a path, since a Windows path also parses as a URI.
pub fn source(image: Image) -> ImageSource {
    match image {
        Image::Url(url) => url.into(),
        Image::File(path) => path.into(),
    }
}

/// Lets go of `images` in the window's atlas.
pub fn drop_images(images: impl IntoIterator<Item = Arc<RenderImage>>, window: &mut Window) {
    for image in images {
        let _ = window.drop_image(image);
    }
}

/// A WebP, PNG or JPEG, told by its first bytes, at most `side` texels across: a few compressed bytes can
/// claim a picture too large to hold.
pub fn picture(bytes: &[u8], side: u32) -> Result<DynamicImage> {
    let format = image::guess_format(bytes)?;
    if !matches!(format, ImageFormat::WebP | ImageFormat::Png | ImageFormat::Jpeg) {
        bail!("not a picture: {format:?}");
    }
    let mut reader = ImageReader::with_format(Cursor::new(bytes), format);
    let mut limits = Limits::default();
    (limits.max_image_width, limits.max_image_height) = (Some(side), Some(side));
    reader.limits(limits);
    Ok(reader.decode()?)
}

/// `picture` at most `across` texels wide and tall, as GPUI draws it; blocking.
pub fn small(bytes: &[u8], across: u32) -> Result<Arc<RenderImage>> {
    const LARGEST: u32 = 16384;
    let mut small = picture(bytes, LARGEST)?.thumbnail(across, across).into_rgba8();
    for texel in small.pixels_mut() {
        texel.0.swap(0, 2);
    }
    Ok(Arc::new(RenderImage::new([Frame::new(small)])))
}
