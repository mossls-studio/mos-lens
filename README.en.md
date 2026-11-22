# mos_lens — glass lens for EffectCraft

A thick circular glass disc pressed onto the frame: the center magnifies the
background, an adjustable-width bevel compresses the frame toward the rim, and
the outermost edge fades out with an adjustable feather. The glass carries
chromatic dispersion, a wet specular sheen, a Fresnel rim light and a separate
edge highlight.

A pixel effect: it rewrites the layer's pixels and never touches transform
properties.

| Field | Value |
| --- | --- |
| Effect ID | `mos.lens` |
| Name | mos_lens |
| Category | MOS Deform |
| Version | 1.1.0 |
| Author | MOSSLS |
| Plug-in ABI | 1 (`ec_api_version` = 1) |
| Manifest schema | 2 (parameter groups) |
| Render parameters | 21 f64 (17 UI parameters; point/color are expanded) |
| Platform | EffectCraft desktop, effectcraft-cli |

## Install

The package is a single `mos_lens.wasm` with no dependencies.

1. **Install (recommended)**: Effect ▸ Install Effect Plug-in… and pick
   `dist\zh-zh\mos_lens.wasm` (or `dist\en-en\...` for an English UI).
   The file is copied into `%APPDATA%\EffectCraft\Plug-ins` and loaded on every start.
2. **Load once**: Effect ▸ Load Effect Plug-in… — only for the current session.
3. **CLI**:
   `effectcraft-cli script --eval "app.run('effect.plugins.load', {path: '…\\mos_lens.wasm'})"`

Uninstall = delete `Plug-ins\mos_lens.wasm`. A new version does not overwrite an
old file with the same name; remove the old one first.

`dist` contains four language packs:

```
dist/zh-zh/mos_lens.wasm   Chinese names + Chinese parameters (default)
dist/zh-en/mos_lens.wasm   Chinese names + English parameters
dist/en-zh/mos_lens.wasm   English names + Chinese parameters
dist/en-en/mos_lens.wasm   English names + English parameters
dist/mos_lens/             legacy alias (= zh-zh)
```

## Parameters

17 UI parameters; `Center` expands to x / y and `Tint` to r / g / b / a, so
`ec_render` receives 21 f64 values.

| # | Parameter | id | Type | Default | Range | Notes |
| --- | --- | --- | --- | --- | --- | --- |
| 1 | Refraction | `amount` | slider | 100 % | 0–300 | Total displacement; 100 % ≈ 2.3× center magnification |
| 2 | Lens size | `size` | slider | 60 % | 2–100 | Lens radius as a fraction of the short side |
| 3 | Center | `anchor` | point | (0.5, 0.5) | 0–1 | Disc center in normalized coordinates |
| 4 | Bevel width | `edge_width` | slider | 22 % | 0–100 | Bevel ring as a fraction of the radius; 0 = no bevel |
| 5 | Edge feather | `edge_feather` | slider | 12 % | 0–100 | Width of the outer fade; higher = softer edge |
| 6 | Dispersion | `dispersion` | slider | 12 % | 0–100 | R / B refraction difference, edge rainbow |
| 7 | Highlight | `highlight` | slider | 100 % | 0–300 | Wet sheen + sharp reflection |
| 8 | Edge highlight | `edge_highlight` | slider | 75 % | 0–300 | Separate bright ring on the steep bevel |
| 9 | Light angle | `light_angle` | angle | 135° | 0–360 | 0° = right, 90° = up (screen space) |
| 10 | Rim light | `rim` | slider | 45 % | 0–300 | Grazing-angle Fresnel, biased to the lit side |
| 11 | Frost | `frost` | slider | 0 % | 0–100 | Mixes a half-res blur and softens shading |
| 12 | Lens blur | `blur` | slider | 12 % | 0–100 | Blurs the refracted content inside the disc (shallow DOF / frosted glass); bevel and highlights stay sharp |
| 13 | Tint | `tint` | color | pale blue | — | Tints transmitted light only |
| 14 | Tint amount | `tint_amount` | slider | 0 % | 0–100 | Tint mix |
| 15 | Sampling | `sampling` | popup | Bilinear | 3 | Bilinear / Bicubic / Nearest |
| 16 | Edges | `edge_mode` | popup | Stretch | 4 | Stretch / Repeat / Mirror / Transparent |
| 17 | Mix | `mix` | slider | 100 % | 0–100 | Blend with the original |

