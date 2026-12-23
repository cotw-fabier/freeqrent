//! freeQRent's C ABI (SPEC §10.2): the `freeqrent-doc` boundary as plain C
//! functions, for Dart, Go and any other FFI host. The header is
//! `include/freeqrent.h`.
//!
//! Every call has the same shape: it writes one string to `*out` and
//! returns [`FREEQRENT_OK`] (`*out` is the result) or [`FREEQRENT_ERROR`]
//! (`*out` is the error as JSON, `{"code","message","detail"}`). When
//! `out_len` isn't NULL it gets the string's length in bytes, not counting
//! the terminating NUL. Strings are UTF-8, and every string the library
//! returns is freed with [`freeqrent_free`]. Only a NULL `out` returns
//! [`FREEQRENT_INVALID`], with nothing written.
//!
//! [`freeqrent_svg_to_png`] is the one exception: what it writes is bytes,
//! freed with [`freeqrent_dealloc`].
//!
//! The functions are pure and safe to call from any thread at once.

use std::ffi::{CStr, CString, c_char};
use std::panic::{AssertUnwindSafe, catch_unwind};

use freeqrent_doc::{DocError, Payload};

/// The call worked; `*out` holds the result.
pub const FREEQRENT_OK: i32 = 0;
/// The call failed; `*out` holds the error as JSON.
pub const FREEQRENT_ERROR: i32 = 1;
/// `out` was NULL; nothing was written.
pub const FREEQRENT_INVALID: i32 = 2;

/// A payload of UTF-8 text.
pub const FREEQRENT_TEXT: i32 = 0;
/// A payload of raw bytes.
pub const FREEQRENT_BYTES: i32 = 1;

/// Hands `text` to the caller as a C string.
///
/// # Safety
/// `out` is non-null and writable; `out_len` is null or writable.
unsafe fn give(text: String, out: *mut *mut c_char, out_len: *mut usize) {
    // SVG drops NULs and JSON escapes them, so this only fails on a bug;
    // the error has no NUL either.
    let c = CString::new(text).unwrap_or_else(|_| {
        CString::new(internal("a result held a NUL byte").to_json()).expect("no NUL")
    });
    let len = c.as_bytes().len();
    // SAFETY: the caller promised `out` is writable and `out_len` null or
    // writable.
    unsafe {
        *out = c.into_raw();
        if !out_len.is_null() {
            *out_len = len;
        }
    }
}

fn internal(reason: &str) -> DocError {
    let mut e = DocError::invalid_argument(reason);
    e.code = "internal";
    e
}

/// Runs `f`, catching panics, and hands its result or error out.
///
/// # Safety
/// `out` is null or writable; `out_len` is null or writable.
unsafe fn deliver(
    out: *mut *mut c_char,
    out_len: *mut usize,
    f: impl FnOnce() -> Result<String, DocError>,
) -> i32 {
    if out.is_null() {
        return FREEQRENT_INVALID;
    }
    let (code, text) = match catch_unwind(AssertUnwindSafe(f)) {
        Ok(Ok(text)) => (FREEQRENT_OK, text),
        Ok(Err(e)) => (FREEQRENT_ERROR, e.to_json()),
        Err(_) => (FREEQRENT_ERROR, internal("the library panicked").to_json()),
    };
    // SAFETY: `out` is non-null, and the caller promised both are writable.
    unsafe { give(text, out, out_len) };
    code
}

/// The bytes at `ptr`, or empty for a NULL pointer with length 0.
///
/// # Safety
/// `ptr` is null, or valid for reads of `len` bytes for the call.
unsafe fn bytes<'a>(ptr: *const u8, len: usize, what: &str) -> Result<&'a [u8], DocError> {
    if ptr.is_null() {
        return if len == 0 {
            Ok(&[])
        } else {
            Err(DocError::invalid_argument(format!("{what} is NULL")))
        };
    }
    // SAFETY: the caller promised `ptr` is valid for `len` bytes.
    Ok(unsafe { std::slice::from_raw_parts(ptr, len) })
}

/// A NUL-terminated UTF-8 string, or `default` for NULL.
///
/// # Safety
/// `ptr` is null or a valid NUL-terminated string for the call.
unsafe fn text<'a>(ptr: *const c_char, default: &'a str, what: &str) -> Result<&'a str, DocError> {
    if ptr.is_null() {
        return Ok(default);
    }
    // SAFETY: the caller promised a NUL-terminated string.
    let c = unsafe { CStr::from_ptr(ptr) };
    c.to_str()
        .map_err(|_| DocError::invalid_argument(format!("{what} isn't UTF-8")))
}

