# Roadmap

Ideas for future waves that **haven't landed in `SPEC.md` yet**. When an idea is taken up, it moves into the spec (and out of this file) as part of a wave. Milestones that are already planned live in `SPEC.md` §12, and finished work lives in `docs/waves/LOG.md`.

Each item says where it came from, so we remember why it's here.

## Output formats

- **PNG export, the rest** (W20261223113000 built `freeqrent-raster`, the C ABI and Dart; SPEC §2.1): npm, Python and Go; a CLI flag (`-o code.png`); a fuzz target for `to_png`; reporting characters no supplied font has.
- **Lottie export** from `AnimationPlan`. Deferred 2026-10-25.
- **Android VectorDrawable / AnimatedVectorDrawable** export. Deferred 2026-10-25.
- **SMIL fallback** for animation, for environments that ignore CSS animation in SVG (SPEC §8.4).

## Encoding

- **Micro QR:** the small symbol format (M1–M4). Stretch goal from SPEC §3.1.
- **Structured Append:** one payload split across up to 16 symbols. Deferred because phone camera support is poor.
- **rMQR (rectangular Micro QR):** the strip format from the ISO 18004:2024 extension, for long thin placements.

## Layouts

- **Multi-code layouts:** several redundant mini codes in a row or grid for wide or curved surfaces (the original reading of feature 7, deferred in favor of art mode).

## Styles and motion

- **Extended intro presets:** `Bloom`, `Rain`, `Spiral`, `Ink`, `Glitch`, `Typeset` (SPEC §8.3, extended set).
- **Extra module glyphs:** `Diamond`, `Star`, `Plus`, … (SPEC §7.1). The design-system cards wanted diamonds (art deco), triangles (Bauhaus, playful geometric), hexagons (web3) and plus signs (retro pixels) (W20261026204201).
- **Design-system follow-ups** (W20261026224505): M7.5 built the borders, shadows, data colors, gradient backgrounds, glow, emboss, sketch, textures and captions the design cards asked for. Still open: extra glyphs (above), a soft blurred card shadow (clay, glass), mesh gradients with several centers (aurora), captions in a font the SVG carries (it names generic families only), a left-aligned or top caption, and scan-sheet cards for the M7.5 options, which have bench measurements only.
- **More finder shapes, once they verify:** a `Circle` ring (ZXing missed ~1/200 clean renders from v15 up), a `Diamond` eye (fails ZXing's diagonal cross-check), a `Dashed` ring (failed clean v40 renders). Measured 2026-10-25 (W20261025214510). A design that keeps the diagonal profile might rescue the diamond.
- **Custom shapes, next steps** (W20261031121341 built `Glyph`: one picture per part, SVG or PNG/GIF/WebP): glyph sets that know their neighbors (a connector piece per touching side, so custom modules can merge like Rounded); finder glyphs turned toward the code's center, as `Leaf` is, for asymmetric art; glyphs on pictures (refused today, `glyph_on_picture`), which needs its own measurement; a coverage estimate for SVG glyphs (does the picture fill the module's center?) so `check` could warn about hollow shapes before verify does; a glyph for alignment patterns, if one ever verifies. The CLI and the document refuse a built-in shape and a file for the same part, since the document holds one; a document form for "this built-in under that glyph" would lift that.
- **Even smaller dots:** a dot is now one arc, 27 bytes (W20261026163931), and v40 Dots is still ~410 KB. A zero-length stroke with round caps would take ~6 bytes, but palette shifts animate fills, and `AnimationPlan` players fill the geometry; both would need a stroke property first (as halftone strokes do, above). Compact arc flags (`01` with no separator) would save two more bytes, but some path parsers misread them.
- **Re-themable gradient stops** through custom properties (SPEC §6.2).
- **Richer logo CSS:** the sanitizer folds only `.class` rules into attributes; element and descendant selectors, and `pattern` fills, are dropped (W20261025223145).
- **Steering logo-covered modules:** like art mode's free bits (SPEC §7.8), choose data so modules under the plate are light, which would let a backdrop-plated logo count only dark-covered codewords and grow larger (W20261025223145).
- **`Morph` transition:** cross-fade between two shape styles of the same code (SPEC §8.3).
- **Draw-on finder rings for `LockOn`:** a stroke-dashoffset draw-on needs stroke or mask geometry that covers each ring shape exactly; LockOn scales its rings instead (W20261025234738).
- **Intro plus palette shift together:** today `Intro::palette_from` is its own intro with no entrance (W20261025235601).
- **Shimmer clipped to the frame:** the band crosses the whole square canvas, including the corners outside a round frame (W20261025235601).
- **Palette shifts on picture codes:** a picture's sub-cells are strokes, which fill tracks don't reach, so they take the new palette at once (W20261026092854). A stroke property in plans would let them fade.
- **Timing hidden on the picture:** the planned `Hidden-on-image` timing style. Picture codes keep timing whole (SPEC §7.7 rule 2); drawing it into sub-cells needs its own measurement (W20261026092854).
- **Smaller color halftones:** color ink at v20 is 140–270 KB with 6 colors per band, over the mono 150 KB target. Fewer colors, or merging runs across colors with similar lightness, would cut it (W20261026092854).
- **More logo frames:** a double hairline and a dashed "ticket" ring were in the options list but not built (W20261026102223). Both are strokes, like Ring.
- **More logo motion:** a `Spin` intro (the frame turns 90° → 0 as it lands); `Heartbeat` (two quick shrink-pulses every 6 s) and `Sync` (the logo pulses with `FinderPulse`) idles; a hover lift on `Trigger::Hover`; Draw for filled frames (beads appearing in order round the ring) (W20261026102223).
- **True 3D logo turns:** `LogoFlip` fakes an X-axis turn with a vertical scale; a `rotateX` with perspective (a Y-axis turn too) would need CSS 3D transforms in SVG, which renderers handle unevenly, and a plan property every player can reproduce (W20261026105648).
- **Spin and flip intervals:** both run every 8 s; an option for the interval (and for flipping to a back face, such as a second logo) (W20261026105648).
- **Turning square frames:** `LogoTurn` needs a round frame because a turning square leaves the plate. Quarter turns that rest between steps, or a frame inset far enough to clear the plate's corners as it turns, would allow it (W20261026102223).
- **Animated gradient tokens:** palette shifts swap gradients at once; re-themable stops (above) would let them fade (W20261025235601).

