# Wave log

One short entry per W wave, newest first. The protocol is in `README.md`.

## 20261223113000 · 1.3 · PNG export

- Landed: `freeqrent-raster`, the optional crate on top of resvg the roadmap had planned since 2026-10-25 (SPEC §2.1): any SVG to PNG with the caller's fonts, written by the core's encoder. `freeqrent_svg_to_png` in the C ABI (feature `raster`, off by default; the symbol is always there and answers `raster_unavailable` without it) and `FreeQrent.svgToPng` in Dart (user define `png: true`).
- Decisions: errors instead of gaps for images outside the SVG, since the first user prints sheets; opt-in builds, since resvg with text shaping triples the library; bytes come back through `freeqrent_dealloc`, not a string.
- Dart dependencies: exact pins on `hooks` and `native_toolchain_rust` became ranges, tested at both ends, so the package resolves in a workspace whose other native packages are on `hooks` 1.x.
- Docs: the Dart README recommended `flutter_svg`, which drops nested `<svg>`: logos vanish and codes with custom shapes stop scanning.
- Checks: fmt, clippy, workspace tests with and without features, no_std, core deps, ffi smoke, deny, bindings generate and test. Conformance hashes unchanged.
- Follow-up: ROADMAP (npm, Python, Go, a CLI flag, a fuzz target).

## 20261124170545 · 1.3 · Glass: the slab, texture on the plate, sharp exports

- Landed: the dome is now one slab of glass over the whole code (Pixelux-Glass's lens curve, sin(t^¼·π/2), on a rounded square of the code and its halo) that squeezes the photo toward its rim, frostier there, with a thin light edge; the per-module pull it replaces moved under 1% of pixels. Texture is plate-only, its dips held within 0.12 of the plate; finder glass stays flat. Above texture 0.2, `GlassNeedsZxing`.
- Landed: sharp raster exports. `Glass::resolution` goes to 96 px per module (was 32); the layer bakes in 512-row bands, each band's shape field worked out over a 2-module margin, and the photo under the glass is held at up to 32 px per module. A 4096 px layer: about 380 MB and 10 s in WebAssembly (was about 2.6 GB). The rasterizer sums each row on its own and works each row's part of a line from its ends, so a band is exactly those rows of the whole: a test bakes shapes, the slab and texture whole and in bands and compares the PNG bytes.
- Measured: real photos with texture fail only rqrr (hence the warning); frost under 0.12 can lose windmill v3's degraded ZXing render, left as it was (noted, not limited).
- Checks: fmt, clippy, workspace tests, no_std, core deps, ffi smoke, deny, bindings generate and test. Conformance: only "glass texture and refraction" (new in 1.3.0) changed, with the slab and plate-only texture; every 1.2 hash unchanged.

## 20261124091813 · 1.2 · Check levels; glass from any shape, in your colours, with texture, refraction and opacity

- Landed (-P): `Style::checks(Checks::Strict | Lenient | Off)`, **lenient by default** (owner, 2026-11-24): every error is readability or hard where it is found; Lenient renders readability errors as `Warning::Unchecked(error)` (the glass limits keep their own warnings) and refuses hard ones, Strict refuses both (1.2's behaviour), Off refuses nothing, clamping ranges and leaving conflicts out. `scannable` false whenever an error renders; `allow_unscannable` deprecated. Measured ranges list hard bounds (`MEASURED`). `verify_style` and the verify suite check as Strict (`Guarantee::strict`). Document `checks`, CLI `--checks`; Python and Dart reports gain `scannable`.
- Landed (-1–-8): `raster.rs` fills the core's own path data into exact-area coverage; `glass/field.rs` turns it into signed distance (exact EDT). Baked glass for any non-square shape is cut from that geometry, vector glass from the same shapes; modules, finder and alignment shapes, dashed timing and data colors are no longer `GlassUnsupported`. `GlassColors::Palette` (hue from each module's token), `texture`, `bevel`, `ior`, `dome`, `opacity`. `RenderError::GlassLowReadability`, a composited estimate without baking.
- Measured: 7 pictures × v3/5/8 at M at each style's bar: every shape, finder shape and palette colours 21/21 on both renders, texture 1, bevel 0.45/ior 2 and dome 1 21/21; baked dots 0.85 and under lose the degraded disc, hence `GLASS_DOTS_MIN` 0.9 (a measured range). Opacity 0.9/0.7/0.5/0.3: 20/15/6/0 of 21 baked, 21/18/6/0 vector; the finder contrast crosses 0.58 near 0.95, and `GLASS_READABILITY` 0.305 (the safe targets' half-gap less the measured margin) sits under every default code's 0.325.
- Bugs the sweep caught: clipping finder shapes to their cells squared a rounded ring's hole (leaf 0/21 before); lens erosion shrank shapes that carry their own size; float-accumulated coverage of 0.99999 read as edge everywhere (the plate went translucent); vector veils lost their fill rule.
- Checks: fmt, clippy, workspace tests, no_std, core deps, ffi smoke, deny, bindings generate and test. Conformance 108 → 120 cases, **no existing hash changed** (every 1.2 glass output byte-identical). Version 1.3.0.
- Follow-up: ROADMAP (vector refraction, SVG glyphs on glass, vector data colors per token, a report field for the readability estimate).

## 20261123231733 · 1.2 · Effects on glass

- Landed: §7.5's effect on glass ink filters the glass, not the photo (`LayerRole::Photo` stays out of the `{prefix}-fx` group). Sketch on both renders; glow and emboss on vector glass. Over baked glass glow and emboss stay `GlassUnsupported`, with the options `"Effect::Glow on baked glass"` and `"Effect::Emboss on baked glass"`.
- Measured (7 pictures, v3/5/8/11/14 × M/Q on the bar; 40 noise seeds × v3/5/7/10/14 at M): vector glow 0.25, emboss 0.12, sketch 0.15 and baked sketch 0.15 pass 70/70 and match bare glass over seeds (vector 1400/1400, baked 1390 against 1391). Baked glow fails the bar at dusk v11 from strength 0.05 (seeds: about one read in 1400); baked emboss passes the bar but loses 1374–1381 of 1400 seeds (rings v7 11–14 of 40) at every depth.
- Decision: refuse rather than limit the two baked effects; the measurement is in SPEC §7.9, what would lift them in ROADMAP.
- Checks: new verify `glass::effects_scan` (4 pictures × v3, v8 per allowed pair, plus the two refusals), a unit test that the photo stays outside the group, 4 conformance cases (108; existing hashes unchanged).

## 20261031121341 · 1.2 · Custom shapes: SVG and PNG glyphs for modules, rings and eyes

- Landed: `Glyph` (SVG sanitized as a logo; PNG/GIF/WebP inlined once, JPEG refused), `Style::module_glyph`, `finder_glyphs`, `corner_glyphs`; drawn as one definition per picture and box size, `<use>`d per module under an alpha mask on the layer's path (silhouette in the token, the default) or bare (`keep_colors`). Warnings `custom_modules`, `custom_finder`, `glyph_colors`; error `glyph_on_picture`; `PlanLayer::glyph`. Document `{"kind":"glyph",…}` under `modules` and finder rings/eyes, `invalid_glyph`; CLI and npm bin `--shape-file`, `--ring-file`, `--eye-file`, `--corner-ring-file`, `--corner-eye-file`, `--keep-glyph-colors`; typed glyph variants in every binding; Flutter stamps glyphs with `drawAtlas` (raster from the style, SVG via `glyphImage`).
- Decisions: glyphs are a `Style` field, not shape variants (the enums are `Copy` and 1.1.0 is out). Silhouette by default, own colors opt-in (owner, 2026-10-31). The schema adds `glyph` as one more kind of `ModuleShape`, `Ring` and `Eye` so the binding generators need no changes; the parser keeps refusing it under `alignment`. A built-in shape and a file for the same part are refused at the CLI, since the document holds one.
- Measured: heart, star, plus, 0.7 dot, PNG disc and a two-color keep-colors badge pass the full bar at v1/5/10/25 on square and round frames, so custom modules keep it; a rounded ring glyph loses rqrr as `RoundedFinder` does, so custom finders take that bar. A square hole under a radius-2 ring lost ZXing at v25; a hollow module glyph and a four-corners ring fail verify, as they should. A 50%-alpha PNG eye failed: alpha is ink.
- Checks: new `freeqrent-verify/tests/glyphs.rs`, a `glyphs` snapshot, 7 conformance cases (existing hashes unchanged), surface equivalences byte-identical, 3 Flutter goldens matching resvg with no module differing.
- Follow-up: ROADMAP "Custom shapes, next steps". The README doctests (broken by the 2026-10-27 README rewrite: `?` outside a function) now end in a hidden `Ok(())`.

## 20261027014811 · M9 prep · The repository is lowercase

- Landed: the GitHub repository is renamed `cotw-fabier/freeqrent` (GitHub redirects the old name), the remote follows, and every link, the schema's `$id` and the Go module path (`github.com/cotw-fabier/freeqrent/bindings/go`) are lowercase, so Go users don't need the capitals the module proxy escapes.
- Checks: fmt, `freeqrent-doc` tests, npm, Go.

## 20261027014421 · M9 prep · Everything points at the repository

- Landed: every package's repository and homepage (Cargo, npm, PyPI, pub.dev) and the crate docs link to `github.com/cotw-fabier/freeQRent`, the repository the code is in, instead of the `freeqrent` organization that was never created. The Go module is `github.com/cotw-fabier/freeQRent/bindings/go` (SPEC §10.2 rev.), and the schema's `$id` is its raw URL on `main`.
- Note: the v1.1.0 release's packaged artifacts still carry the old links; the next release carries these.
- Checks: fmt, `freeqrent-doc` tests, npm 142, Python 240, Go, Dart 116.

## 20261027011830 · M8 · 1.1.0 released; the first CI run

- Landed: GitHub release v1.1.0 with the artifacts from `scripts/bindings.sh build` (the C ABI for macOS, iOS, Android and wasm32, the npm package, the macOS universal2 wheel and the sdist, `SHA256SUMS`); `prebuilt.yml` attached Linux (x86_64, aarch64) and Windows (x86_64 msvc and gnu, aarch64 msvc) with `SHA256SUMS-ci`.
- Fixed, from the workflows' first run: CI sets `CARGO_TERM_COLOR=always`, which wrapped the last `native-static-libs` flag in escape codes, breaking Go's link check and the C smoke test's link on Linux (now `--color never`); Rust 1.99's Clippy (`question_mark` in the SVG sanitizer, `chunks_exact_to_as_chunks` in `freeqrent-image`); the `logo_svg` fuzz target unwrapped a correct `LogoTooLarge` refusal for a very wide logo, and now renders it at the scale the refusal names (seed `wide.svg`). No output changed.
- Found: wazero 1.12's amd64 compiler renders the `dark twin` conformance case with different lightness (Go's `freeqrent_wasm` build on Linux CI; reproduced under Rosetta with the same `.wasm` that passes on arm64). Its interpreter matches byte for byte, and no lone float operation, nor any step of `dark_twin` lifted into its own function, differs, so it is a miscompile of that function's body. The wasm build now runs interpreted on amd64 (about 95 ms for a v10 render under Rosetta, against 1.1 ms compiled on arm64); the default cgo build is unaffected. `*.go` files keep LF on Windows checkouts (gofmt).
- Checks: Prebuilt, Python, js and dart workflows green; Go and CI re-run with these fixes. Clippy clean on 1.96 and 1.99.
- Follow-up: report the miscompile to wazero with a reduced case, and go back to the compiler on amd64 once it's fixed.

## 20261027011038 · M8 · Version 1.1.0

