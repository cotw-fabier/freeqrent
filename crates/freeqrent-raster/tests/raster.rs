//! What [`to_png`] draws, and everything it refuses.

use freeqrent::{Ecc, QrCode, RasterFormat, Rgba8Image, Style};
use freeqrent_raster::{Limits, Options, RasterError, to_image, to_png};
use freeqrent_verify::{Decoder, Gray, decode};

const INTER: &[u8] = include_bytes!("fonts/Inter-SemiBold.subset.ttf");
const URL: &str = "https://example.com/raster";

fn svg(body: &str) -> String {
    format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" xmlns:xlink="http://www.w3.org/1999/xlink" viewBox="0 0 100 50">{body}</svg>"#
    )
}

fn pixel(image: &Rgba8Image, x: u32, y: u32) -> [u8; 4] {
    let at = ((y * image.width() + x) * 4) as usize;
    image.data()[at..at + 4].try_into().unwrap()
}

/// Pixels with any ink.
fn inked(image: &Rgba8Image) -> usize {
    image
        .data()
        .as_chunks::<4>()
        .0
        .iter()
        .filter(|p| p[3] > 0)
        .count()
}

fn with_inter(width: u32) -> Options<'static> {
    Options {
        fonts: &[INTER],
        ..Options::new(width)
    }
}

#[test]
fn a_code_keeps_its_payload_and_its_transparency() {
    let qr = QrCode::encode(URL, Ecc::Q).unwrap();
    let code = Style::new().render(&qr).unwrap();
    let units = 100.0;
    let label = format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {units} {units}"><g transform="translate(10 10)">{}</g></svg>"#,
        code.replacen("<svg ", r#"<svg width="80" height="80" "#, 1)
    );
    let image = to_image(&label, &Options::new(500)).unwrap();
    assert_eq!((image.width(), image.height()), (500, 500));
    assert_eq!(pixel(&image, 5, 5), [0; 4], "outside the code");

    let over_white = |c: u8, a: u8| (u32::from(c) * u32::from(a) / 255 + 255 - u32::from(a)) as u8;
    let gray = Gray {
        width: 500,
        height: 500,
        pixels: image
            .data()
            .as_chunks::<4>()
            .0
            .iter()
            .map(|p| over_white(p[1], p[3]))
            .collect(),
    };
    assert_eq!(decode(&gray, Decoder::Zxing).unwrap(), [URL]);
}

#[test]
fn the_png_decodes_to_the_pixels_and_is_deterministic() {
    let doc = svg(
        r##"<rect x="10" y="10" width="30" height="30" rx="9" fill="#1a4dba" fill-opacity=".5"/>"##,
    );
    let image = to_image(&doc, &Options::new(200)).unwrap();
    let file = to_png(&doc, &Options::new(200)).unwrap();
    assert_eq!(file, to_png(&doc, &Options::new(200)).unwrap());
    let mut reader = png::Decoder::new(std::io::Cursor::new(&file))
        .read_info()
        .unwrap();
    let mut pixels = vec![0; reader.output_buffer_size().unwrap()];
    let info = reader.next_frame(&mut pixels).unwrap();
    assert_eq!((info.width, info.height), (200, 100));
    assert_eq!(&pixels[..info.buffer_size()], image.data());
    // Straight, not premultiplied, alpha.
    let [r, g, b, a] = pixel(&image, 50, 50);
    assert!(r.abs_diff(0x1a) < 3 && g.abs_diff(0x4d) < 3 && b.abs_diff(0xba) < 3);
    assert!(a.abs_diff(128) < 2);
}