/// # Safety
/// As for [`bytes`].
unsafe fn payload<'a>(ptr: *const u8, len: usize, kind: i32) -> Result<Payload<'a>, DocError> {
    // SAFETY: passed through from the caller's promise.
    let raw = unsafe { bytes(ptr, len, "payload") }?;
    match kind {
        FREEQRENT_TEXT => std::str::from_utf8(raw)
            .map(Payload::Text)
            .map_err(|_| DocError::invalid_argument("the text payload isn't UTF-8")),
        FREEQRENT_BYTES => Ok(Payload::Bytes(raw)),
        _ => Err(DocError::invalid_argument(format!(
            "payload kind {kind}; expected FREEQRENT_TEXT (0) or FREEQRENT_BYTES (1)"
        ))),
    }
}

type PayloadFn = fn(Payload<'_>, &str) -> Result<String, DocError>;

/// # Safety
/// As for the public payload functions.
unsafe fn with_payload(
    f: PayloadFn,
    data: *const u8,
    len: usize,
    kind: i32,
    style_json: *const c_char,
    out: *mut *mut c_char,
    out_len: *mut usize,
) -> i32 {
    // SAFETY: the caller's promises about every pointer pass through.
    unsafe {
        deliver(out, out_len, || {
            f(
                payload(data, len, kind)?,
                text(style_json, "{}", "the style")?,
            )
        })
    }
}

/// Renders `payload` (`len` bytes of `kind` [`FREEQRENT_TEXT`] or
/// [`FREEQRENT_BYTES`]) with the Style document `style_json` (NULL means
/// `{}`): the SVG, or why the style can't be drawn.
///
/// # Safety
/// `data` is NULL with `len` 0, or valid for reads of `len` bytes;
/// `style_json` is NULL or a NUL-terminated string; `out` is NULL or
/// writable; `out_len` is NULL or writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn freeqrent_render(
    data: *const u8,
    len: usize,
    kind: i32,
    style_json: *const c_char,
    out: *mut *mut c_char,
    out_len: *mut usize,
) -> i32 {
    // SAFETY: as documented above.
    unsafe {
        with_payload(
            freeqrent_doc::render,
            data,
            len,
            kind,
            style_json,
            out,
            out_len,
        )
    }
}

/// The intro stopped at `t_ms`, as a still SVG with no animation (the
/// finished code for a style without an intro).
///
/// # Safety
/// As for [`freeqrent_render`].
#[unsafe(no_mangle)]
pub unsafe extern "C" fn freeqrent_render_frame(
    data: *const u8,
    len: usize,
    kind: i32,
    style_json: *const c_char,
    t_ms: u32,
    out: *mut *mut c_char,
    out_len: *mut usize,
) -> i32 {
    // SAFETY: the caller's promises about every pointer pass through.
    unsafe {
        deliver(out, out_len, || {
            freeqrent_doc::render_frame(
                payload(data, len, kind)?,
                text(style_json, "{}", "the style")?,
                t_ms,
            )
        })
    }
}

/// The scan report for `payload` and `style_json`, as JSON. A style
/// [`freeqrent_render`] would refuse still gets a report, with `ok` false.
///
/// # Safety
/// As for [`freeqrent_render`].
#[unsafe(no_mangle)]
pub unsafe extern "C" fn freeqrent_check(
    data: *const u8,
    len: usize,
    kind: i32,
    style_json: *const c_char,
    out: *mut *mut c_char,
    out_len: *mut usize,
) -> i32 {
    // SAFETY: as documented above.
    unsafe {
        with_payload(
            freeqrent_doc::check,
            data,
            len,
            kind,
            style_json,
            out,
            out_len,
        )
    }
}

/// The animation plan for `payload` and `style_json`, as JSON (SPEC §8.5).
///
/// # Safety
/// As for [`freeqrent_render`].
#[unsafe(no_mangle)]
pub unsafe extern "C" fn freeqrent_plan(
    data: *const u8,
    len: usize,
    kind: i32,
    style_json: *const c_char,
    out: *mut *mut c_char,
    out_len: *mut usize,
) -> i32 {
    // SAFETY: as documented above.
    unsafe {
        with_payload(
            freeqrent_doc::plan,
            data,
            len,
            kind,
            style_json,
            out,
            out_len,
        )
    }
}