## Palettes

- **`--palette-from-url`:** the CLI fetching a page itself, behind an opt-in feature with a small HTTP client. Dropped from M4 to keep TLS out of the CLI's tree; `curl -s URL | freeqrent … --palette-from-html -` does the same (W20261026074436).
- **Linked style sheets:** `from_html` reads inline `<style>` only; a caller could pass `<link rel=stylesheet>` targets back in (W20261026074436).
- **Dark-scheme palettes:** `from_css`/`from_html` skip `@media (prefers-color-scheme: dark)` rules even with `allow_inverted`; reading a light site's dark scheme would give it a dark palette of its own (W20261026141235).
- **Accents from small areas:** a wallpaper's yellow eyes or a single bright sun are too small a share to become an accent, so muted pictures give no `finder.eye` or `logo.frame`; a saliency or chroma-weighted pick could find them (W20261026114047).

## Size

- **A smaller WASM build:** 165 KB gzipped against a 200 KB budget (W20261026180849). Still to try: hash the logo's numbers for the ID prefix by their bits, not their `Debug` text, which links float formatting (about 5 KB gzipped; it changes the prefixes of logo codes); `wasm-opt -Oz` in the M8 build; and `opt-level = "z"` (150 KB).

## Scannability

- **Pending: WeChat and ZXing app scans.** The scan sheet (S01–S69) is recorded for iOS Camera and Google Lens (W20261026164853); its WeChat and ZXing app columns are empty until someone has those apps (W20261026171229). Regenerate the sheet at the release being checked, scan, and add the results to the log and SPEC §9.
- **Scattered logo misses at M and Q:** with the largest logos ECC H now has its own budget (45%, W20261026171519), but the same probe found ZXing missing the degraded render on 2 of 16 codes at M v24 at every budget from 45% to 60% (logos 0.21–0.26 wide), and 3 of 176 at Q v14–24 with no pattern in the budget. Every miss was "no code found", not a failed decode, on the bar's one noisy render, so it may be that render's luck: a second noise seed, or a softer degraded render, would tell.
- **More sizes in the bar:** halftone logos over an alignment pattern passed the bar's 4, 6 and 10 px and missed rqrr at 7 or 12 (W20261026151955). The rule that fixed them came from a 4–14 px sweep, which the picture tests now run; an odd size such as 7 px in `RENDERS` would catch the next gap of this kind everywhere, for about a third more verify time.
- **Contrast in luma, too:** the contrast floor and warning are OKLab lightness differences, but scanners threshold luma. Saturated light colors sit lower in luma than in OKLab L: `terminal`'s first green, #3cff7a on #07100a (ΔL 0.72, no warning), lost v1 codes on the degraded render, while #7dffa8 (ΔL 0.70) passed (W20261026174357). A luma check beside the OKLab one, or a warning when the two disagree, would catch the next case. A second case (W20261026204201): an inverted vermillion finder eye, #ff8a5c on #0a0a0a (ΔL 0.61, luma difference 0.62, no warning), missed ZXing on the degraded render for every payload tried, as eye or as a whole code; #ff9a70 (ΔL 0.64, luma 0.66) passed, and the same color as the ring passed too. The eye is the weak spot, so a stricter floor for `finder.eye` alone is another option.
- **Frameless codes over their declared background:** with `Frame::None` the host page shows through, and contrast is judged against `bg`, but the verify bench rasterizes over white, so an inverted frameless code can't be verified (the preset matrix skips that case, W20261026174357). Rasterizing over `bg` would cover it.
- **Art mode tuned for capture:** the defaults (standard grid, clarity 0) favor the picture and scan slowly on phones; the docs say how to set art mode up for fast scans (SPEC §7.8, W20261026170720). Still open, without changing the defaults: a `Clarity::Auto` that picks the least clarity passing a harsh bar, or the harsh bar as a stricter `verify` level, and a phone check of clarity 0.5–0.6 on the standard grid (scan sheet cards).
- **Glass protect mask** (W20261119133827-0, deferred by decision 8): `Halftone::protect(Rgba8Image)`, a grey mask laid out like the picture, white = no glass. Spike findings: a fully protected module is a coin flip (its neighbors are bare photo too, so it reads whatever the photo reads; 45–80% misread), so a white region costs error correction like a logo, 2–9% of v14's modules within budget; steering priority barely helps (1–5% fewer misreads); damage is predicted per module against a 5 × 5-module local threshold with a 0.10 OKLab-L margin (prediction ≥ actual in 454 of 456 cases); a budget of 0.60 of correctable codewords (0.45 at H) passed every case predicted ≤ 0.8; grey masks cost camera decodes the accounting doesn't see (grey 0.5: 6 → 2–3 in 10). Design kept in the notes: predicted damage, auto-shrink from the mask's edges, `ProtectOverBudget` as a readability error (SPEC §9 check levels). Those numbers came from the first (pane) look and need re-measuring on the baked glass.
- **rqrr's misses on glass** (W20261119133827): ZXing reads every measured glass code, but rqrr loses some from v5 up, at single sizes (6 or 10 px/module) and on single pictures (gradient, face, rings), hence `GlassNeedsZxing` above v4. In the spike rqrr found no grid in a whole canvas at one size but decoded a crop of the same pixels, and the reverse at another, so it looks like framing sensitivity; nothing tried there (solid function patterns, square finder cells, wider halo, rim off, finer bake) cured it. Understanding it could raise `GLASS_FULL_BAR_VERSION`.
- **Glass on real photographs, browsers and phones** (W20261119133827): every glass number is from synthetic pictures rendered by resvg (SPEC §7.9). Real photos (texture, noise, JPEG sources), Chrome, Safari and Firefox drawing the two images, and phone cameras are unchecked; the scan sheet should get glass cards. The plate's 0.92 floor came from noise seeds on the degraded render; a camera-like bar in `verify` would test it harder.
- **More of the liquid look in vector glass** (W20261119133827-0, -8). Vector glass (`GlassRender::Vector`, SPEC §7.9) now draws the lenses as traced paths with stepped sRGB veils, a referenced-and-blurred frost and rim strokes. What remains, each needing filters a filter-less renderer would skip: refraction through `feDisplacementMap` (a displacement map from the lens outlines' blurred alpha), `feSpecularLighting` rims and an inner shade, the waist between merged lenses (blur-then-threshold), a feathered edge, and texture kept the way baked keeps it, by an additive shift (`feComponentTransfer` with slope 1 and an intercept per level, on clipped copies of the photo) instead of veils, which scale the photo's contrast down (detail kept 0.09–0.15 against baked's 0.45–0.50); that one would make scanning depend on the filter. Also smaller vector glass: the rim repeats the first level's path data, and the nested levels repeat the lower ones' (4 levels ≈ 2.5× the outline bytes). Browsers', AndroidSVG's and phones' handling of the frost (`<use>` of an `<image>` through `feGaussianBlur`) is unmeasured.
- **A smaller baked layer** (W20261119133827): the glass PNG is 0.3–1.0 byte per pixel of its box (0.44–1.6 MB at v14, 16 px/module), about the photo's own size. Options: only the lenses' bounding rows, a palette or lower-bit-depth layer where the glass is flat (function plates), a lower default resolution if the bar holds, or JPEG/WebP for the opaque parts with an alpha mask.
- **Motion inside the glass** (W20261119133827-3): intros move the photo and the baked glass whole. Per-module motion (a stagger across the lenses, LockOn's finders on their own, `FinderPulse`) needs the glass baked in parts: finders, timing and alignment as their own images, or the data lenses in tiles like a picture's, at the cost of seams and size. `Shimmer` over glass needs a contrast check on the baked layer (its read colors aren't tokens) and a measurement; both idles are refused (`GlassUnsupported`) until then. A plan's glass PNG makes plan JSON as large as the SVG; a boundary function returning the PNG alone, or plan JSON that points at the SVG's image, would let a player skip the base64.
- **Glow and emboss over baked glass** (W20261123231733): both are refused there (SPEC §7.9). Emboss's shadows of the baked layer's alpha cost the rings 11–14 of 40 noise seeds at v7 at every depth, so it would need a different shape over glass (shadows of the lenses only, or of the dark lenses' alpha, not the plate's); glow costs about one read in 1400 over seeds but fails the single-seed bar at dusk v11 from strength 0.05, so lifting it needs either a margin in the glass (the plate or targets) under a glow, or a decision that the seed bench, not the single seed, is the bar there. Textures over glass are still refused and unmeasured.
- **Glass without a source file** (W20261119133827): with the PNG encoder in the core, glass could embed the pixels as PNG when no `Halftone::source` is given, at several times a JPEG's size. Today that's `GlassNeedsSource`.

## Bindings

- **Native Node build via `napi-rs`**, if WASM performance isn't enough (SPEC §10.2).
- **Swift, Kotlin, and C# packages** over the C ABI.

## Glass, after W20261124091813

- **Vector refraction:** bevel, index and dome are baked only. `feDisplacementMap` from a generated normal map could bend the referenced photo in vector glass; unmeasured in browsers and AndroidSVG.
- **Custom shapes (glyphs) on glass:** still `GlyphOnPicture`. PNG glyphs could give coverage from their alpha and SVG glyphs from the sanitized file's paths (the rasterizer reads absolute and smooth path forms already).
- **Vector data colors per token:** vector glass tints dark data veils with `fg` only; `fg.2`–`fg.4` would need a veil per token and level.
- **The readability estimate in the report:** `GlassLowReadability` carries `share`, `margin` and `finder` only when it fires; a `ScanReport` field would let a UI show a meter for every glass code (an output change for every glass report).
- **Texture and the estimate:** the estimate reads data modules and finders; texture's effect on the plate isn't in it (texture 1 held the bar on every picture measured).