- Landed: every package at 1.1.0 through `scripts/bindings.sh version 1.1.0` (manifests, lockfiles and the generated files only; no output changed). The CHANGELOG's two unreleased sections are 1.1.0, the first GitHub release.
- Fixed: the Dart Native Assets hook rebuilt on source changes (Cargo's dep-info) but not on manifest ones, so after the bump Dart still loaded a 1.0.0 library; the hook now also depends on the workspace's and crates' `Cargo.toml`. Caught by the Dart conformance runner's version check.
- Checks: all clean (the root list, `cargo deny` for the root and the four binding crates, npm 143, Python 240, Go both builds, Dart 116, Flutter 34).

## 20261027004614 · M8 · The CLI's palette flags in the document, and `scripts/bindings.sh`

- Landed: the two gaps the npm bin found. `replace_palette` starts a document's palette from the default instead of the base's (what the CLI does with `--preset` and `--palette-from-*`), and palette options take `logo` (`{"svg"}` or `{"image"}`) in place of `logo_colors`, so the library finds a logo's colors as the CLI does. Both are in the schema, four new conformance cases (81) and every binding; the CLI surface test now checks a preset and an SVG logo under `--palette-from-*` byte for byte, and so does the npm bin's.
- Landed: `scripts/bindings.sh` (`generate`, `test`, `build`, `version`, `all`), which keeps everything generated from the library current, tests every binding, sets the version in every manifest and builds the release artifacts with `SHA256SUMS`; AGENTS.md says to run it. `prebuilt.yml` attaches to a `v*` release the libraries that can't be built locally.
- Decision: the conformance suite carries its `count`, and every runner checks it read that many, instead of a number written into four test files; tests that named the version read it instead, so a version bump touches manifests only.
- Checks: all clean; npm 143, Python 240, Go both builds, Dart 116, Flutter 34; the Flutter goldens regenerate unchanged.

## 20261027000203 · M8 · The Dart and Flutter bindings

- Landed: `bindings/dart/freeqrent`, pure Dart over the C ABI through a Native Assets hook (`native_toolchain_rust`), typed styles generated from the schema (sealed `kind` unions), typed reports, palettes and plans, isolate-based async variants. `bindings/dart/freeqrent_flutter`, the `FreeQrentAnimated` widget: plan paths parsed once into `ui.Path`, a `CustomPainter` on an `AnimationController`, reduced motion, build/visible/manual triggers, idle loops, palette tweens in OKLab.
- Decision: two packages instead of the spec's one, so Dart servers and CLIs don't need Flutter; the Flutter package re-exports the Dart one.
- Approximated in the widget: sketch without noise displacement, grain as seeded speckles, captions in platform fonts.
- Measured (Apple silicon): v10 render 0.52 ms from Dart, dylib 1.18 MB, Android `.so` 0.87–1.25 MB. Built locally for macOS, the iOS simulator and Android (three ABIs); iOS device, Linux and Windows not built here.
- Checks: `dart test` 112 (all 77 conformance cases), `flutter test` 34 (26 goldens against resvg with no module differing, triggers, reduced motion, OKLab tweens); analyzers clean; `cargo deny` clean for both crates.
- Follow-up (M9): pub.dev needs vendored sources or prebuilt-library download; Dart web through the WASM build.

## M8 complete · 2026-10-27

The bindings: npm (WASM, with an npm `bin`), Python (PyO3 abi3), Dart and Flutter (FFI with Native Assets, `FreeQrentAnimated`), Go (cgo and `wazero`), and prebuilt C ABI binaries for every platform, each passing all 77 conformance cases byte for byte. On the way: `bindings/SURFACE.md`, the CLI's surface checked against the Style document, `render_frame`, and plans made valid JSON. Not yet run: any of the new CI workflows (nothing pushed), so Linux, Windows and Node 18 are untested. Waves 20261026231417, 20261026234730, 20261026235449, 20261026235737, 20261027000203.

## 20261026235737 · M8 · The npm and Go bindings, and prebuilt binaries

- Landed: `bindings/js`, the npm `freeqrent` package (ESM and CJS, Node ≥ 18 and browsers, no runtime dependencies), `.d.ts` generated from the schema, and an npm `bin` that takes the CLI's flags. `bindings/go`, module `github.com/freeqrent/freeqrent-go`: cgo over prebuilt static libraries by default, pure Go on wazero with `-tags freeqrent_wasm`, typed styles generated from the schema with functional options. `scripts/build-prebuilt.sh` and `.github/workflows/prebuilt.yml` build the C ABI for every platform with checksums; `js.yml` and `go.yml` test them.
- Decisions: the npm `.wasm` ships as a file (inlined it was 284 KB gzipped against 208). Go's libraries stay out of git until the module's release tag; Windows links the `-gnu` libraries; optional scalars are pointers.
- Found: two places the Style document can't yet say what the CLI does (a preset's palette under `--palette-from-*`, and an SVG logo's colors as `logo_colors`), now listed in `bindings/SURFACE.md`.
- Measured (Apple silicon): npm `.wasm` 208 KB gzipped (core default features: 176), v10 render 0.49 ms in Node; Go v10 render 0.43 ms (cgo), 1.12 ms (wazero, 2.6×); static libraries about 20 MB, `.wasm` 835 KB.
- Checks: npm 139 tests (all 77 conformance cases, the bin byte for byte against the Rust CLI on every equivalence line plus 21 more, a browser-style load over HTTP); Go 21 tests and 252 subtests in both builds, `-race` clean. Not run here: Node 18, Linux and Windows (CI only; Go's Linux and Windows link flags are unverified).

## 20261026235449 · M8 · The Python binding

- Landed: `bindings/python`, the `freeqrent` package over a PyO3 abi3 module (CPython ≥ 3.9). `render`, `render_frame`, `check` (a frozen `Report`), `plan`, `Palette.from_image/from_css/from_html` (raw RGBA or a Pillow-like image, duck-typed), `presets`, `version`; `FreeQrentError` with `code`, `message` and `detail`. Typed styles are dataclasses generated from the schema (`tools/generate_styles.py`, checked for staleness). Wheels CI: manylinux and musllinux x86_64/aarch64, macOS universal2, Windows x64 (built, never run: nothing pushed).
- Decisions: renders run detached from the GIL; a `str` with lone surrogates is `invalid_argument`; `plan` stays a dict (the schema doesn't describe plans).
- Found: plans weren't JSON (fixed in W20261026234730), and PyO3's build needs a license exception for `target-lexicon`.
- Measured (Apple silicon): v10 render 0.28 ms from Python (0.27 ms raw); 1.94×, 3.85× and 7.44× on 2, 4 and 8 threads; macOS arm64 wheel 564 KiB, universal2 1.17 MB.
- Checks: 235 Python tests (all 77 conformance cases, every conformance style rebuilt as typed objects, every reachable error code, threads, `mypy --strict`, a wheel installed into a fresh venv); `cargo deny` clean. Tested on 3.14 and 3.11 locally; 3.9 only in CI.

## 20261026234730 · M8 · Plans are JSON

- Fixed: `AnimationPlan::to_json` wrote numbers the way the SVG writer does, without the leading zero (`.22`, `-.5`), so no JSON parser took a plan with a fraction in it. Found by the Python binding. `json_num` writes the zero; SVG output is unchanged.
- Output change: the five plan conformance hashes (plan textures, caption, glow, ripple, sweep with a logo); no render hash moved. A new conformance test parses every plan in the suite with `freeqrent-doc`'s strict parser.
- `deny.toml`: a license exception for `target-lexicon` (Apache-2.0 WITH LLVM-exception), which PyO3's build needs.
- Checks: all clean.

## 20261026231724 · M7.5 · Design systems in the README showcase

- Landed: a fourth showcase row, Maximalism, Neo-brutalism and Terminal, taken from their gallery cards with their own payloads, intros replaying every 5 s like the rest. `scripts/showcase.sh` renders them; the README spoiler table has their commands.
- Decisions: Maximalism uses `--groups 10` (the default 12 animated 65 elements over three data colors, one past the smooth-animation warning) and drops its idle loop; Neo-brutalism gets a diagonal assemble intro (its card has none).
- Checks: each verified with `--verify` before writing: Maximalism decodes with ZXing (read inverted; rounded rings keep rqrr out), Neo-brutalism and Terminal with ZXing and rqrr. No library output changed.

## 20261026231417 · M8 · The CLI's surface, and groundwork for the bindings

- Landed: `bindings/SURFACE.md`, every CLI flag and what it is in the Style document or which boundary function. `crates/freeqrent-cli/tests/surface.rs` checks every flag in `--help` is on it and renders each of its 69 equivalence lines through the CLI binary and through `freeqrent-doc`: all the same bytes. `--palette-from-*` is checked as two calls.
- Gap closed: `--frame-at` had no boundary function. `render_frame(payload, style, t_ms)` in `freeqrent-doc` and `freeqrent_render_frame` in the C ABI, with three conformance cases (77; no hash changed). `freeqrent_alloc`/`freeqrent_dealloc` for WebAssembly hosts (Go's `wazero` build).
- Decision: binding crates live under `bindings/<lang>/` with their own `[workspace]`, so the root's checks and dependency tree stay as they are. Only `--verify`, the gallery, the scan sheet and `-o`/`--help` stay CLI-only.
- Checks: all clean (355 tests); C smoke test passes. Found, not fixed: `cargo publish --dry-run --workspace` fails verifying `freeqrent-cli` against M7.5's new types while the workspace is still 1.0.0 (from M7.5; a 1.1.0 bump should fix it).

## 20261026230624 · M7.5 · The gallery in the repository

- Landed: `gallery.html` is tracked (no longer in `.gitignore`), regenerated at M7.5 for `https://example.com/menu` (113 cards, all 226 codes decode), and the README links it, with a rendered view through raw.githack.com since GitHub shows HTML as source.
- Checks: docs only; README doctests pass.

## M7.5 complete · 2026-10-26

Design styles, core 1.1, before the bindings: frame borders and hard shadows, data colors, gradient backgrounds, glow, emboss and sketch effects, grain, scanline and ink textures, and captions, each reaching the Style document, the schema, the conformance suite (58 → 74 cases) and the CLI, with limits measured on pinned codes. 1.0 output is unchanged. The core's WASM build is 176 KB gzipped against 200 KB (165 KB at 1.0). Waves 20261026204907, 20261026210723, 20261026211921, 20261026212751, 20261026220634, 20261026221457, 20261026223536, 20261026224505.

## 20261026224505 · M7.5 · Design cards on the new styles

- Landed: the design-system gallery cards use M7.5: Bauhaus gets red and blue data modules with a yellow shadow, neo-brutalism a black border, shadow and "SCAN ME", Swiss a red border and caption, cyberpunk and terminal glow and scanlines, neumorphism and clay an emboss, sketch and organic the sketch effect, newsprint ink and grain, aurora, glass, modern-dark and vaporwave gradient backgrounds, and so on. Accents that can't sit on modules (Bauhaus yellow, Swiss red, vermillion, electric blue, safety orange) now show at full strength on borders, shadows and captions. Tooli Rent and VaraCMS are gone from the gallery at the owner's request: 35 design cards, 113 in all.
- Decision: gradient backgrounds were darkened or lightened until their worst point clears the 0.60 band from the ink, so no design card warns beyond inversion and rounded rings.
- Checks: all 226 gallery codes decode (`gallery_shows_every_family` updated); WASM 176 KB gzipped.

## 20261026223536 · M7.5 · Captions

- Landed: `Style::caption(Caption::new(text))` with size, `CaptionFont::{Sans, Serif, Mono}`, weight and tracking, in a new `caption` token. Square and rounded cards grow a band to hold it (inside the border and shadow); under a round frame or none it stands below. The viewBox can now be taller than wide (`Canvas::band`, `height`, `card_height`). Generic font families only; a line too long for an average-width guess is squeezed with `textLength`. Plans carry `caption` (text, type, center). Style document `caption`, schema, CLI `--caption` and four companions.
- Decision: the caption is chrome, outside the quiet zone and not contrast-checked; its band is whole modules so the card stays on the module grid.
- Measured: the bench has no fonts, so the test draws each caption's line as a solid ink bar instead, a harder case; sizes 1 and 4, quiet zones 2 and 4, square (bordered or not), round and frameless, light and inverted, v1–v25: all pass.
- Checks: all clean; new snapshot `caption_with_border_and_shadow`; three new conformance cases, no existing hash changed.

## 20261026221457 · M7.5 · Textures: grain, scanlines, ink

- Landed: `Style::texture(Texture::Grain | Scanlines | Ink)`, one of each kind. Grain is seeded speckles in the ink's lightness over the background; scanlines are lines in `bg` over the whole card, painted last; ink is the spec's planned opacity jitter, with data modules (or regions) at three seeded `fill-opacity` levels, contrast-checked at the faintest. Grain and scanlines are chrome (still while the code animates, outside the reveal mask). Plans list the textures and each layer's `fillOpacity`. Style document `textures`, schema, CLI `--texture` (repeatable).
- Decision: ink as `fill-opacity`, not a fixed color, so gradients, re-theming and intros keep working; hue drift is left to the data colors.
- Measured on pinned codes (every module shape, light and inverted, seven payloads v1–v25): grain passed to 0.1 and lost 10 of 70 to rqrr from 0.15 (a first pass, whose filter doubled the speckles' alpha, lost 20 of 70 at a nominal 0.1); scanlines and ink passed at 0.3 each, but 0.3 + 0.3 together lost 10 of 70 to ZXing, so the two sum to at most 0.4 (every split of 0.4 passed, with grain at 0.1).
- Checks: all clean; new snapshot `textures`; three new conformance cases, no existing hash changed.

## 20261026220634 · M7.5 · Hand-drawn sketch

- Landed: `Effect::Sketch { roughness }`, seeded fractal noise displacing the code so every edge wobbles like a marker drawing (0.02–0.15 modules); it works with every module shape, finder, frame and intro. Style document `effect: "sketch"`, CLI `--effect sketch:R`, plan `effect`.
- Decision: the effect filter now goes on one group around the code's layers rather than on each element, so touching elements (data against timing, say) share one displacement field with no seams; the group sits inside a reveal's mask group, and it takes in a picture's sub-cells too. That changed the previous wave's glow and emboss output: the `glow_effect` snapshot and two conformance cases (neon glow settling, clay emboss). No 1.0 output changed.
- Measured: sketch at 0.1 and 0.15, and glow and emboss at their limits again with the group filter, on every module shape, light and inverted, seven payloads v1–v25: all pass.
- Checks: all clean; new snapshot `sketch_effect`; one new conformance case.

## 20261026212751 · M7.5 · Glow and emboss

- Landed: `Style::effect(Effect::Glow { radius, strength } | Effect::Emboss { depth })`, one SVG filter on the code's layers (not the frame's chrome, the logo, the shimmer or a picture's sub-cells). Glow blurs the shape in its own colors under it; emboss adds a dark soft shadow down-right and a light one up-left, and keeps the dark one only on inverted codes. Plans carry `effect`. Style document `effect`, schema, CLI `--effect`.
- Decision: one effect at a time. Limits come from pinned codes (ECC M, no boost), the bench's hardest case: glow strength 0–0.25 at any radius 0.05–0.5, emboss depth 0.05–0.12. A first pass through the CLI (which boosts ECC) suggested radius × strength ≤ 0.1, which the pinned codes disproved.
- Measured: glow at strength 0.25, radius 0.05–0.5, and emboss to 0.12, every module shape, light and inverted, seven payloads v1–v25: all pass. Strength 0.4 lost 10 of 40 and more to rqrr at 4–6 px/module; emboss 0.15 lost the odd dot code; the light shadow on inverted codes lost every case at depth 0.1 and up.
- Checks: all clean; new snapshot `glow_effect`, the others unchanged; three new conformance cases (neon glow settling, clay emboss, plan glow), no existing hash changed. The verify test is kept to square and dots up to v10 (15 s); filters are slow in resvg (the full sweep took 270 s).

## 20261026211921 · M7.5 · Gradient backgrounds

- Landed: `bg` takes linear and radial gradients, spanning the card. Contrast is judged every point of a paint against every point of the background, so the worst meeting decides; `Palette::background()` returns the gradient's average where one color is needed (pictures, dark twins). Logo plates and a picture's light sub-cells follow `bg`'s gradient. Works from the Style document and the CLI (`--bg PAINT`) with no new keys.
- Decision: `Breathe` and palette shifts on `bg` need a solid background and leave a gradient still. The tests that showed a gradient refused now use `timing`, which still takes solid colors only.
- Measured: linear and radial backgrounds with their darkest point at ΔL 0.6 from `fg`, square and round frames, square and dots, light and dark twin, v1/5/10/25: all pass the full bar.
- Checks: all clean; new snapshot `gradient_background`, the others unchanged; one new conformance case, no existing hash changed.

## 20261026210723 · M7.5 · Data colors

- Landed: tokens `fg.2`, `fg.3`, `fg.4`. Data modules are spread across `fg` and each one that's set, per module or, with `Style::color_spread(ColorSpread::Regions)`, per run of touching modules (a liquid blob, a bar). Each color is a layer of its own, so contrast checks, intros, plans, dark twins, re-theming and gradients apply to it unchanged. Style document `color_spread`, schema, CLI `--spread`. The 4-connected region finder moved from `animate` to `scene` for it.
- Decision: picks come from their own seeded generator (the style's seed salted), so round-frame filler keeps its cells; finders, alignment and timing keep their tokens.
- Measured: three hues at ΔL 0.63 and near-black, by module and by region, in square, dots, liquid and bars, light and dark twin, v1/5/10/25: all pass the full bar.
- Checks: all clean; new snapshot `data_colors_by_region`, the others unchanged; two new conformance cases, no existing hash changed.

## 20261026204907 · M7.5 · Frame borders and hard shadows

- Landed: `Style::border(Border::Solid | Double { width })` in the `frame` token and `Style::shadow(offset)` in a new `shadow` token, on square, rounded and round frames. The border lies outside the quiet zone (square frames gain whole modules of margin, so the code stays on whole modules); the shadow widens the canvas and the background covers only the card. Shadow, background and border are the frame's "chrome", which intros, reveals and Develop leave still, and plans list as `shadow` and `border` layers. Style document `border`/`shadow`, schema, CLI `--border`/`--shadow`, error `shadow_needs_background`.
- Decision: no contrast check for either, since both sit outside the quiet zone; a shadow needs a frame and an opaque `bg`, or it would show through the quiet zone. `Palette`'s `Debug` lists tokens past 1.0's sixteen only when set, because an intro's palette feeds the ID prefix through it (a palette-shift conformance hash had moved).
- Measured: 3 frames × 3 borders (solid 0.1, solid 2, double 3) × quiet zones 2 and 4 × square and dots, black border and offset-3 shadow, light and dark twin, v1/5/10/25: all pass the full bar.
- Checks: all clean; new snapshot `double_border_and_shadow`, the others unchanged; conformance gains three cases (border and shadow, round border settling, error shadow), no existing hash changed.

## 20261026204201 · M7 · Design-system cards in the gallery

- Landed: 37 gallery cards, one per design system in the owner's design library (`~/Documents/sites/design-system/designs/`), made from existing options only: each design's palette, shapes and finders, round frames for the round designs, and motion for the motion-led ones. The gallery now has section headings. Dark designs keep their polarity and are read inverted.
- Decision: an accent too close to `bg` in lightness for modules (most designs' accents sit at OKLab L 0.5–0.7) keeps its hue and chroma, drawn darker or lighter until it clears the 0.60 band, or moves to a round frame's `filler` and ring, which aren't contrast-checked. Monochrome keeps a square frame, because the bench can't verify a frameless inverted twin.
- Measured: an inverted vermillion eye, #ff8a5c on #0a0a0a (ΔL 0.61, no warning), missed ZXing's degraded render on every payload tried; #ff9a70 passes (added to the ROADMAP luma item).
- Checks: 115 cards, all 230 codes decode (`gallery_shows_every_family` updated); CLI clippy and tests clean.
- Follow-up: the ROADMAP lists what the designs needed that the library lacks. Top of the list: a border and hard shadow on square frames, several data colors, gradient backgrounds, glow, texture.

## 20261026203955 · M7 · freeqrent-ffi, the C ABI

- Landed: `freeqrent-ffi` (cdylib, staticlib, rlib) and `include/freeqrent.h`. It exports `freeqrent_render`, `_check`, `_plan`, `_palette_from_image/css/html`, `_presets`, `_version` and `_free`. Every call writes one string to `*out`: the result with 0, or the error JSON with 1. It returns 2 only for a NULL `out`, and `out_len` is optional. Payloads are `(ptr, len, kind)`; text that isn't UTF-8 is `invalid_argument`, and a NULL style means `{}`. Panics are caught as `internal`. `scripts/ffi-smoke.sh` links a C program against the static library under `-std=c99 -Wall -Wextra -Werror -pedantic`; CI runs it on Linux and macOS.
- Decision: the header is hand-written rather than generated by cbindgen (SPEC §2, rev.), so there's no build tool to install. `freeqrent-doc` and `freeqrent-ffi` are `publish = false` until M9, so the 1.0 publish still packages the same four crates. AGENTS.md lists the new checks.
- Checks: the whole conformance suite passes through the exported functions, and so do the edge cases (NULL pointers, non-UTF-8 text and style, a bad kind, `out_len`). Eight threads × 10 renders agree byte for byte. The C smoke program passes, and clippy (with `undocumented_unsafe_blocks`) and the rest are clean. The CLI was again left out of clippy, because of the uncommitted `gallery.rs` edits.

## M7 complete · 2026-10-26

- The boundary is built: the Style document and the boundary functions (W20261026200815), the generated schema and the 57-case conformance suite (W20261026203442), and the C ABI (W20261026203955). M8's bindings build on `freeqrent-doc` (WASM, Python) and `freeqrent-ffi` (Dart, Go).

## 20261026203442 · M7 · The schema and the conformance suite

- Landed: `schema/freeqrent.schema.json` (JSON Schema 2020-12), generated by `freeqrent_doc::schema` from the parser's name tables and the core's name lists. It has the Style document at the root and `$defs` for every part and every result (`Report`, `PaletteResult`, `PaletteOpts`, `Error`). `conformance/cases.json` has 57 cases: every preset, shape, scan-box option, frame, logo kind, picture mode and intro, plus triggers, idles, a palette shift, Unicode and byte payloads, a pinned encoding, five reports, two plans, the three palette sources, and each error family. Each case expects a SHA-256 and length, or an error code. `cargo run -p freeqrent-doc --example generate` writes both files; `conformance/README.md` gives the runner contract.
- Checks: tests fail if either file is stale. The Rust runner reads the suite the way a binding will and passes every case. Every document and result fits the schema, under a small validator in the tests that refuses keywords it doesn't know. Ten documents fit both the parser and the schema, and 31 bad ones are refused by both. All 39 rendered text cases scan (`verify_style`). SHA-256 is written out in the test support (no new dependency) and checked against the FIPS vectors.
- Decision: styles sit in the suite as JSON objects, so each binding's own JSON writer is part of what's tested; seeds stay below 2^53.
- Note: the CLI was left out of this wave's clippy run. `crates/freeqrent-cli/src/gallery.rs` has uncommitted edits from separate work (an unused `DESIGN_FAMILIES`), and this wave doesn't touch the CLI.

## 20261026200815 · M7 · The Style document and the boundary functions

- Landed: `freeqrent-doc`, the boundary every binding shares (SPEC §10.1). A Style document (JSON) is a base (`preset`, `art` or the default) plus the parts it replaces; it reaches every `Style` option and the encoder's (`encoding`). The crate exports `render`, `check`, `plan`, `palette_from_image/css/html`, `presets` and `version`, all over text. Errors are `{code, message, detail}` with stable codes; document errors carry the JSON path. It has its own JSON reader and writer (strict: duplicate keys, unknown keys and nesting past 64 are refused; integers keep all 64 bits) and no dependencies besides the core, which `scripts/check-core-deps.sh` now checks too.
- Decision: the document is parse-only and built from public builders, so the core gains no API. Values use the CLI's names, and variants with data are `kind`-tagged objects. Bindings use one core feature set with kanji off, since kanji changes how Greek and Cyrillic are segmented.
- Checks: every key is compared with the builder-made style, 38 bad documents each give the expected code and path, and the boundary functions return the core's exact bytes. Seven documents (presets, inverted, dark, logo, halftone, art) are verified to scan. New fuzz target `style_doc`: 310k runs locally, clean, and in CI.
- Next (M7): the schema generated from the crate's tables, the conformance suite, `freeqrent-ffi`.

## 20261026194504 · M6 · Replayed intros, and art in the showcase

- Landed: `Trigger::Every(ms)` (CLI `--trigger every:MS`), which replays the intro every period in pure CSS, so it works in an `<img>`. Each intro track becomes one endless animation a period long that waits, plays, then holds the finished code. Idle loops run on through the replays as the individual `translate`/`rotate`/`scale` properties, so they compose with the intro. Palette shifts play once. New `RenderError::ReplayTooSoon` when the intro doesn't end by half the period. The plan's JSON trigger is `{"every":ms}`.
- Showcase: all nine README codes replay every 5 s. Three art-mode codes come from the owner's wallpapers (square 512 px crops in `docs/showcase/pictures/`): a penguin in color ink (develop), a samurai in gradient ink (sweep) and a windmill in color ink (ripple, shimmer).
- Checks: the replayed tracks match the one-shot ones at every 50 ms through two periods, for every preset and logo intro; a verify round trip for every preset × idle (static picture unchanged, and it scans); and Chrome, seeking each showcase code in its own document, replays at 5.3 s what it showed at 0.3 s. All nine showcase codes decode (the art ones with rqrr too).
- Decision: frames and plans describe one run, the same as with `Load`, so the frame-based scan measurements (`scannable_after`) carry over unchanged; players restart the finite tracks every period.

## 20261026192529 · M6 · A README showcase

- Landed: six animated codes at the top of the README (`docs/showcase/`), each with a gradient, an intro and an idle loop, and a joke for a payload behind a spoiler. Three carry small SVG logos (`docs/showcase/logos/`). `scripts/showcase.sh` renders them with the CLI's `--verify`, so a code that doesn't decode isn't written.
- Checks: all six decode with ZXing (the inverted one with rqrr too), legible from 250–850 ms into their intros; a second run is byte-identical.

## M6 complete · 2026-10-26

- All six done-when items have landed: API review (W20261026173421), presets (W20261026174357), docs (W20261026175640), measured render times and WASM size (W20261026180849), the scan matrix at the release candidate (W20261026190646), and release prep (W20261026181929). The 1.0.0 publish, tag and push wait for the owner's go.

## 20261026190646 · M6 · The scan matrix at the release candidate

- Measured: the owner rescanned the 1.0.0 candidate's scan sheet on iOS Camera and Google Lens, and it read fine. That covers the logo cards that changed with the ECC H budget (S14, S47–S66) and the new preset cards (S70–S77). SPEC §9 records it.
- Checks: docs only.

## 20261026181929 · M6 · Release prep: 1.0.0, ready to publish

- Landed: the workspace is at 1.0.0, and path dependencies ask for 1.0.0. Every crate has a description, keywords, categories, a readme and a homepage; the core's README is a symlink to the root one, so the packaged crate carries it and its README doctests still find it. Short READMEs for `freeqrent-image`, `freeqrent-verify` and `freeqrent-cli`. `CHANGELOG.md`. SPEC's status reads v1.0 (release candidate until published).
- Checks: `cargo publish --dry-run --workspace` packages and verifies all four in dependency order (core 234 KiB compressed); all other checks clean.
- Not done, by design: publishing, tagging and pushing wait for the owner's go. M6 item 5 (the release candidate's scan sheet on iOS Camera and Google Lens, including changed cards S14, S47–S66 and new S70–S77) is still open, so M6 isn't closed.

## 20261026180849 · M6 · Render times and the WASM budget, measured

- Landed: `examples/bench.rs`, release medians with no new dependency: v10 styled 0.26 ms (target < 1), Liquid + Ripple 0.45 ms (< 5), presets 0.08–0.38 ms; v40 2.2 and 4.2 ms. `scripts/wasm-size.sh` and a CI job: a cdylib reaching every default feature, built for wasm32 at `opt-level = "s"` with LTO, checked gzipped. One stable merge sort over indices (`sort.rs`) replaces the ten `slice::sort*` call sites, each of which had compiled its own copy of a sort: 186 → 165 KB gzipped. Output is byte-identical, since every call site was stable or sorted by a total key; snapshots are unchanged, and a unit test matches std's stable sort.
- Decision (owner): the budget goes from 120 KB to 200 KB. Measured, any render links most of the crate (one preset alone: 144 KB), and `opt-level = "z"` only reaches 150 KB, so 120 KB would mean cutting features. What's left to try is in the ROADMAP (float formatting in the logo ID hash, `wasm-opt`).
- Checks: all clean; 165,461 bytes gzipped against 204,800.

## 20261026175640 · M6 · Docs: a crate tour, a 1.0 README

- Landed: the crate docs tour encoding, presets, scannability, colors, logos, pictures and animation, with doctests, plus the feature table and MSRV. `#![deny(missing_docs)]` in the core. The README is rewritten for 1.0 (what it does, quick start, presets, logos, palettes, pictures and motion, checking, CLI, crates, features), and its examples run as doctests, so they can't drift from the API. `docs.rs` builds with all features.
- Decision: with a feature off, the docs' links to its items can't resolve, so `rustdoc::broken_intra_doc_links` is allowed unless all three link-bearing features are on. `cargo doc -D warnings` is clean with all features, none, and each alone.
- Also: `math`'s tests are gated on `std` as a module (its helper was unused without it).
- Checks: all clean; 15 doctests (5 from the README).
- Follow-up: the core's integration tests don't build with `--no-default-features` (they use `Intro`); not one of the checks.

## 20261026174357 · M6 · Style presets

- Landed: `Style::preset(name)` and `Style::presets()`: eight static styles (classic, ink, candy, terminal, sunset, bubble, ribbon, leaf) that builder methods change and logos, pictures and intros go on top of. `Style::inverted_allowed()`. The CLI takes `--preset NAME` (every other flag changes its part; `--art` refuses it); the gallery opens with the presets (78 cards, 156 codes, all decode); the scan sheet adds them as S70–S77.
- Measured: the preset × shape × frame matrix (`tests/presets.rs`): every preset at L/M/Q/H on v1/5/10/25, and with five module shapes × four frames in its place, against its own bar. `terminal`'s first green, #3cff7a (ΔL 0.72), lost v1 codes on the degraded render: Rec. 601 luma, what scanners see, puts it nearer the background than OKLab L does. #7dffa8 (ΔL 0.70) passes (ROADMAP: contrast in luma). An inverted preset skips `Frame::None`, since the bench rasterizes over white (ROADMAP).
- Decisions: presets carry no motion; names are lowercase and exact. Warnings are part of a preset's contract, pinned by a unit test: `terminal` is inverted, and candy, bubble and leaf have rounded finders.
- Checks: all clean; 8 new snapshots (`preset_*`, one per preset at v1). The sheet's S70–S77 are new cards and need device scans.

## 20261026173421 · M6 · API review: additive growth, one way to steer

- Landed: `#[non_exhaustive]` on the public enums that may grow (module shapes, finder ring and eye, alignment shape, emphasis, timing, frames and rings, `TargetSize`, logo shapes, raster formats, `Fit`, `Ink`, `Clarity`, `TrackingGrid`, `Ease`, `StaggerOrder`, `Trigger`, `Token`, `Paint`, `GradientKind`, `Mode`, the plan's enums) and on report and plan structs (`ScanReport`, `CapacityReport`, `Steering`, `PaletteReport`, `Choice`, `Swatch`, `Contrast`, `PaletteError`, `GradientStop`, `PlanLayer`, `PlanOutline`, `Track`, `Keyframe`, `Reveal`); `AlignmentStyle::new` replaces the struct literal. The plan's parts move to `freeqrent::plan`, so the root keeps no generic names like `Value` or `Target`. `encode_text_steered` is gone: the `encode_*_for` family steers when the style draws a picture.
- Decisions: ISO-fixed sets (`Ecc`, `Corner`, `ModuleRole`, `FinderRing`) and `Axis` stay exhaustive. The intro enum keeps the name `Preset` next to the coming `Style::preset`: one is a value, the other a function on `Style`. `Style`'s getters keep their names (`module_shape`, `finder_style`, `logo_options`, …): setters own the plain nouns, and renaming every getter buys little before the Style JSON of M7.
- Reviewed and unchanged: §5's sketch matches the API; every error type has `Display` and `std::error::Error`; every public type is `Debug` (`missing_debug_implementations` is clean).
- Checks: all clean; no output changes. The CLI and verify tests needed the same edits users would (a wildcard arm, `AlignmentStyle::new`).
- Follow-up: `cargo doc` with no default features has broken links to feature-gated items (docs wave).

## 20261026173249 · M6 · Kickoff: what Core 1.0 needs

- Landed: SPEC §12's M6 row becomes a six-item done-when list: API review with `#[non_exhaustive]` on growable enums, style presets (`Style::preset`, `Style::presets()`, the §9 preset matrix, a gallery section, `--preset`), complete docs (`missing_docs` denied in core), measured render times and a CI-checked WASM size, the scan matrix rechecked at the release candidate, and release prep up to `cargo publish --dry-run`.
- Decisions: core, `freeqrent-image`, `freeqrent-verify` and `freeqrent-cli` publish together at 1.0.0; benchmarks add no dependency; publishing, tagging and pushing wait for the owner's go.
- Checks: docs only.

## 20261026171519 · M5 · A smaller logo budget at ECC H; `ModuleShape::Custom` out of 1.0

- Landed: `DAMAGE_BUDGET_H` = 45%: at ECC H, logos and Outline may use 45% of each block's correctable codewords instead of 60%, so `LogoSize::Largest` and fitting take smaller logos there. `ModuleShape::Custom` is dropped from the spec for 1.0 and stays in the ROADMAP as an additive data form.
- Measured: the largest logo each code afforded (a striped dark mark, square and circle plates, framed and not, square and dot modules, light and dark), budgets 60/55/50/45%: at H, 10 of 80 codes from v16 to v20 went unfound by ZXing on the degraded render at 60%, 9 at 55%, 6 at 50%, none at 45%; v5–v14 and v21–v40 passed at every budget. Through the API at 45%: 0 of 608 from v2 to v40, largest logos 0.12–0.30 wide (up to 0.37 before). At M and Q the misses were scattered and didn't follow the budget (ROADMAP).
- Decisions: a budget at H rather than a cap on logo scale, which would also shrink the Large size (0.26) at every level. Device baseline for the scan matrix is iOS Camera and Google Lens (recorded in W20261026164853–W20261026171229).
- Checks: `the_largest_logos_at_h_scan` (v16–20, both polarities); the `circle_logo_on_liquid` snapshot's logo goes from 0.25 to 0.2, since that code (H, v5) now affords 0.21; its diff is the smaller plate and the modules it no longer covers. Scan sheet: the 21 logo cards (S14, S47–S66) are new codes, mostly one or more versions larger (S14 v5 → v6, S48 v5 → v9), since they had fit by boosting to H; their device results (W20261026164853) were taken on the old codes. The gallery's 140 codes all decode.

## 20261026171229 · M5 · WeChat and ZXing app scans pending

- Decision: the scan matrix's WeChat and ZXing app columns are skipped for now (no device with those apps) and tracked as a pending item in the ROADMAP's Scannability section; SPEC §9 and §12 and the README say so.
- Checks: docs only.

## 20261026170720 · M5 · Art mode's scan speed, documented; the contrast floor stays

- Decision: art mode keeps its defaults (standard grid, clarity 0), which draw the most picture. SPEC §7.8, `Style::art`, `TrackingGrid`, `--art`'s help and the README say they scan slowly on phones, and that the sparse grid scans fast and clarity 0.5–0.6 helps on larger grids (bench-measured; not yet on phones).
- Decision: `EXTRACT_CONTRAST` stays 0.66 although both phones read ΔL 0.60. At 0.60, extracted palettes would check clean and still miss the verify bar's degraded render. The ROADMAP item is closed; SPEC §6.4 records why.
- ROADMAP: "Art mode tuned for capture" keeps `Clarity::Auto`, a harsh verify level, and a phone check of clarity 0.5–0.6 on the standard grid.
- Checks: fmt, clippy, rustdoc (no broken links), doctests, CLI tests. No output changes.

## 20261026165905 · M5 · The scan sheet says iOS Camera

- Landed: the sheet's first device column is "iOS Camera" (was "iPhone Camera"), matching SPEC §9 and the iPad mini the first results came from. Verdicts are saved by column index, so recorded results keep their place.
- Checks: fmt, clippy, CLI tests.

## 20261026164853 · M5 · Device results for S01–S69

- Scanned: S01–S46 with a Pixel 10 Pro XL (Google Lens) and an iPad mini (iOS Camera, the sheet's "iPhone Camera" column). Both read 45 of 46; S32 (art mode, standard grid, `color:6`, v14 M) failed on iOS and was slow on Lens.
- Slow, both devices: everything at v14 and up on a picture, S31–S37 (art on standard and dense grids, ECC L and Q, halftone with a logo). Also slow: S26 (art, v14) on iOS and S25 (halftone, v7) on Lens. Fast: every family without a picture, art on the sparse grid (S29–S30, v8–9), Develop (S27) and the unsteered picture (S38) at v7.
- The bench passes all of these, so for pictures its degraded render isn't strict enough: what separates fast from slow is the version (the grid), not the bench verdict.
- iOS read all eight v1 contrast cards (ΔL 0.60–0.66 on L 0.85 and 0.95), as the Pixel did. That is the iOS result the ROADMAP's "extraction contrast back to 0.60" was waiting for, with the caveat that the camera is an iPad's.
- Not changed: `EXTRACT_CONTRAST` and art mode's defaults; both are ROADMAP decisions now backed by device data.
- S47–S69 (logo sizes, frames, logo motion, dark palettes, inverted v1 at ΔL 0.70 on L 0.04 and 0.16), scanned from a sheet regenerated at `main`: all read fast on both devices, including the v14 Spin logo intro (S66), which has no picture.
- Still to record: WeChat and a ZXing app for all cards.

## 20261026163931 · M5 · Dots at half the bytes

- Landed: `Path::circle` draws a circle as one arc from its leftmost point nearly all the way round, closed across a chord a thousandth of a module long along the tangent, instead of two half-circle arcs (circles under a tenth of a module across keep the two). Every circle uses it: dots, filler, beads, the orbit's moon, round eyes, dotted timing.
- Measured: v10/v20/v40 Dots 69/215/717 KB → 40/124/413 KB (−42%), with a round frame 116/352/1157 → 68/203/667 KB. resvg renders of the old and new v40 differ by at most 15 of 255 on edge pixels (antialiasing).
- Decisions: zero-length round-capped strokes would be ~6 bytes a dot but aren't fills, which palette shifts and plan players rely on; compact arc flags are left out for parser compatibility (ROADMAP).
- Checks: four snapshots change (dots and squircles, liquid with rounded finders, the round frame, the Settle intro on dots), each only in its circles, checked by normalizing both forms; golden fingerprints and every scan test pass unchanged.

## 20261026160831 · M5 · Frame colors that keep their light and leave the logo's alone

- Landed: `logo.frame` has its own contrast floor, `FRAME_FLOOR` = 0.25, with no warning band; the check hadn't judged the frame at all before, since it's drawn outside the scene's layers. Extraction keeps the frame at ΔL 0.30 instead of darkening it to 0.66, and `PaletteOpts::logo_colors` keeps it ΔE 0.06 from the logo's colors (from `Logo::colors()`, a vector logo's paints), leaving it unset when nothing qualifies. The CLI passes `--logo`'s colors (a raster's swatches) to `--palette-from-*`.
- Measured: on the largest affordable logos (every frame, square and circle plates, v4–v17 × L/M/Q/H, square and dot modules, light and dark), frames at ΔL 0.25, 0.40, 0.50 and 0.66 scan identically in gray, orange and blue; 0.13 and 0.05 missed more on dark twins. With the sample site and the sample logo, the frame no longer takes the logo's orange; alone, the site frames in `#c2410c` instead of a darkened `oklch(30% .17 38)`.
- Found: the largest logos at ECC H miss the degraded render on a few v16–22 codes whatever the frame color, unframed too (ROADMAP).
- Checks: unit tests (the frame's floor and message, frames apart from the logo, `Logo::colors`, the restated extraction tests), `faint_frames_scan_at_their_floor`, the palette corpus test and the `palette_parse` fuzz target with the frame's floor (336k runs clean), a CLI test for the logo-aware frame. Scan sheet: S24, S62 and S67 change frame color only.

## 20261026160240 · M5 · Fitting for bytes and segments

- Landed: `QrBuilder::encode_bytes_for` and `encode_segments_for`, fitted to a style like `encode_text_for` ("boost ECC, then bump the version", steered for a picture). All three now share one fitting loop over a segment plan.
- Checks: unit tests (ASCII text, bytes and one byte segment fit the same code; a numeric segment grows for a logo; bytes are steered toward a picture), and a verify round trip for numeric segments and bytes with the worst-case logo at L/M/Q/H. No output changes: the snapshots and golden fingerprints are unchanged.

## 20261026151955 · M5 · Halftone logos keep off the alignment patterns

- Landed: on a picture, a logo plate may cover an alignment pattern only when the patterns are outlined and the timing dotted, as art mode draws them; otherwise `RenderError::LogoOverAlignment`, and `encode_text_for` steps past such versions. `freeqrent_verify::verify_at` checks one render against a bar (rqrr, read inverted). The gallery's two halftone logo cards and scan sheet card S37 ("halftone with a logo") move to the standard grid, and "Halftone, logo spin" goes back to ECC M.
- Measured: the ROADMAP's "framed logos on pictures at odd sizes" wasn't about frames. rqrr misread the lower half of the code: its grid, fitted to the bottom-right alignment pattern and refined by scoring every pattern, including the covered middle one, drifted. On the gallery's halftone cards (two wallpapers and the sunset, light and dark, 4–14 px/module), 13 of 18 with the plate over a pattern missed at 6, 7 or 12 px, unframed ones too; with Outline alone the 9 dark ones still missed at 7; with Outline and dotted timing, and on every art card, none did. Synthetic pictures agree: misses at v9, v11 and v39 (plates over a pattern), none at v15 and v17.
- Decisions: a rule in the core rather than ECC Q per card (Q still missed on two dark bracket cards) or more sizes in the bar (that would only report the failure). The sparse grid's versions all have a pattern in the middle, so halftone logos there are refused; art mode keeps them.
- Checks: `logos_on_pictures_scan_at_every_size_in_both_polarities` (halftone and art, four frame options, two pictures, light and dark, 4–14 px), a unit test for the rule, the gallery (140 codes, all decode), and its logo picture cards on the wallpapers at every size from 4 to 14 px. ROADMAP: the three misfiled "Bindings" items moved to Palettes and Scannability; "more sizes in the bar" added.

## 20261026150957 · M5 · A steady page when the theme flips

- Landed: each gallery card stacks its light and dark versions in one grid cell and hides the inactive one with `visibility` rather than `display`, so a card is always as tall as its taller version and flipping the switch moves nothing.
- Measured: before, the dark page was 116–1,422 px taller (600–2560 px wide), from the extra inverted-warning line on dark cards. After, headless Chrome at 600, 1280 and 1728 px gives identical page heights and identical positions for all 70 cards, with exactly one version visible per card.
- Decision: both versions stay in the layout, so a hidden version's intro plays when its card scrolls into view, the same as the visible one; the replay button restarts the visible version.

## 20261026150437 · M5 · Floating theme switch

- Landed: the gallery's Auto / Light / Dark switch floats in the bottom-right corner (a lime pill with a soft shadow), so it can be flipped anywhere on the page; the grid gets extra bottom padding so the last captions clear it.
- Checks: headless Chrome screenshots in both schemes; gallery tests unchanged.

## 20261026145847 · M5 · Dark pictures

- Landed: light ink for pictures. With `fg` lighter than `bg`, halftones and art mode turn the picture's lightness over for steering and sub-cells, so ink lands where the picture is light and the picture stays upright on the dark background. In color, ink takes the light band, and colors still come from the picture. `--dark` now works on picture codes, and every gallery card, pictures included, has a dark twin (140 codes). Gallery cards may set `--ecc`.
- Measured: dark art mode (3 grids × L/M/Q × 2 pictures × 2 inks × 2 payloads) and dark halftones (5 pictures × 2 inks × 2 clarities × 3 versions × L/M/Q, a logo at v14) pass the full bar read inverted, steering matches as on light codes. Probing 3–14 px per module: every dark picture code misses rqrr at 3 px, below the bar. Framed logos on pictures at ECC M miss rqrr at 7 px on light codes and at 6–7 px on dark color twins, so the gallery's "Halftone, logo spin" dark twin failed at 6 px. Light renders of the negative picture passed, so the gap is specific to dark color ink with a frame.
- Decisions: mirroring the color bands about the dark background was tried and dropped, since it made no difference. "Halftone, logo spin" moves to ECC Q (both twins pass the bar), and the framed-logo gap goes to ROADMAP rather than being hidden.
- Checks: `dark_art_scans_on_every_grid`, `dark_halftones_scan`; CLI test that `--dark --art` verifies read inverted; gallery: 70 light and 70 dark codes, all decode; headless Chrome screenshots of the dark picture cards.

## 20261026143324 · M5 · Dark twins and the gallery switch

- Landed: `Palette::dark_twin()` (luma mirrored at constant OKLCH chroma and hue, `bg` at the luma of L 0.16; a dark palette is its own twin). CLI `--dark` (implies `--allow-inverted`; pictures exit 2). The gallery renders every non-picture card twice, and an Auto / Light / Dark switch in the header (remembered in localStorage) sets the page theme and shows the matching codes; picture cards stay light with a note; inverted warnings collapse into one line per card.
- Measured: the first twin mirrored OKLab L, and "Mixed corners" (a red eye at ΔL 0.47) lost ZXing on the clean 6 px render, because mid-tones landed near the binarizer's threshold. Mirroring Rec. 601 luma, which is what the binarizer sees, fixed it: all 53 twins decode, as do the 70 light cards. OKLab contrast never drops under the luma mirror and grows for mid-tones (0.44 → 0.59).
- Decisions: the twin keeps scanner luma, not OKLab ΔL, so a twin scans like its palette; the check's OKLab contrast is then more lenient on the dark side, which is safe because the luma gap is the light code's. Pictures don't get twins until inverted halftones are measured (ROADMAP).
- Checks: unit test (polarity flips, luma mirrored, OKLab contrast doesn't drop, alpha and hue held, unset tokens stay unset, dark palettes are their own twins); verify test that the twins of three hand palettes and the eight extracted ones check clean and scan (v1–v10); CLI tests for `--dark` and the gallery's variant counts. Headless Chrome screenshots of the gallery in both schemes.

## 20261026141235 · M5 · Dark palettes

- Landed: `PaletteOpts::allow_inverted` lets a dark source keep its polarity: a dark `bg` (the darkest low-chroma swatch at L ≤ 0.25, else a tinted near-black) and light inks, lightened at constant hue (`Origin::Lightened`). `Palette::from_css_with` / `from_html_with` take the options. `INVERTED_CONTRAST` = 0.70. `freeqrent_verify::Bar::inverted` reads inverted codes inverted, set by `for_report` from the inverted warning, and `scannable_after` follows it. CLI: `--allow-inverted` feeds extraction, `--palette-from-css sample-dark`, `--show-palette` reports lightening and adds `--allow-inverted`, `--verify` says "read inverted". Gallery: "Dark site palette" and "Dark picture palette" (70 families); scan sheet S67–S69 (the dark site and two inverted v1 codes at ΔL 0.70).
- Measured: plain ZXing finds no code in an inverted render. v1 codes (eight payloads × L/M/Q), light on backgrounds from L 0.04 to 0.28, read inverted: the blurred, noisy render fails at ΔL 0.66 on some backgrounds and passes on all from 0.68 (light backgrounds at L 0.85 failed at 0.66 too, on that hue). So inverted extraction keeps 0.70.
- Decisions: a source is dark by its marked background (CSS) or its share-weighted mean lightness below 0.5, not by needing a near-black swatch: moody pictures rarely have one, and the light side already falls back to a tinted near-white. Of the two wallpapers, the cloud city goes dark and the wolf (mean L 0.56) stays light. Light sources are unchanged by the option. Dark-scheme CSS rules are still skipped; reading them, and inverted halftones, went to ROADMAP.
- Checks: unit tests (a dark image keeps its polarity, a dim one gets a tinted near-black, a light one is unchanged); every corpus image and site extracted with the option checks clean apart from inverted warnings and scans on Dots (v1–v10), finding exactly the two dark sources; CLI test that the printed flags reproduce the dark palette's SVG; `palette_parse` fuzz target covers the inverted path (457k runs clean). The gallery's 70 cards all decode.

## 20261026134309 · M5 · Gallery colors

- Landed: the gallery page's palette, through impeccable colorize. A fluorescent lime header band (the name reads as "fluorescent") with a bigger title and the payload in monospace; green-tinted neutrals in place of the grey-blue ones, light and dark; hot pink only for the replay button's hover and focus ring. Each verdict and warning leads with one small module: lime when it decodes, amber for a warning, red when it doesn't (`class="verdict failed"`). Warnings are muted text now instead of orange, since most cards carry one. Titles keep a 28 px height so cards with and without a replay button line up. `docs/PRODUCT.md` records the design context (users, personality, anti-references) for later design work.
- Measured: headless Chrome screenshots in both schemes, with the two wallpapers: all 68 cards decode, as before.
- Decisions: the page stays out of the codes' way: one loud color, at the top, away from any code. Every color is OKLCH, with no pure black or white. Card markup is unchanged apart from the failed class, so the commands still read as plain text.
- Checks: existing gallery tests pass unchanged.

## 20261026130519 · M5 · Cut-loose logo frames and the Spin intro

- Landed: `Intro::frame(LogoIntro)` and `Intro::frame_timing(LogoTiming)` cut the logo's frame loose from the logo's intro: the frame plays its own intro at its own timing, and the plate and logo play theirs as if they had no frame. The code's stagger makes room for both. `LogoIntro::Spin` (600 ms): a quarter turn in, from 90%, opaque by 40%; with a frame, the frame turns and the logo fades in inside it. CLI `--logo-intro spin`, `--logo-frame-intro`, `--logo-frame-timing`. Gallery: the Shrink card (scan sheet S63) now has its ring draw in after the Shrink, the picture-palette Ink card's stamp frame spins in with the code, and a new Spin card comes last among the logo cards (68 families; the sheet gains S66, and earlier ids keep their cards).
- Measured: scannable from 500–750 ms of 1200 for six cut-loose pairs on v5 and v10; Spin alone 500–600 After, 700–750 With, 800–900 Before, in line with the other logo intros.
- Decisions: Spin uses the intro's own ease-out and no overshoot (impeccable animate: no bounce or elastic); the turn's fast part happens while it is still fading, so what you see is the slow settle. Keyframes that turn write `rotate()` in each rule so browsers interpolate the angle. Reduced motion still stops everything. Default documents are unchanged: the new fields reach the ID prefix only when set.
- Checks: a unit test of the cut-loose timing; verify tests that every frame intro × timing over Shrink, Ink and no logo intro (Settle, Iris, Develop; ring and brackets) ends on the static code and scans, and that six pairs scan before they end; `LogoIntro::ALL` grows, so the existing logo intro tests cover Spin; a CLI test of the flags.

## 20261026121853 · M5 · Pictures break up in intros

- Landed: group intros (Settle, Ripple, LockOn, Assemble) cut a picture into 3 × 3-module tiles staggered like modules, instead of moving it as one piece. Each group's strokes are plan layers of their own; in the SVG they share one animated group (`Element::joins`, `Motion::joined`), so a six-color art code animates 12 groups, not 281 strokes. Two art gallery cards (Assemble, Ripple; 67 families, all decode).
- Measured: scannable from 750–850 ms of 1200 on a v10 picture in mono and four-color ink; static picture and last frame pixel-identical for every preset (existing test); no animated-element warning.
- Decisions: tiles on module edges (no seams, and clarity still pulls toward each module); Develop keeps whole layers, since it is about the picture developing as one.
- Checks: a verify test that the picture lands in all 12 groups with 12 animated wrappers and scans before the end.

## 20261026115722 · M5 · Gallery replay button off the code; art mode capture

- Landed: the gallery's replay button sits beside each card's title instead of on the code's corner, where it covered modules. The gallery's picture cards use clarity 0.5 and the sparse grid (the dense-grid card 0.75).
- Measured: a harsher bar, close to a phone camera (whole code 160–400 px, one or two blurs, noise, ZXing), separates settings the bench passed alike. With two wallpapers the art defaults decoded 1 time in 10, clarity 0.5 on the sparse grid 6, 0.75 on sparse 8–9; bands, ECC H and ink made no difference. The picture cards went from 0–1 in 10 to 4–7 (the dense grid stays at 2; it needs a bigger print), and the plain picture-palette cards decode 9–10.
- Decisions: library defaults unchanged; the clarity default is a choice for after phone results (ROADMAP).
- Checks: the gallery test follows the cards' new flags.

## 20261026114047 · M5 · Picture gallery cards

- Landed: eighteen picture cards in the gallery (65 families, all decode): art mode (mono, color, picture palette, dense grid), halftones, palettes and linear and radial gradients from a picture, and pictures with framed logos, Shrink, Draw, Ink and Develop intros and the turn, glint, spin, flip, shimmer and breathe idles. `--gallery-picture FILE` (repeatable) supplies the pictures, `sample` otherwise; `--palette-from-image sample`.
- Measured with two of the user's wallpapers (a wolf under a moon for art mode, a city of clouds for color; not in the repository): all 65 cards decode. The wolf and a birds-on-a-branch picture are muted, so extraction gives only `bg` and `fg`, even at 12 clusters; the city gives a blue `finder.eye` and a separate red `logo.frame`, both darkened to L 0.31. A framed logo at the default 0.2 doesn't fit a picture's 0.40 budget (refused, as it should be), so picture logos use 0.12; halftones need a tracking grid to get a version big enough to show the picture.
- Decisions: pictures come in by flag rather than being committed, so the cards work with anyone's images and the repository holds none; the scan sheet's ids stay as they are.
- Checks: the gallery test covers the default (sample) and a given picture.

## 20261026105648 · M5 · Thicker frames, frame colors, Shrink, spin and flip

- Landed: frame defaults Ring 0.8, Beads 0.9, Stamp 0.9, Brackets 0.8 (were 0.45–0.7), growing in proportion for logos wider than 8 modules (`FRAME_REFERENCE`, up to 2.5); `frame_width` up to 2.5; `Logo::moon_size` for the Orbit (default 2.4, `DEFAULT_MOON`, three times the old moon, 0.4–4; the frame width is now the Orbit's line, default 0.4). Palette extraction sets `logo.frame`: a second accent apart from `fg` and the eyes, else the eyes' accent. `LogoIntro::Shrink` (from as wide as the code, hold to 15%, then down over the whole intro, with the code). `Idle::LogoSpin` and `Idle::LogoFlip` (every 8 s, 1.2 s and 1 s, ease-in-out quart sampled into keyframes; together half a loop apart), on a new `LayerRole::LogoArt` drawn inside the plate's group and clipped to the window; `Property::ScaleY`. CLI: `--logo-frame-width`, `--logo-frame-color`, `--logo-moon`, `--logo-intro shrink`, `--idle logo-spin|logo-flip`; five gallery cards (47 families, all decode), scan sheet S61–S65.
- Measured: every frame at width 0.1 and 2.5 with moons 0.4 and 4 scans on the largest logo; the largest dark logo with turn, glint, spin and flip together decodes every 100 ms through the spin and flip (rqrr too); Shrink is scannable from 700–750 ms of 1200, like no logo intro.
- Decisions: spin and flip move only the content, so they can't touch a module and need no round frame; the art nests in the plate's group so a Shrink scales it with its window. Keyframe lists that turn or flip state every transform function in every rule, so browsers interpolate angles rather than matrices. Shrink ignores `LogoTiming`. Following impeccable's animate guidance: no bounce, ease-out for the entrance, in-out for the loops, reduced motion stops them all. Fixed in passing: a layer with both an intro and an idle track had its CSS selector and delays written twice. Snapshots unchanged (none has a frame).
- Checks: core tests for frame growth, set widths and moons, Shrink's start scale, spin and flip tracks and frames, and the second-accent palette; verify tests for width and moon limits, spin and flip scanning; a CLI flag test. The intro tests pin small codes, so their Orbit gets a 0.8 moon.

## 20261026102223 · M5 · Logo sizes, frames, logo intros and idles

- Landed: `LogoSize` (Small/Medium/Large; `Largest` grows to the budget's limit, at least 0.26) and `ScanReport::logo_scale`; `LogoFrame::{Ring, Beads, Stamp, Brackets, Orbit}` with `frame_width` and a `logo.frame` token, inside a plate grown to hold them, with the logo clipped to the frame's window; `LogoIntro::{None, Reveal, Stamp, Draw, Lock, Ink}` and `LogoTiming::{After, Before, With}` on `Intro`, stacking with any preset; `Idle::LogoGlint` and `Idle::LogoTurn`; `Property::Rotate` and `Property::Draw`, `PlanLayer::outline` and `PlanLayer::opacity`; `RenderError::TurnNeedsRoundFrame`. CLI: `--logo-size`, `--logo-frame`, `--logo-intro`, `--logo-timing`; fourteen logo gallery cards (42 families, all decode), appended to the scan sheet as S47–S60.
- Measured: the largest affordable dark logo with each frame, on each plate shape, L–H × v4/v8/v15, scans at the full bar; logo idles decode at every eighth of a turn and through the glint. Time to scannable with a logo intro: After 500–650 ms, With 700–750, Before 750–900 (of 1200).
- Decisions: Turn only on round frames (a turning square leaves the plate); the Orbit idle from the options list became Turn on an Orbit frame; Reveal + After keeps documents byte-identical (a hand-written `Debug` for `Intro` keeps old ID prefixes), and every snapshot is unchanged. Track ends are now rounded instead of lengths, so `Before` can't run 1 ms past the intro.
- Checks: 7 new verify tests (`logo_frames.rs`), 5 core unit tests, a CLI flag test; the intro tests give the logo idles an Orbit-framed logo.

## 20261026100651 · M5 · First device results

- A Pixel 10 XL (built-in camera, which reads codes through Google Lens) read all eight v1 contrast cards of the scan sheet (ΔL 0.60–0.66 on bg L 0.85 and 0.95); the bench's blurred, noisy render had failed six. Decision: no lightness-aware warning in `check`; `EXTRACT_CONTRAST` stays 0.66 until an iPhone result is in (ROADMAP).
- Still to record: the other 38 cards, and iPhone Camera, WeChat and a ZXing app.

## 20261026095000 · M5 · Develop intro and the scan sheet

- Landed: `Preset::Develop` (opacity only, whole layers: the picture to 35% by 45% of the intro, then everything resolves; data modules play the picture on plain codes). `--intro develop`, a Develop gallery card (28 families, all decode). `--scan-sheet FILE`: 46 cards (gallery families, art mode per grid, ink and ECC, pictures with a logo and without steering, v1 contrast probes), each payload naming its card, per-device verdicts saved in the browser and exported as Markdown.
- Measured: Develop is scannable from 650 ms of 1200 everywhere tested (plain v5–v25, halftone, art on standard and dense grids). Bench verdicts on the sheet's v1 contrast cards: on L 0.85 none passes the degraded render up to ΔL 0.66; on L 0.95 from 0.64.
- Not done: the device scans themselves. They need a person with phones; until they're recorded M5 isn't closed.
- Checks: Develop joins every preset loop (static state, last frame, scannable before the end, halftone intros); a CLI test for the sheet.

## 20261026093447 · M5 · Art mode, tracking grids, CLI

- Landed: `TrackingGrid::{Sparse, Standard, Dense}` and `QrBuilder::tracking_grid` (a version range; `encode_text_for` picks the smallest that affords the style); `Style::art(halftone)` (picture, Outline, dotted timing). CLI: `--halftone`, `--art`, `--ink`, `--bands`, `--clarity`, `--clarity-map`, `--fit`, `--focal`, `--priority`, `--no-steer`, `--tracking-grid`; `--check` prints steering; a procedural `sample` picture; Halftone and Art mode gallery cards (27 families, all decode).
- Measured: art mode passes the full bar on every grid × L/M/Q × mono/color × two pictures × short and long URLs; 31–79% of modules steerable, 64–87% follow the picture, Outline ≤ 40% of the budget. A long URL on `Standard` at M lands on v17, not v14.
- Decision: `--art` implies the standard grid unless `--version` pins one; picture options without a picture are a usage error.
- Checks: 2 verify tests (72 art codes; smallest-version picking), a CLI test for the picture flags; the gallery test counts 27.

## 20261026092854 · M5 · Halftone sub-cells

- Landed: `Style::halftone` now draws the picture: 3 × 3 sub-cells per data, ECC and remainder module, the center carrying the module, the rest Floyd–Steinberg-dithered from the picture (area-weighted, centers included). `Ink::Mono` (`fg` over `bg`) and `Ink::Color { colors }` (the picture's colors clamped into dark and light bands, k-means per band); `Halftone::bands`; `Clarity::Uniform | Map`; `HALFTONE_DAMAGE_BUDGET` (0.40) for logos and Outline on picture codes. Output is stroked rows in fifths of a module inside a nested viewBox; plans carry `color`, `cells` and `stroke`; group intros move the picture as one piece.
- Decisions (measured): a 0.6-wide center (even 3 × 3: 118/150 failed at 4 px/module; half-module: rqrr missed 2–18 of 216 off-center); sub-cells squeezed to [0.2, 0.8] (unsqueezed every code failed the degraded render); clarity 0 by default (it all passed); 40% budget (50% left 3/216 rqrr misses with a logo); color bands 0.28/0.94.
- Decision: strokes instead of rectangles halved the paths (v20 mono 65–115 KB, under the 150 KB target; color 140–270 KB). Linear-light OKLab conversion took a v20 render from 114 to 35 ms.
- Checks: 7 core unit tests (centers carry modules, strokes cover exactly their cells, bands hold, plan JSON), a halftone snapshot, 6 verify tests (5 pictures × v5–v27 × L/M/Q × mono/color at the full bar; logos at every size 4–12 px with rqrr; 8 style combinations; size; every preset's static and last frame equal the plain code).
- Follow-up: palette fades on strokes, timing hidden on the picture, smaller color output (ROADMAP).

## 20261026081347 · M5 · Free-bit solver and module steering

- Landed: feature `halftone` (default on, no deps) with `Halftone` (picture, `Fit::Cover|Contain`, focal point, priority map, `steer`) and `Style::halftone`. The free-bit solver: per Reed–Solomon block, effect vectors for every bit after the terminator, elimination in priority order, all 8 masks scored from one elimination. `QrBuilder::encode_text_steered`; `encode_text_for` steers when the style has a picture. `ScanReport::steering` (steerable, code and matched modules).
- Decision (measured): targets are the picture's lightness squeezed into [0.2, 0.8] before dithering. Unsqueezed, flat areas came out solid and 29% of 132 steered codes failed the blurred, noisy ZXing render (hundreds of module errors inside the flat areas: ZXing's 5 × 5-block threshold sits at a flat area's own level); from 0.15 up none failed. Light pinholes every 4 modules weren't enough.
- Decision: steering never boosts the ECC level; Outline rings are wanted light first, which took v7–v14 Outline from 0.55–1.44 of the damage budget to 0–0.44.
- Checks: solver unit tests (payload bits untouched, every block still valid RS, sparse wants always met, forced masks, determinism); 4 verify tests, including five synthetic pictures × v2–v27 × L/M/Q/H at the full bar with matches of 67–90% at L/M (about 50% unsteered). 0.7–46 ms per steered code in release.
- Next: the halftone renderer (§7.7 B).

## M4 complete · 2026-10-26

Palettes: OKLab k-means extraction from pixels, CSS/HTML parsing with role hints, `freeqrent-image`, CLI flags. Waves 20261026073538, 20261026074436, 20261026075708.

## 20261026075708 · M4 · freeqrent-image and CLI palettes

- Landed: the `freeqrent-image` crate (`decode`/`decode_with`, PNG through zune-png and JPEG through zune-jpeg behind default features, every PNG color type, 16-bit stripped to 8, `Limits` checked after headers and before allocation). CLI `--palette-from-image`, `--palette-from-css` (`sample`, `-`), `--palette-from-html` (`-`), `--palette-clusters`, `--palette-contrast`, `--show-palette` (swatches, origins, and reproducing flags); explicit tokens override extracted ones. A "Site palette" gallery card (22 families).
- Decision: the decoders' own size caps are lifted so every oversized image is reported as `TooLarge` by our check, not as a decoder message.
- Checks: round trips through the `png` and `jpeg-encoder` crates; CLI end to end (the printed flags reproduce the same SVG byte for byte); contact sheet of three extracted site palettes rendered with resvg and reviewed. The gallery's 22 families all decode.

## 20261026074436 · M4 · Site palettes from CSS and HTML

- Landed: `Palette::from_css` and `Palette::from_html` (theme-color, `<style>`, `style` attributes), a tolerant scanner with selector and property weights, role hints from properties and custom-property names, `var()` resolution (including `hsl(var(--x))`), dark-scheme rules skipped. The role assigner is now shared: role hints win where present, the pixel rules apply otherwise. `palette_parse` fuzz target with seeds, in CI.
- Decision: the accent may sit ΔE 0.06 from `fg` (was 0.10). Brand blues and teals darkened to pass landed at 0.093 and were dropped.
- Decision: no `--palette-from-url`. The CLI won't fetch (an HTTP client would pull TLS into the CLI's tree); it reads a file or stdin instead. See ROADMAP.
- Fuzzing found two bugs, both fixed and kept as regression tests: an out-of-bounds slice on a stray `=` before a multibyte character, and out-of-memory from `var()` chains that fan out (now capped at 256 visits per declaration). Then 3M runs were clean.
- Checks: five hand-written site styles (classic, design tokens with a dark scheme, dark-first, brand HTML page, colorless) check clean and scan with Rounded modules on v1–v10.

## 20261026073538 · M4 · Image palettes

- Landed: `palette-extract` feature (default, no deps) with `Palette::from_image(&Rgba8Image, PaletteOpts)`: alpha-weighted box downsample to ≤ 64×64, seeded weighted k-means++ in OKLab, role assignment for `bg`/`fg`/`finder.eye` with darkening at constant hue, and a `PaletteReport` (swatches, choices, origins). `Rgba8Image` in the core, always available.
- Decision: extraction's minimum contrast is 0.66, not 0.60. Measured: v1 codes on backgrounds from L 0.80 to 0.95 failed ZXing on the blurred, noisy render up to ΔL 0.64 (every v1 payload tried, none from v2 up); near-white backgrounds pass at 0.60. Vivid colors (chroma > 0.12) never become `bg`; a saturated green background picked from a hue wheel was what exposed this.
- Finding: `Style::check`'s 0.60 warning line has the same v1 gap for hand-set palettes on darker backgrounds. Not changed here; see ROADMAP.
- Checks: eight synthetic sources × three option sets check clean and scan (Square, Dots; v1–v10); extraction and render are deterministic.

## M3 complete · 2026-10-26

Animation done: intros as data (`AnimationPlan`, `to_json`, `render_frame`), CSS keyframes in the `@supports` block that end on the finished code, a grouping engine of whole pieces that keeps the static state pixel-identical, seven presets plus the logo reveal, triggers, reduced motion, palette shifts and theme transitions, and three idle loops. `Develop` moves to M5 with halftone. Waves 20261025233019, 20261025234738, 20261025235601.

## 20261025235601 · M3 · Palette transitions and idle loops

- Landed: `Intro::palette_from(&old)` (an 8-stop OKLab fade per changed solid token, linear between the stops, 600 ms quart), `Style::theme_transition(ms)` (opt-in `transition: fill`, off under reduced motion), `Palette::to_css_vars()`, `Style::idle` with `Idle::{FinderPulse, Shimmer, Breathe}` (endless, fill-mode none, start at the intro's end, sine ease), `LayerRole::Shimmer`, `Warning::MotionContrast`, and fill evaluation in frames (sRGB between the stops, as browsers do). CLI `--from-token`/`--from-fg`/`--from-bg`, `--idle`, `--theme-transition`. Gallery: 21 families, all decode.
- Decisions: linear OKLab lightness keeps contrast between the endpoints' values, so the draft's darker-midpoint routing was dropped. Opposite-polarity shifts warn instead, since nothing can cross them while keeping contrast. Breathe drifts only away from the ink. The theme transition is opt-in, so static output is unchanged. Tokens with a gradient or a different alpha swap at once (§6.5, §8.3 revised).
- Checks: 5 new core unit tests (fade CSS and frames, theme transition, Breathe direction, idle timing and band rest position, CSS vars); `tests/intros.rs`: static state pixel-identical for a shift, a theme transition and each loop with and without Ripple; a same-polarity shift scans at every 25 ms frame (v1–v25) with no warnings; an opposite-polarity shift warns; 720 frames through each loop decode. The two intro snapshots changed in their prefix only (the hash now covers idle loops and transitions).

## 20261025234738 · M3 · The core intro presets

- Landed: `Ripple` (center outward, from 80% about the code's center), `LockOn` (rings close in from 135%, eyes pop at 150 ms, then the rest settles), `Assemble` (seeded 1.5–3 module offsets), and the mask reveals `Sweep` (soft diagonal), `Raster` (crisp top-down, left-right for vertical bars) and `Iris` (soft circle). Plan gains `Target::{Layer, Reveal}`, `Reveal { shape, feather, layers }` and `Property::Reveal`. Each preset has its own default ease and stagger. CLI `--intro` takes every preset. Gallery: 19 families, all decode.
- Decisions: the stylesheet applies the reveal mask (an attribute mask shifted resvg pixels by up to 2 levels even fully open), so the static state stays exact. LockOn scales its rings instead of the spec's dashoffset draw-on, which can't keep every ring shape exact (§8.3 revised). `Develop` waits for halftone (M5).
- Checks: 3 new unit tests (reveals masked only through CSS, LockOn timeline, Assemble offsets); `tests/intros.rs`: 7 presets × 3 shapes × 2 frames × 2 versions plus logos, pixel-identical to the plain style and to the last frame; 7 presets × 5 shapes scan; time to scannable at 1200 ms, v1–v25: Settle 600–800, Ripple 600–900, LockOn 700–850, Sweep 300, Raster 450–700, Iris 200–350, Assemble 650–750 ms. New snapshot `sweep_reveal_with_logo`. Settle's snapshot changed in its prefix only (the intro's hash input gained the optional ease).

## 20261025233019 · M3 · AnimationPlan, grouping, Settle

- Landed: `animate` feature (default on): `Intro` (preset, whole-intro `duration_ms`, `delay_ms`, `Ease` Quart/Quint/Expo/Custom, `StaggerOrder` Radial/Linear/Diagonal/Random/Polar, 2–16 `groups`, `Trigger` Load/Hover/Class, `logo_reveal`), preset `Settle`, `Style::plan` → `AnimationPlan` with a hand-written deterministic `to_json()`, and `Style::render_frame(&qr, t)`, which evaluates the plan to a still. The writer now goes through one element list, so static output is byte-identical (all snapshots unchanged). `freeqrent_verify::scannable_after`. CLI: `--intro`, `--intro-ms`, `--stagger`, `--ease`, `--groups`, `--trigger`, `--frame-at`, `--plan`. `--verify` reports when an intro becomes scannable. Gallery family "Settle intro" (16, all decode), with click-to-replay.
- Decisions: groups are made of whole pieces (4-connected regions, single dots, finders per corner) instead of splitting Liquid regions, so the static state is pixel-identical to the un-animated style and seam-free. The largest region was measured at 1,366 modules (v40). Keyframes leave out their end, and all animation CSS sits in the `@supports` block. Shared rules, with per-element delay and origin. Reduced motion is scoped to a root prefix class. No serde: the user chose `to_json()` (spec §5/§8.5 revised).
- Checks: 8 animate unit tests (easing, partition, regions, timing, last frame, CSS placement, escaped class trigger, JSON); `tests/intros.rs`: 61 shape × frame × order × version cases, plus a logo, pixel-identical to the plain render and to the last frame, all five shapes scan; Settle readable from 600–800 ms of 1200 (v1–v25). Release render v10 Liquid + Settle 0.48 ms (target < 5 ms), v40 3.95 ms. New snapshot `settle_intro_on_dots`. The browser extension wasn't connected, so the motion was reviewed from `render_frame` contact sheets.

## 20261025223145 · M2 · Logos with an error-correction budget

- Landed: `Logo::svg` (allowlist re-serializing sanitizer: tokenize, keep allowlisted elements/attributes as parsed values, fold `.class` rules and `style` into attributes, `url(#id)`/`#id` references only, prefixed IDs, bounded `use`) and `Logo::raster` (signature-checked, base64 `data:` URI). Options `scale`, `shape` (Square/Rounded/Circle), `backdrop`, `padding`, `clear_modules`. Whole-module excavation; finders, timing, format/version and the bottom-right alignment pattern are off limits, other alignment patterns under the plate are dropped whole. `RenderError::LogoTooLarge { max_scale }`; `QrBuilder::encode_text_for` grows ECC then version until the style fits. Fuzz target `logo_svg` with committed seeds. CLI `--logo FILE|sample` and five logo options; the CLI and each gallery family encode for their style.
- Decisions: a logo-covered codeword counts as damaged whatever its value (a logo can read either way), sharing the M1 per-block 60% budget with Outline; validation when a `Logo` is built, so `Style` stays infallible. Measured: the largest affordable logo, dark with no plate included, scanned at the full bar for L/M/Q/H × v2–v40 × three shapes.
- Checks: 9 sanitizer + 5 logo + 1 writer unit tests; `tests/logos.rs` (4 ECC × 4 versions × 3 shapes × plate on/off at `max_scale`, fitting, PNG logo, logo with Liquid/dots/round frame/kept modules); new snapshot `circle_logo_on_liquid`; 2.07M fuzz runs clean after fixing one idempotence bug it found (text of XML-forbidden characters became an empty node). Gallery: 15 families, all decode (Outline now fits at v3/Q, the logo at v5/H).

## M2 complete · 2026-10-25

Liquid, round frames and logos done: contour-traced Liquid with filled inner corners, `Frame` (square, rounded, circle with seeded filler and ring, none) on a shared canvas layout, logos (sanitized SVG or raster) excavated within the per-block ECC budget, and `encode_text_for` to grow a code until its style fits. Waves 20261025221811, 20261025222326, 20261025223145.

## 20261025222326 · M2 · Frames and round codes

- Landed: `Frame::{Square, RoundedSquare(r), Circle { filler_density, ring }, None}`, `FrameRing::{None, Solid, Dashed}`, `Style::seed` with SplitMix64 (default seed: FNV-1a of the modules). A canvas layout every stage reads from. Round codes: the quiet-zone square inscribed in a circle, seeded filler in the cells between (whole cells only, 2-module halo beyond the finders' quiet zones), a filled annulus or dashed ring, a background disc. CLI `--frame`, `--frame-ring`, `--seed`; gallery "Round".
- Decisions (measured): the quiet zone is the code–filler gap, so §7.6 holds; filler as dark as data at density 1 with qz 2 passed the full bar on 60 codes (v1–40), so filler and ring aren't contrast-checked. Square frames leave the prefix hash alone (no output change for M1 styles).
- Checks: 4 scene + 1 writer + 1 rng (reference sequence) unit tests; `tests/frames.rs` (3 densities × 3 rings × 3 shapes × qz 2/4, dark filler, rounded square, none) on the payload set; new snapshot `round_frame_with_dashed_ring`, existing snapshots unchanged.

## 20261025221811 · M2 · Liquid modules

- Landed: `ModuleShape::Liquid { smoothness }` (0–1): contour tracing on the module lattice (dark on the right, so holes wind backwards and nonzero fill suffices; diagonal touches turn right and stay separate blobs), each corner cut by a quadratic with the vertex as control, which rounds convex corners and fills concave ones. `Path::quad_to`. CLI `--shape liquid[:s]` (default 0.8) and a gallery family.
- Decision: one corner rule for convex and concave corners instead of separate fillet geometry; reach is `smoothness / 2`, so a unit edge's two corners never overlap.
- Checks: 4 geometry unit tests (outline, fillet, diagonal split, hole winding); Liquid 0/0.5/1 in the shape and palette round trips; a probe of 168 codes (v1–40 step 3, ECC L and H, smoothness 0.5 and 1) passed the full bar, rqrr and the degraded render included. New snapshot `liquid_with_rounded_finders`; gallery now 13 families, 12 decoding. Release render v10 0.29 ms, v40 2.1 ms (352 KB).

## 20261025214510 · M1 · Scan boxes: finder, alignment and timing styles

- Landed: `FinderStyle` (rings Square/Rounded/Squircle/Leaf, eyes Square/Rounded/Circle/Squircle/Leaf, per-corner overrides), `AlignmentStyle` (Match/Own × None/Accent/Outline), `TimingStyle` (Plain/Dotted/Dashed). `QrMatrix::codeword_map` (verified by rebuilding every RS block from the modules) and a per-block damage budget for cleared modules (`DAMAGE_BUDGET` 60%, `ScanReport.ecc_budget_used`). `freeqrent_verify::{Bar, verify_style}` hold each style to the bar its own report implies.
- Decisions (measured): dropped the `Circle` ring (~1/200 clean ZXing misses from v15), finder `Rounded` capped at 2.5, dropped the `Diamond` eye (ZXing diagonal check) and `Dashed` ring (clean v40 misses); any non-square ring warns `RoundedFinder` (rqrr can't read even r = 0.25). Outline is refused v7–v14 at every ECC; it's mostly for art mode.
- Checks: 72 unit + 13 verify tests (36 ring × eye pairs, 40 alignment combos, timing × shapes, Outline on every budget-fitting version × ECC, a payload sweep for round rings at v15/25/40).

## 20261025212852 · M1 · SVG writer, module shapes, verify crate

- Landed: `Style` (module shape, palette, quiet zone, inverted opt-in, minify, title/desc/label, id prefix) with `render`, `render_to` (any `fmt::Write`), `render_io`, and `check` → `ScanReport { errors, warnings, min_contrast }`. Shapes `Square { gap }`, `Rounded`, `Dots`, `Bars`; integer path geometry with relative commands. Finders and alignment patterns drawn solid on their own layers and tokens. New crate `freeqrent-verify`: resvg rasterization, ZXing (`rxing`) + rqrr decoding, four renders (4/6/10 px/module, and blur + noise at 8).
- Decisions (all measured): resvg paints black for `var()`/`oklch()` outside `@supports`, so attributes carry hex and the token variables live in a prefixed `<style>@supports(…)` block; warning threshold raised to ΔL 0.60 (ZXing misses soft, noisy captures below it, finder eyes first); `Square.gap` capped at 0.25; alignment patterns never use the module shape (dots broke rqrr from v5 up). rqrr judges clean renders only.
- Checks: 62 unit + 6 verify tests (10 shapes, 4 quiet zones, 9 palettes, each at v1/v5/v10/v25 under every render); release render v10 0.08–0.29 ms.
- Follow-up: `Custom` shapes and smaller dot output moved to ROADMAP.

## 20261025211731 · M1 · Colors, tokens, contrast

- Landed: `Color` (hex, `rgb()`, `hsl()`, `oklch()`, `oklab()`, named, `transparent`) with OKLab conversion and chroma-reducing gamut mapping; `Paint` (solid, linear and radial gradients with CSS stop fix-up); `Palette` with the §6.1 token set, per-corner finder tokens and the fallback chain; `Palette::contrast` (OKLab ΔL, compositing, worst point along gradients, polarity). Fuzz target `color_parse`.
- Decisions: color strings are parsed and re-serialized in canonical form, never copied into output; own `f64` `pow`/`cbrt`/`sin`/`cos` because stable `core` lacks them (also keeps math identical across platforms).
- Checks: 49 unit tests (OKLab against Ottosson's reference values, sRGB → OKLab → sRGB over a 18³ grid); bare-metal build; 27.7M fuzz runs clean after fixing one panic it found (byte slicing across a multi-byte char in the gradient prefix check).

## M1 complete · 2026-10-25

Static styles done: CSS colors and OKLab contrast, token palette with gradients, streaming SVG writer (hex attributes plus a prefixed `@supports` token layer), Square/Rounded/Dots/Bars, finder/alignment/timing styles with per-corner overrides, quiet zone, `Style::check` with measured limits and a damage budget, `freeqrent-verify`, the `freeqrent` CLI. Waves 20261025211731, 20261025212852, 20261025214510, 20261025215711.

## 20261025215711 · M1 · Check completion, preview CLI, snapshots

- Landed: `TargetSize` (pixels or millimeters, whole symbol) with `SmallOnScreen`/`SmallInPrint` warnings; `freeqrent-cli` (binary `freeqrent`): style flags mirroring `Style`, `--check`, `--verify`, `--gallery` (twelve style families with the reproducing command and verdict), exit codes 0/1/2; `insta` snapshots of five whole documents; pretty mode nests `<defs>` children.
- Decision: target size is a `Style` field, not a `check` argument, so styles stay plain data. The CLI's `verify` feature (default on) keeps resvg/rxing optional.
- Checks: 73 core unit + 5 snapshot + 9 CLI tests (6 end-to-end on the binary); CLI builds without `verify`; gallery for `https://freeqrent.dev/menu` decodes 11 of 12 families (Outline is refused at v2 over the damage budget, and the page says so).

## M0 complete · 2026-10-25

Encoder done: v1–40, L/M/Q/H, numeric/alphanumeric/byte/Kanji/ECI, exact minimal segmentation, roles, pinning, capacity report. Waves 20261025204222, 20261025205148, 20261025210004, 20261025210241.

## 20261025210241 · M0 · Verification: reference encoder, fuzzing, deny, CI

- Landed: `tests/reference.rs` (module-identical to `qrcodegen` for every version × ECC × mask, same automatic mask on 640 cases, mixed segments + ECI, ISO Annex I); `tests/golden.rs` fingerprints; `fuzz/` with `encode_text` and `encode_segments` targets (decode-back oracle); `deny.toml`; `scripts/check-core-deps.sh`; GitHub Actions CI (checks, bare-metal no_std build, MSRV 1.92, deny, 60 s fuzz smoke).
- Decision: mask penalty rules 1 and 3 rewritten as run-length scoring (qrcodegen's formulation), so auto mask selection has a known answer. Encoding got faster too (v10 ≈0.19 ms).
- Checks: 49 tests with all features; about 388k fuzz runs with no crashes; `cargo deny` clean; bare-metal `thumbv7em-none-eabihf` and Rust 1.92 builds pass.

## 20261025210004 · M0 · Kanji mode

- Landed: `kanji` feature with `Segment::kanji`, a Kanji state in the optimal segmentation DP, and a 6,879-entry JIS X 0208 table generated by `scripts/gen_kanji_table.py` (Python `shift_jis` codec). `Mode::Kanji` always exists so the enum doesn't change shape with features.
- Decision: `EciPolicy::Auto` now looks at the planned segments, not the text: ECI 26 only when a byte segment carries non-ASCII.
- Checks: ISO 7.4.6 example bits; `rqrr` returns Shift-JIS bytes matching Python's encoder for Kanji-only and mixed text, and Kanji text at full capacity in every count band. no_std builds with and without `kanji`.

## 20261025205148 · M0 · Minimal mixed-mode segmentation

- Landed: `Segment::optimal`, an exact shortest-path segmentation over numeric/alphanumeric/byte. `encode_text` uses it, planning once per count-width band. The single-mode `Segment::from_text` is gone; `EciPolicy::applies_to` replaces its ECI logic.
- Decision: track the position inside numeric triples and alphanumeric pairs as DP state instead of the usual fractional per-character costs, so the result is exactly minimal rather than approximately.
- Checks: DP equals an exhaustive memoized search on 8 handwritten and 300 random strings × 3 bands; mixed-mode round trips through `rqrr`, including a code that needs v10+.

## 20261025204222 · M0 · Workspace and encoder core

- Landed: Cargo workspace; `freeqrent` core (`no_std` + `alloc`, zero deps). Encoder for v1–40 × L/M/Q/H with numeric/alphanumeric/byte/ECI segments, RS + interleaving, function patterns, zigzag placement, 8 masks with ISO penalty scoring, `QrMatrix` with per-module roles, builder (version range/pin, ECC boost, forced mask, ECI policy), `capacity_report()`.
- Decisions: `ModuleRole` gains `DarkModule` and `Remainder`; ECI 26 only for non-ASCII text by default; `boost_ecc` on by default; feature flags beyond `std` get declared only when they do something.
- Checks: 24 unit + 7 round-trip + 2 doc tests. `rqrr` decodes every version × ECC at full capacity, every forced mask, mixed segments, UTF-8 with and without ECI, and pixel renders v1–40. Release: v10 encode ≈0.24 ms, v40 ≈2.5 ms.
- Next (M0): minimal mixed-mode segmentation, Kanji feature, known-answer vectors, `cargo fuzz`, `cargo deny`.

## 20261025203745 · pre-M0 · Spec and project setup

- Landed: `SPEC.md` draft v0.3 (core features, animation presets, art mode, bindings design), MIT `LICENSE`, wave protocol, `ROADMAP.md`, `AGENTS.md`.
- Decisions: name freeQRent (`freeqrent` everywhere); Rust core first (Phase 1), bindings second (Phase 2); SVG and animated SVG output only; features 4 and 7 interpreted as styled finder/alignment/timing patterns and art mode (§7.2, §7.8).
- Next: M0, the in-house QR encoder.