/// A palette from `width` × `height` RGBA pixels (`rgba_len` bytes, row by
/// row), with options `opts_json` (NULL means none), as JSON.
///
/// # Safety
/// `rgba` is NULL with `rgba_len` 0, or valid for reads of `rgba_len`
/// bytes; `opts_json` is NULL or a NUL-terminated string; `out` is NULL or
/// writable; `out_len` is NULL or writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn freeqrent_palette_from_image(
    rgba: *const u8,
    rgba_len: usize,
    width: u32,
    height: u32,
    opts_json: *const c_char,
    out: *mut *mut c_char,
    out_len: *mut usize,
) -> i32 {
    // SAFETY: as documented above.
    unsafe {
        deliver(out, out_len, || {
            freeqrent_doc::palette_from_image(
                bytes(rgba, rgba_len, "rgba")?,
                width,
                height,
                text(opts_json, "", "the options")?,
            )
        })
    }
}

/// A palette from a style sheet's colors, as JSON.
///
/// # Safety
/// `css` and `opts_json` are NULL or NUL-terminated strings (a NULL `css`
/// is empty); `out` is NULL or writable; `out_len` is NULL or writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn freeqrent_palette_from_css(
    css: *const c_char,
    opts_json: *const c_char,
    out: *mut *mut c_char,
    out_len: *mut usize,
) -> i32 {
    // SAFETY: as documented above.
    unsafe {
        deliver(out, out_len, || {
            freeqrent_doc::palette_from_css(
                text(css, "", "the style sheet")?,
                text(opts_json, "", "the options")?,
            )
        })
    }
}

/// A palette from a page's colors, as JSON.
///
/// # Safety
/// As for [`freeqrent_palette_from_css`].
#[unsafe(no_mangle)]
pub unsafe extern "C" fn freeqrent_palette_from_html(
    html: *const c_char,
    opts_json: *const c_char,
    out: *mut *mut c_char,
    out_len: *mut usize,
) -> i32 {
    // SAFETY: as documented above.
    unsafe {
        deliver(out, out_len, || {
            freeqrent_doc::palette_from_html(
                text(html, "", "the page")?,
                text(opts_json, "", "the options")?,
            )
        })
    }
}

/// Draws the SVG `svg` (`svg_len` bytes of UTF-8) as a PNG `width` pixels
/// wide, its height following the SVG's proportions (SPEC §2.1). Text is
/// drawn with the `font_count` TrueType or OpenType files laid end to end in
/// `fonts`, `font_lens[i]` bytes each; text in any other family is drawn in
/// the first of them. Nothing else is read: no system fonts, no files, no
/// network.
///
/// `*out` is `*out_len` bytes, the PNG or the error's JSON, and isn't
/// NUL-terminated. Free it with [`freeqrent_dealloc`]`(*out, *out_len)`,
/// not `freeqrent_free`.
///
/// A library built without the `raster` feature has this function too, and
/// it always answers with the error `raster_unavailable`.
///
/// # Safety
/// `svg` is NULL with `svg_len` 0, or valid for reads of `svg_len` bytes;
/// `font_lens` is NULL with `font_count` 0, or valid for reads of
/// `font_count` lengths; `fonts` is NULL when they add up to 0, or valid for
/// reads of their sum; `out` and `out_len` are each NULL or writable. A NULL
/// `out` or `out_len` returns [`FREEQRENT_INVALID`].
#[unsafe(no_mangle)]
pub unsafe extern "C" fn freeqrent_svg_to_png(
    svg: *const u8,
    svg_len: usize,
    width: u32,
    fonts: *const u8,
    font_lens: *const usize,
    font_count: usize,
    out: *mut *mut u8,
    out_len: *mut usize,
) -> i32 {
    if out.is_null() || out_len.is_null() {
        return FREEQRENT_INVALID;
    }
    let drawn = catch_unwind(AssertUnwindSafe(|| {
        // SAFETY: the caller's promises about the inputs pass through.
        let (svg, fonts) = unsafe {
            (
                bytes(svg, svg_len, "the SVG")?,
                font_files(fonts, font_lens, font_count)?,
            )
        };
        let svg = std::str::from_utf8(svg)
            .map_err(|_| DocError::invalid_argument("the SVG isn't UTF-8"))?;
        svg_to_png(svg, width, &fonts)
    }))
    .unwrap_or_else(|_| Err(internal("the library panicked")));
    let (code, result) = match drawn {
        Ok(png) => (FREEQRENT_OK, png),
        Err(e) => (FREEQRENT_ERROR, e.to_json().into_bytes()),
    };
    let result = result.into_boxed_slice();
    // SAFETY: both pointers are non-null, and the caller promised they're
    // writable.
    unsafe {
        *out_len = result.len();
        *out = Box::into_raw(result).cast();
    }
    code
}

