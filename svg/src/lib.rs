//! The SVG renderer inside Tinta: resvg behind two C functions, declared in
//! include/svg_render.h.

mod fonts;

use std::borrow::Cow;
use std::ffi::{CStr, c_char};
use std::panic::{AssertUnwindSafe, catch_unwind};

use resvg::{tiny_skia, usvg};

/// The rows of an SVG drawn to premultiplied BGRA, top row first.
#[repr(C)]
pub struct TintaSvgImage {
    pixels: *mut u8,
    bytes: usize,
    pixel_width: u32,
    pixel_height: u32,
    /// The size the document gives itself, in CSS pixels
    width: f32,
    height: f32,
}

struct Drawn {
    pixmap: tiny_skia::Pixmap,
    width: f32,
    height: f32,
}

/// Parsing and drawing recurse once per nested element. Tinta's own thread
/// has a 1 MB stack, so a deeply nested file gets a thread with more.
const STACK_BYTES: usize = 32 * 1024 * 1024;

const SVG_NAMESPACE: &str = "http://www.w3.org/2000/svg";

/// resvg reads UTF-8 only; a UTF-16 file says so in its first two bytes.
fn decode(data: &[u8]) -> Option<Cow<'_, str>> {
    let utf16 = |unit: fn([u8; 2]) -> u16| {
        let units: Vec<u16> = data[2..].chunks_exact(2).map(|b| unit([b[0], b[1]])).collect();
        String::from_utf16(&units).ok().map(Cow::Owned)
    };
    match data {
        [0xff, 0xfe, ..] => utf16(u16::from_le_bytes),
        [0xfe, 0xff, ..] => utf16(u16::from_be_bytes),
        [0xef, 0xbb, 0xbf, rest @ ..] => std::str::from_utf8(rest).ok().map(Cow::Borrowed),
        _ => std::str::from_utf8(data).ok().map(Cow::Borrowed),
    }
}

/// Direct2D drew files that leave out the SVG namespace, so they still show.
fn with_namespace(text: &str) -> Option<String> {
    if text.contains(SVG_NAMESPACE) {
        return None;
    }
    let at = text.find("<svg")? + "<svg".len();
    Some(format!("{} xmlns=\"{SVG_NAMESPACE}\"{}", &text[..at], &text[at..]))
}

fn draw(data: &[u8], locale: &str, scale: f32, max_side: u32, max_pixels: u64) -> Option<Drawn> {
    let options = usvg::Options {
        languages: vec![locale.to_owned()],
        // The size CSS gives an image that names none
        default_size: usvg::Size::from_wh(300.0, 150.0)?,
        ..Default::default()
    };
    let fonts = fonts::Resolver::new(locale);
    let resolvers = usvg::Resolvers {
        image_href: usvg::ImageHrefResolver {
            resolve_data: usvg::ImageHrefResolver::default_data_resolver(),
            // Files an SVG names stay unopened, as in a browser: a path to
            // another computer's share would sign in to it
            resolve_string: Box::new(|_, _, _| None),
        },
        font: &fonts,
    };

    let text = decode(data)?;
    let tree = usvg::Tree::from_str(&text, &options, &resolvers)
        .ok()
        .or_else(|| usvg::Tree::from_str(&with_namespace(&text)?, &options, &resolvers).ok())?;

    let (width, height) = (tree.size().width(), tree.size().height());
    // A large drawing keeps its shape and loses resolution
    let scale = scale
        .min(max_side as f32 / width.max(height))
        .min((max_pixels as f64 / (width as f64 * height as f64)).sqrt() as f32);
    let side = |length: f32| ((length * scale).ceil() as u32).clamp(1, max_side);
    let mut pixmap = tiny_skia::Pixmap::new(side(width), side(height))?;
    resvg::render(&tree, tiny_skia::Transform::from_scale(scale, scale), &mut pixmap.as_mut());
    Some(Drawn { pixmap, width, height })
}

/// Draws an SVG file's bytes at `scale`, or smaller where a side would pass
/// `max_side` or the whole `max_pixels`. Answers false when it is not an SVG
/// resvg can read. The caller hands the pixels back to `tinta_svg_free`.
///
/// # Safety
/// `data` points to `length` bytes, `locale` to a C string and `out` to a
/// `TintaSvgImage` that may be written.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tinta_svg_draw(
    data: *const u8,
    length: usize,
    locale: *const c_char,
    scale: f32,
    max_side: u32,
    max_pixels: u64,
    out: *mut TintaSvgImage,
) -> bool {
    if data.is_null() || locale.is_null() || out.is_null() {
        return false;
    }
    let data = unsafe { std::slice::from_raw_parts(data, length) };
    let locale = unsafe { CStr::from_ptr(locale) }.to_str().unwrap_or("en");
    let drawn = catch_unwind(AssertUnwindSafe(|| {
        std::thread::scope(|scope| {
            std::thread::Builder::new()
                .stack_size(STACK_BYTES)
                .spawn_scoped(scope, || draw(data, locale, scale, max_side, max_pixels))
                .ok()?
                .join()
                .ok()?
        })
    }));
    let Ok(Some(drawn)) = drawn else { return false };

    let (pixel_width, pixel_height) = (drawn.pixmap.width(), drawn.pixmap.height());
    let mut pixels = drawn.pixmap.take();
    for pixel in pixels.chunks_exact_mut(4) {
        pixel.swap(0, 2); // RGBA to BGRA
    }
    let pixels = Box::leak(pixels.into_boxed_slice());
    unsafe {
        out.write(TintaSvgImage {
            pixels: pixels.as_mut_ptr(),
            bytes: pixels.len(),
            pixel_width,
            pixel_height,
            width: drawn.width,
            height: drawn.height,
        });
    }
    true
}

/// # Safety
/// `image` was filled by `tinta_svg_draw` and not freed before.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tinta_svg_free(image: *mut TintaSvgImage) {
    let Some(image) = (unsafe { image.as_mut() }) else { return };
    if !image.pixels.is_null() {
        let pixels = std::ptr::slice_from_raw_parts_mut(image.pixels, image.bytes);
        drop(unsafe { Box::from_raw(pixels) });
        image.pixels = std::ptr::null_mut();
        image.bytes = 0;
    }
}
