//! PNG export (SPEC §2.1): an SVG in, a PNG out, drawn by resvg and written
//! by the core's own encoder. It takes any SVG, so a code can be drawn
//! inside a label or a sheet, with text in fonts the caller supplies.
//!
//! Nothing outside the arguments is read: no system fonts, no files, no
//! network. An image linked from anywhere but a `data:` URI is an error, not
//! a gap in the picture. The output is deterministic for the same input on
//! the same platform.
//!
//! ```
//! use freeqrent::{Ecc, QrCode, Style};
//!
//! let qr = QrCode::encode("https://example.com", Ecc::Q).unwrap();
//! let svg = Style::new().render(&qr).unwrap();
//! let png = freeqrent_raster::to_png(&svg, &freeqrent_raster::Options::new(600)).unwrap();
//! assert!(png.starts_with(b"\x89PNG"));
//! ```

use std::fmt;
use std::sync::{Arc, Mutex};

use freeqrent::Rgba8Image;
use resvg::usvg::{self, ImageHrefResolver, ImageKind, fontdb, roxmltree};
use resvg::{render, tiny_skia};

/// The most [`to_png`] accepts and draws.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Limits {
    /// Bytes of SVG text.
    pub svg_bytes: usize,
    /// Bytes of all fonts together.
    pub font_bytes: usize,
    /// XML nodes.
    pub nodes: u32,
    /// Pixels in the PNG, and in any one image inside the SVG (each costs
    /// four bytes while drawing).
    pub pixels: u64,
    /// Layers inside layers (groups with opacity, a filter, a mask or a clip
    /// path). Each one may hold a buffer the size of the picture.
    pub layers: u32,
}

impl Default for Limits {
    /// 8 MiB of SVG, 32 MiB of fonts, 200,000 nodes, 40 megapixels (160 MB)
    /// and 16 layers.
    fn default() -> Limits {
        Limits {
            svg_bytes: 8 << 20,
            font_bytes: 32 << 20,
            nodes: 200_000,
            pixels: 40_000_000,
            layers: 16,
        }
    }
}

/// How to draw.
#[derive(Clone, Copy, Debug)]
pub struct Options<'a> {
    /// The PNG's width in pixels. The height follows the SVG's proportions.
    pub width: u32,
    /// TrueType or OpenType files. Text whose `font-family` isn't here is
    /// drawn in the first one; without any, text is left out.
    pub fonts: &'a [&'a [u8]],
    /// The limits.
    pub limits: Limits,
}

impl Options<'_> {
    /// `width` pixels wide, no fonts, the default limits.
    pub fn new(width: u32) -> Options<'static> {
        Options {
            width,
            fonts: &[],
            limits: Limits::default(),
        }
    }
}

/// Why an SVG couldn't be drawn.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum RasterError {
    /// The text isn't an SVG that can be drawn.
    InvalidSvg(String),
    /// One of the [`Limits`] was passed.
    TooLarge {
        /// The field of [`Limits`].
        limit: &'static str,
        /// Its value.
        max: u64,
    },
    /// The font at this index isn't a TrueType or OpenType file.
    InvalidFont(usize),
    /// The SVG links an image that isn't a PNG, JPEG, GIF or WebP `data:`
    /// URI. Nothing was read.
    ExternalImage,
}

impl RasterError {
    /// A stable snake_case name, like the codes of SPEC §10.1.
    pub fn code(&self) -> &'static str {
        match self {
            RasterError::InvalidSvg(_) => "invalid_svg",
            RasterError::TooLarge { .. } => "raster_too_large",
            RasterError::InvalidFont(_) => "invalid_font",
            RasterError::ExternalImage => "external_image",
        }
    }
}

impl fmt::Display for RasterError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            RasterError::InvalidSvg(reason) => write!(f, "the SVG can't be drawn: {reason}"),
            RasterError::TooLarge { limit, max } => {
                write!(f, "the picture is over the limit of {max} for {limit}")
            }
            RasterError::InvalidFont(index) => {
                write!(f, "font {index} isn't a TrueType or OpenType file")
            }
            RasterError::ExternalImage => {
                f.write_str("the SVG links an image outside itself; embed it as a data: URI")
            }
        }
    }
}

impl std::error::Error for RasterError {}

/// Draws `svg` as an 8-bit RGBA PNG (RGB when nothing is transparent).
/// Whatever the SVG leaves empty is transparent.
pub fn to_png(svg: &str, options: &Options<'_>) -> Result<Vec<u8>, RasterError> {
    Ok(freeqrent::png::encode_rgba(&to_image(svg, options)?))
}

/// Draws `svg` as pixels.
pub fn to_image(svg: &str, options: &Options<'_>) -> Result<Rgba8Image, RasterError> {
    let limits = options.limits;
    within("svg_bytes", svg.len() as u64, limits.svg_bytes as u64)?;
    let font_bytes = options.fonts.iter().map(|f| f.len() as u64).sum();
    within("font_bytes", font_bytes, limits.font_bytes as u64)?;
    let fonts = load_fonts(options.fonts)?;
    // Parsing and drawing recurse with the document's depth, and a host's
    // own threads can have small stacks, so both run on one of ours.
    std::thread::scope(|scope| {
        std::thread::Builder::new()
            .name("freeqrent-raster".into())
            .stack_size(64 << 20)
            .spawn_scoped(scope, || draw(svg, options.width, fonts, limits))
            .map_err(|e| RasterError::InvalidSvg(format!("no thread to draw on ({e})")))?
            .join()
            .unwrap_or_else(|panic| std::panic::resume_unwind(panic))
    })
}