/// The files laid end to end at `ptr`.
///
/// # Safety
/// As for the fonts of [`freeqrent_svg_to_png`].
unsafe fn font_files<'a>(
    ptr: *const u8,
    lens: *const usize,
    count: usize,
) -> Result<Vec<&'a [u8]>, DocError> {
    if count == 0 {
        return Ok(Vec::new());
    }
    if lens.is_null() {
        return Err(DocError::invalid_argument("font_lens is NULL"));
    }
    // SAFETY: the caller promised `count` readable lengths.
    let lens = unsafe { std::slice::from_raw_parts(lens, count) };
    let total = lens
        .iter()
        .try_fold(0usize, |sum, len| sum.checked_add(*len))
        .ok_or_else(|| DocError::invalid_argument("font_lens add up to too much"))?;
    // SAFETY: the caller promised `fonts` is valid for their sum.
    let mut rest = unsafe { bytes(ptr, total, "fonts") }?;
    Ok(lens
        .iter()
        .map(|len| {
            let (file, after) = rest.split_at(*len);
            rest = after;
            file
        })
        .collect())
}

#[cfg(feature = "raster")]
fn svg_to_png(svg: &str, width: u32, fonts: &[&[u8]]) -> Result<Vec<u8>, DocError> {
    use freeqrent_raster::{Options, RasterError, to_png};
    let options = Options {
        fonts,
        ..Options::new(width)
    };
    to_png(svg, &options).map_err(|e| {
        let detail = match &e {
            RasterError::TooLarge { limit, max } => {
                format!(r#"{{"limit":"{limit}","max":{max}}}"#)
            }
            RasterError::InvalidFont(index) => format!(r#"{{"index":{index}}}"#),
            _ => "{}".to_string(),
        };
        DocError {
            code: e.code(),
            message: e.to_string(),
            detail,
        }
    })
}

#[cfg(not(feature = "raster"))]
fn svg_to_png(_: &str, _: u32, _: &[&[u8]]) -> Result<Vec<u8>, DocError> {
    let mut e = DocError::invalid_argument("this build has no PNG export (feature `raster`)");
    e.code = "raster_unavailable";
    Err(e)
}

/// The preset names as a JSON array.
///
/// # Safety
/// `out` is NULL or writable; `out_len` is NULL or writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn freeqrent_presets(out: *mut *mut c_char, out_len: *mut usize) -> i32 {
    // SAFETY: as documented above.
    unsafe { deliver(out, out_len, || Ok(freeqrent_doc::presets())) }
}

/// The library version, e.g. `"1.0.0"`: a static string, not to be freed.
#[unsafe(no_mangle)]
pub extern "C" fn freeqrent_version() -> *const c_char {
    concat!(env!("CARGO_PKG_VERSION"), "\0").as_ptr().cast()
}

/// `len` bytes of zeroed memory for a host that can't allocate in this
/// library's memory itself (a WebAssembly host passing a payload in), or
/// NULL when `len` is 0. Free it with [`freeqrent_dealloc`].
#[unsafe(no_mangle)]
pub extern "C" fn freeqrent_alloc(len: usize) -> *mut u8 {
    if len == 0 {
        return std::ptr::null_mut();
    }
    Box::into_raw(vec![0u8; len].into_boxed_slice()).cast()
}

/// Frees memory from [`freeqrent_alloc`]. NULL is ignored.
///
/// # Safety
/// `ptr` is NULL or came from `freeqrent_alloc(len)` with this `len`, not
/// yet freed.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn freeqrent_dealloc(ptr: *mut u8, len: usize) {
    if !ptr.is_null() {
        // SAFETY: the caller promised it's a boxed slice of `len` bytes
        // from `freeqrent_alloc`.
        drop(unsafe { Box::from_raw(std::ptr::slice_from_raw_parts_mut(ptr, len)) });
    }
}

/// Frees a string this library returned. NULL is ignored.
///
/// # Safety
/// `s` is NULL or a string from this library, not yet freed.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn freeqrent_free(s: *mut c_char) {
    if !s.is_null() {
        // SAFETY: the caller promised `s` came from `CString::into_raw` here.
        drop(unsafe { CString::from_raw(s) });
    }
}