When refraction, frost, lens blur and tint are all 0 and highlight / edge
highlight / rim are off, the effect returns the source untouched.

## Usage notes

- **Whole frame**: put the effect on an **adjustment layer** so everything below
  is composited first. On a single layer it can only move that layer's own pixels
  and large offsets get clipped at the layer bounds.
- **Standard magnifier**: drag `Center` onto the subject, `Lens size` 30–60.
  Refraction 100 % ≈ 2.3× center magnification; 140–200 gives a fisheye edge.
- **Thick glass block**: `Bevel width` 25–45, `Edge feather` 8–20,
  `Edge highlight` 60–100. Wider bevels squeeze the background harder; above 70
  the fold ring becomes obvious.
- **Frosted lens**: `Lens blur` 40–70 blurs the refracted content, `Frost` 20–40
  adds a little scattering; with both on, leave `Highlight` / `Edge highlight`
  near their defaults so the bevel and highlights stay crisp.
- **Acrylic**: `Tint amount` 15–30 with a pale blue/cyan tint, `Dispersion` 20–35.
- **Dispersion** 10–25 % looks natural; above 45 % is a stylized prism effect with
  clear RGB separation at the edge.
- **Edge feather** is the direct “melt” control: 0 = cut edge, 50+ makes the disc
  look like a puddle of thick glass with no hard outline.
- `Edges = Transparent` suits a lens on a transparent layer; with very large
  refraction the edge can sample outside the frame and show a transparent gap —
  keep `Refraction` below 120 in that setup.

## Algorithm

**1. Per-pixel analytic circular lens.** Replaces the half-res height field and finite differences with exact per-pixel analytic geometry in normalized radius `q = r / R`, eliminating stair-stepping and outside-disc leakage (`q ≥ 1`).

**2. Unified monotonic convex lens curve.** Center magnification and rim transmission share a single monotonic radial pull curve:

```
pull_raw = (0.58·q + bw·0.42·b_curve(q)) · amount · soft_k · disp_m
pull     = (0.90 · pull_raw) / (0.90 + pull_raw)
```

`b_curve(q)` smoothly raises peripheral refraction across `q ∈ [1 − (0.14 + 0.56·bw), 1]` without flipping the normal, fusing magnification and peripheral transmission seamlessly without a split inner/outer double ring.

**3. In-lens feathering.** `Edge feather` operates strictly inside the disc (`q < 1.0`). When feather is active, displacement eases smoothly to zero across `smoothstep((1 − q) / (0.78·feather))` while blur and lighting fade along the same mask without wide alpha ghosting, leaving everything outside untouched.

**4. Dispersion.** R uses `1 − ca` times the displacement, B uses `1 + ca`, and
G is the midpoint of the two samples. Only two samples instead of three: the
error of the midpoint approximation is invisible in 8-bit output at sane
dispersion values. When dispersion is on, the two chromatic samples stay
bilinear; only the main sample follows the `Sampling` option.

**5. Frost, soft refraction prefilter, and lens blur.** The source is downsampled 2× and blurred with four box passes, taking the maximum radius across `frost · 0.035 · min_dim · 0.5`, `blur · 0.045 · min_dim · 0.5`, and a gentle optical refraction prefilter `clamp(0.0042 · min_dim · 0.5 · min(amt, 1.5), 0.75, 2.8)`. When `blur > 0`, the refracted lens interior uses the blur layer uniformly; when `blur = 0` and refraction is active, the blur layer blends softly by `clamp01(0.15 + 0.55 q²)` to keep curved rim refraction smooth without excessive fine-detail aliasing; `frost` additionally blends globally and softens relief.

**6. Lighting.** Zero lighting outside the disc; inside, restrained analytic shading uses slope `0.72·q + bw·1.15·b_curve(q)`:

- soft dome sheen `(n·h)⁸ · smoothstep(2.2 q)` plus a smooth specular glint;
- directional Fresnel rim `(1 − invn)²`, biased toward the light;
- separate `Edge highlight`: a slender rim arc along the outer edge whose intensity does not blow out when `Edge feather` increases.

Additive lighting is attenuated by refracted luminance (`1 − 0.72·luma`) to prevent overexposed white rings on bright backgrounds.

**7. Output.** Blends inside the disc by the in-lens feather mask, clamps premultiplied RGB to `[0, a]`, and blends with the original by `mix`.

## Performance

