# freeqrent-raster

Draws [freeQRent](https://crates.io/crates/freeqrent) SVGs as PNG. It takes any SVG, so a code can be drawn on its own or inside a label, a card or a whole print sheet, with text in fonts you supply.

```rust,ignore
let inter = std::fs::read("Inter-SemiBold.ttf")?;
let png = freeqrent_raster::to_png(&svg, &freeqrent_raster::Options {
    width: 1749,
    fonts: &[&inter],
    limits: Default::default(),
})?;
```

- **Nothing outside the arguments is read:** no system fonts, no files, no network. An image that isn't an embedded PNG, JPEG, GIF or WebP is the error `external_image`, not a gap in the picture.
- **Fonts:** text whose `font-family` you didn't supply is drawn in the first font you did. A character no font has is drawn as that font's missing-glyph box, so check your text against the font first.
- **Limits**, checked before the memory they protect is allocated: 8 MiB of SVG, 32 MiB of fonts, 200,000 nodes, 40 megapixels out (and in any one embedded image) and 16 nested layers. There's no time limit: large blurs over a large picture are slow, so give untrusted SVGs a thread you can stop waiting for.
- What the SVG leaves empty is transparent. Pixels are drawn by [resvg](https://github.com/linebender/resvg) and written by the core's own PNG encoder.

The test font is a subset of [Inter](https://github.com/rsms/inter), under the SIL Open Font License (`tests/fonts/OFL.txt`). The crate is MIT licensed.