fn within(limit: &'static str, value: u64, max: u64) -> Result<(), RasterError> {
    if value > max {
        Err(RasterError::TooLarge { limit, max })
    } else {
        Ok(())
    }
}

fn load_fonts(files: &[&[u8]]) -> Result<fontdb::Database, RasterError> {
    let mut db = fontdb::Database::new();
    for (index, file) in files.iter().enumerate() {
        let before = db.len();
        db.load_font_data(file.to_vec());
        if db.len() == before {
            return Err(RasterError::InvalidFont(index));
        }
    }
    let first = db
        .faces()
        .next()
        .and_then(|face| face.families.first())
        .map(|(name, _)| name.clone());
    if let Some(name) = first {
        db.set_serif_family(&name);
        db.set_sans_serif_family(&name);
        db.set_cursive_family(&name);
        db.set_fantasy_family(&name);
        db.set_monospace_family(&name);
    }
    Ok(db)
}

fn draw(
    svg: &str,
    width: u32,
    fonts: fontdb::Database,
    limits: Limits,
) -> Result<Rgba8Image, RasterError> {
    let invalid = |e: &dyn fmt::Display| RasterError::InvalidSvg(e.to_string());
    let doc = roxmltree::Document::parse_with_options(
        svg,
        roxmltree::ParsingOptions {
            nodes_limit: limits.nodes,
            ..Default::default()
        },
    )
    .map_err(|e| match e {
        roxmltree::Error::NodesLimitReached => RasterError::TooLarge {
            limit: "nodes",
            max: limits.nodes.into(),
        },
        e => invalid(&e),
    })?;

    // Images are resolved while the tree is built, and usvg can only skip
    // one; the first refusal is kept here and returned below.
    let refused: Arc<Mutex<Option<RasterError>>> = Arc::default();
    let refuse = |slot: &Mutex<Option<RasterError>>, e: RasterError| {
        slot.lock()
            .unwrap_or_else(|p| p.into_inner())
            .get_or_insert(e);
    };
    let (data_refused, link_refused) = (refused.clone(), refused.clone());
    let family = fonts
        .faces()
        .next()
        .and_then(|face| face.families.first())
        .map_or_else(String::new, |(name, _)| name.clone());
    let options = usvg::Options {
        font_family: family,
        fontdb: Arc::new(fonts),
        image_href_resolver: ImageHrefResolver {
            resolve_data: Box::new(move |_, data, _| match image(data, limits.pixels) {
                Ok(kind) => Some(kind),
                Err(e) => {
                    refuse(&data_refused, e);
                    None
                }
            }),
            resolve_string: Box::new(move |_, _| {
                refuse(&link_refused, RasterError::ExternalImage);
                None
            }),
        },
        ..Default::default()
    };
    let tree = usvg::Tree::from_xmltree(&doc, &options).map_err(|e| invalid(&e))?;
    if let Some(e) = refused.lock().unwrap_or_else(|p| p.into_inner()).take() {
        return Err(e);
    }
    within("layers", layers(tree.root()).into(), limits.layers.into())?;

    let size = tree.size();
    let scale = width as f32 / size.width();
    let height = (f64::from(size.height()) * f64::from(scale))
        .round()
        .max(1.0);
    if height * f64::from(width) > limits.pixels as f64 {
        return Err(RasterError::TooLarge {
            limit: "pixels",
            max: limits.pixels,
        });
    }
    let mut pixmap = tiny_skia::Pixmap::new(width, height as u32)
        .ok_or_else(|| RasterError::InvalidSvg("the width is zero".into()))?;
    render(
        &tree,
        tiny_skia::Transform::from_scale(scale, scale),
        &mut pixmap.as_mut(),
    );
    let mut rgba = pixmap.take();
    for p in rgba.as_chunks_mut::<4>().0 {
        if !matches!(p[3], 0 | 255) {
            let alpha = u32::from(p[3]);
            for c in &mut p[..3] {
                *c = ((u32::from(*c) * 255 + alpha / 2) / alpha).min(255) as u8;
            }
        }
    }
    Rgba8Image::new(width, height as u32, rgba).map_err(|e| invalid(&e))
}

/// An embedded raster image by its signature, if it isn't too large to
/// decode. A nested SVG is refused: it would escape the node limit.
fn image(data: Arc<Vec<u8>>, max_pixels: u64) -> Result<ImageKind, RasterError> {
    let size = imagesize::blob_size(&data).map_err(|_| RasterError::ExternalImage)?;
    within("pixels", size.width as u64 * size.height as u64, max_pixels)?;
    match data.as_slice() {
        [0x89, b'P', b'N', b'G', ..] => Ok(ImageKind::PNG(data)),
        [0xff, 0xd8, 0xff, ..] => Ok(ImageKind::JPEG(data)),
        [b'G', b'I', b'F', b'8', ..] => Ok(ImageKind::GIF(data)),
        [b'R', b'I', b'F', b'F', ..] => Ok(ImageKind::WEBP(data)),
        _ => Err(RasterError::ExternalImage),
    }
}

/// How deep groups that need their own buffer are nested.
fn layers(group: &usvg::Group) -> u32 {
    let inner = group
        .children()
        .iter()
        .map(|node| {
            let mut most = match node {
                usvg::Node::Group(g) => layers(g),
                _ => 0,
            };
            node.subroots(|g| most = most.max(layers(g)));
            most
        })
        .max()
        .unwrap_or(0);
    inner + u32::from(group.should_isolate())
}