The host runs plug-ins in a **wasmi interpreter**; the same kernel is roughly an
order of magnitude faster under Node/V8. Measured on this machine with V8
(Node 22.22.2, Windows 11), single frame of `ec_render`, excluding compositing
and PNG encoding:

| Resolution | Default | Strong | Soft edge | Wide bevel | Frost 60% | Bicubic | No light |
| --- | --- | --- | --- | --- | --- | --- | --- |
| 960×540 | 84 ms | 86 ms | 87 ms | 82 ms | 85 ms | 116 ms | 60 ms |
| 1920×1080 | 330 ms | 317 ms | 315 ms | 310 ms | 363 ms | 339 ms | 221 ms |

Dispersion 0 saves one sample; `Highlight / Edge highlight / Rim` all 0 skips the
entire lighting block (about 30 % faster); frost and lens blur share one
half-res four-pass blur layer, which is the most expensive option (plus one extra
sample), but both together still build it only once.

**Preview advice.** A full-resolution 1080p frame through the interpreter is not
real-time. Dropping the playback resolution to **50 %** (1/4 of the pixels) is the
single most effective lever; next is turning off frost / lens blur, setting
dispersion to 0, or switching from bicubic back to bilinear.

## Layout

```
src/lib.rs            Rust no_std kernel (ABI 1)
src/kit.rs            shared kernel: arena, std-free math, sampling, blur, gradients (frozen)
src/manifest.json     parameters and metadata (injected into the wasm data section at build time)
src/i18n.json         four-language overlay
build.js              localize manifest → cargo build → assemble dist
tools/test_wasm.js    fake-host self-test: ABI, checks, 11 samples, per-frame timing
tools/engine_check.jsx  real-engine smoke test: load → apply → render
dist/                 installable artifacts
```

## Development

```powershell
node build.js                 # build all four language variants
node build.js --variant=zh-zh # build one variant
node tools\test_wasm.js       # 960×540 samples + timing → tests\out
node tools\test_wasm.js --w=1920 --h=1080
node tools\test_wasm.js --wasm=dist\en-en\mos_lens.wasm
```

Real-footage comparison: convert an image to rgba8 at
`tests/assets/photo-960x540.rgba`, then run `node tools/test_wasm.js --card=photo`;
output goes to `tests/out/photo/`.

```bash
ffmpeg -i in.png -vf "scale=960:540:force_original_aspect_ratio=increase,crop=960:540" \
  -pix_fmt rgba -f rawvideo tests/assets/photo-960x540.rgba
```

The self-test covers: no wasm imports, API version, manifest id, `mix=0` returning
the source byte-for-byte, two renders with identical parameters being identical,
the default parameters changing enough pixels, the feather parameter actually
changing the frame, lens blur actually changing the frame, and all-zero effect
values returning the source.

Compile check (does not write dist; confirms no_std and no warnings):

```bash
MOS_MANIFEST_FILE=$PWD/build/manifest.zh-zh.json \
  cargo build --release --target wasm32-unknown-unknown --target-dir build/target
```

Real-engine smoke test (needs the EffectCraft CLI; not run automatically here):

```bash
effectcraft-cli script tools/engine_check.jsx
```

Output goes to `tests/out/engine/`.

## Known limitations

- Refraction is a gradient approximation of a 2D height field; there is no real
  ray tracing, total internal reflection or environment reflection. The sense of
  thickness comes from the bevel, highlights and dispersion.
- The bevel is a positive height bump, so a wide bevel folds the background into
  a compression ring; above `Bevel width` 70 the fold is obvious. That is the
  physical approximation, not a bug.
- The height field is half resolution. On an extremely steep bevel, high-frequency
  footage (fine grids, dense text) can still show mild stair-stepping and sample
  noise; on real photos it is essentially invisible.
- Dispersion uses two samples with G as the midpoint; above 60 % the green
  channel drifts slightly.
- Frost is a half-res blur blend, not a BRDF; at high `frost` values detail is
  flattened. Lens blur only affects the lens footprint; `frost` keeps its
  original whole-frame behaviour.
- Lighting is additive; on an almost pure-white background the rim still sits
  near 1.0, it just no longer blows out the whole bevel.
- `Edges = Transparent` with a large displacement can sample outside the frame
  and produce a transparent gap at the edge.
- Per-pixel cost is high; 1080p real-time preview is not practical — see the
  preview advice above.

---

## License

AGPL-3.0-or-later (GNU Affero General Public License, version 3 or later). See
`LICENSE` in the repository root.