#[test]
fn text_needs_a_supplied_font() {
    let doc = svg(
        r#"<text x="5" y="30" font-family="Inter" font-weight="600" font-size="20">Drill</text>"#,
    );
    assert_eq!(inked(&to_image(&doc, &Options::new(200)).unwrap()), 0);
    let inter = to_image(&doc, &with_inter(200)).unwrap();
    assert!(inked(&inter) > 500);
    // A family nobody supplied, or none at all, is drawn in the first font.
    for other in [r#"font-family="Papyrus, cursive" "#, ""] {
        let doc = doc.replace(r#"font-family="Inter" "#, other);
        assert_eq!(to_image(&doc, &with_inter(200)).unwrap(), inter);
    }
}

#[test]
fn a_bad_font_is_named() {
    let options = Options {
        fonts: &[INTER, b"not a font"],
        ..Options::new(200)
    };
    assert_eq!(to_png(&svg(""), &options), Err(RasterError::InvalidFont(1)));
}

#[test]
fn nothing_outside_the_svg_is_read() {
    let dir = std::env::temp_dir().join("freeqrent-raster-test");
    std::fs::create_dir_all(&dir).unwrap();
    let file = dir.join("secret.png");
    let red = Rgba8Image::filled(4, 4, [255, 0, 0, 255]).unwrap();
    std::fs::write(&file, freeqrent::png::encode_rgba(&red)).unwrap();
    let nested = "data:image/svg+xml;utf8,%3Csvg xmlns='http://www.w3.org/2000/svg'/%3E";
    for link in [
        file.to_str().unwrap(),
        &format!("file://{}", file.display()),
        "https://example.com/a.png",
        "a.png",
        nested,
        "data:image/png;base64,AAAA",
    ] {
        for body in [
            format!(r#"<image width="100" height="50" xlink:href="{link}"/>"#),
            format!(r#"<image width="100" height="50" href="{link}"/>"#),
            format!(
                r#"<defs><filter id="f"><feImage xlink:href="{link}"/></filter></defs><rect width="100" height="50" filter="url(#f)"/>"#
            ),
        ] {
            assert_eq!(
                to_png(&svg(&body), &Options::new(100)),
                Err(RasterError::ExternalImage),
                "{body}"
            );
        }
    }
    let entity = format!(
        r#"<!DOCTYPE svg [<!ENTITY e SYSTEM "{}">]>{}"#,
        file.display(),
        svg("<text>&e;</text>")
    );
    assert!(matches!(
        to_png(&entity, &Options::new(100)),
        Err(RasterError::InvalidSvg(_))
    ));
}

#[test]
fn an_embedded_image_is_drawn_and_a_bomb_is_not() {
    let embedded = |file: Vec<u8>| {
        let logo = freeqrent::Logo::raster(file, RasterFormat::Png).unwrap();
        let qr = QrCode::builder()
            .ecc(Ecc::Q)
            .encode_text_for(URL, &Style::new().logo(logo.clone()))
            .unwrap();
        Style::new().logo(logo).render(&qr).unwrap()
    };
    let small = freeqrent::png::encode_rgba(&Rgba8Image::filled(4, 4, [255, 0, 0, 255]).unwrap());
    let drawn = to_image(&embedded(small.clone()), &Options::new(300)).unwrap();
    assert_eq!(pixel(&drawn, 150, 150), [255, 0, 0, 255]);

    // The same file claiming 60,000 pixels a side.
    let mut bomb = small;
    bomb[16..20].copy_from_slice(&60_000u32.to_be_bytes());
    bomb[20..24].copy_from_slice(&60_000u32.to_be_bytes());
    assert_eq!(
        code(to_png(&embedded(bomb), &Options::new(300))),
        "raster_too_large"
    );
}

fn code(result: Result<Vec<u8>, RasterError>) -> &'static str {
    result.expect_err("refused").code()
}

#[test]
fn limits_hold() {
    let options = |change: fn(&mut Limits)| {
        let mut options = with_inter(100);
        change(&mut options.limits);
        options
    };
    let doc = svg("<g><g/><g/></g>");
    for change in [
        (|l| l.svg_bytes = 20) as fn(&mut Limits),
        |l| l.font_bytes = 20,
        |l| l.nodes = 3,
        |l| l.pixels = 4_999,
    ] {
        assert_eq!(code(to_png(&doc, &options(change))), "raster_too_large");
    }
    assert!(to_png(&doc, &options(|l| l.pixels = 5_000)).is_ok());
    assert_eq!(code(to_png(&doc, &Options::new(0))), "invalid_svg");
    assert_eq!(
        code(to_png(&doc, &Options::new(u32::MAX))),
        "raster_too_large"
    );
    // A sliver whose height would be enormous.
    let tall = doc.replace("0 0 100 50", "0 0 1 100000000");
    assert_eq!(code(to_png(&tall, &Options::new(100))), "raster_too_large");
}

#[test]
fn hostile_documents_are_refused_or_drawn_in_bounds() {
    let nest = |n: usize, open: &str| {
        svg(&format!(
            r#"{}<rect width="9" height="9"/>{}"#,
            open.repeat(n),
            "</g>".repeat(n)
        ))
    };
    assert_eq!(
        code(to_png(&nest(17, r#"<g opacity=".9">"#), &Options::new(100))),
        "raster_too_large"
    );
    assert!(to_png(&nest(16, r#"<g opacity=".9">"#), &Options::new(100)).is_ok());
    // Deep, wide and self-referring documents: any answer but a crash.
    for doc in [
        nest(1_000, "<g>"),
        nest(100_000, "<g>"),
        svg(&format!(
            "<defs><g id=\"a0\"><rect width=\"1\" height=\"1\"/></g>{}</defs><use href=\"#a40\"/>",
            (1..=40)
                .map(|i| format!(
                    "<g id=\"a{i}\"><use href=\"#a{0}\"/><use href=\"#a{0}\"/></g>",
                    i - 1
                ))
                .collect::<String>()
        )),
        svg(r##"<g id="a"><use href="#a"/></g>"##),
        svg(
            r##"<pattern id="p" width="1" height="1"><rect fill="url(#p)" width="9" height="9"/></pattern><rect fill="url(#p)" width="9" height="9"/>"##,
        ),
        svg(r#"<rect width="1e38" height="1e38" stroke="red" stroke-width="1e38"/>"#),
        String::new(),
        "<svg".into(),
        "not xml".into(),
        "<html/>".into(),
    ] {
        let _ = to_png(&doc, &Options::new(100));
    }
}
