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
| Version | 1.0.0 |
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

**1. Dome height field.** With normalized radius `q = r / R`, the dome is
`h = 1 − q²`. The slope grows linearly with radius, so the whole disc pulls the
background toward the center; center magnification is about
`1 / (1 − 0.56) ≈ 2.3×`.

**2. Bevel.** Inside `q ∈ [1 − bw, 1]` a smooth bump `0.14 · 16 s² (1 − s)²`
(`s` = normalized position in the bevel) is added. The bump flips the normal at
the outermost rim, pushing samples outward and creating the compression ring of
a real lens; both ends have zero derivative, so the bevel meets the dome without
a crease. The amplitude is deliberately small: any higher and samples are pushed
off-frame, leaving a ring of folded flecks.

**3. Outer feather.** The height is multiplied by a `smoothstep` over the last
`feather` fraction of the radius, so the boundary reaches zero smoothly. At
least one grid cell of feather is kept to avoid a hard cut.

The height field is generated at **half resolution** (it is a low-frequency
surface, saving 4× the work) and bilinearly interpolated back to full
resolution. After computing gradients, a ~1.5 px low-pass is applied: a
half-res height field is piecewise linear, and a high-curvature bevel would
otherwise show concentric stair-steps. The low-pass smooths the normals.

**4. Gradient → normal.** The height field is replaced in place by `∂h/∂x`, with
`∂h/∂y` stored separately. At render time the gradient is read bilinearly:
displacement `d = (gx, gy) · disp`, normal `n = normalize(−gx·k, −gy·k, 1)`.
For the dome the gradient points outward, so samples are pulled toward the
center — the disc **magnifies**.

**5. Dispersion.** R uses `1 − ca` times the displacement, B uses `1 + ca`, and
G is the midpoint of the two samples. Only two samples instead of three: the
error of the midpoint approximation is invisible in 8-bit output at sane
dispersion values. When dispersion is on, the two chromatic samples stay
bilinear; only the main sample follows the `Sampling` option.

**6. Frost.** The source is downsampled 2×, blurred with four box passes
(prefix sums plus fractional edge interpolation, so the radius changes
continuously without integer steps), then sampled at the refracted coordinate
and blended with the sharp result. Frost also reduces highlight / rim and
flattens the relief, so the blurred layer does not keep a hard bright rim.

**7. Lens blur.** It shares the same half-res blur layer as frost but has its own
radius: `blur · 0.045 · min_dim · 0.5` (frost uses `0.035`). Only one layer is
built, with `max(frost_radius, blur_radius)`, and none at all when both are 0.
At render time the sharp image is sampled first (two chromatic samples with
dispersion); if `blur > 0`, r/g/b/a are replaced by the blur layer sampled at the
same displaced coordinate, so the whole refracted image inside the disc goes
soft. Outside the disc nothing changes, and the boundary fades with the outer
feather. Lens blur **does not** touch `sharp_k` / `soft_k`: normals, bevel,
highlights and edge highlight still come from the sharp gradient, so the content
blurs while the glass outline and speculars stay crisp.

The difference: `blur` makes the refracted **content** soft (shallow DOF /
frosted glass) with the radius controlling the amount, no proportional blend;
`frost` additionally mixes a little of the blur layer into the result for a
light scattering feel and softens the shading. They stack — `blur` 100 +
`frost` 50 is a heavily blurred frosted lens.

**8. Lighting.** Blinn half-vector:

- broad, faint wet sheen: `(n·h)³²`;
- sharp reflection: distance in slope space from the ideal reflection direction,
  smoothstepped into a few-pixel-wide glint;
- Fresnel: Schlick’s fifth power, weighted toward the light so the bright rim
  only appears on the lit side;
- edge highlight: a separate ring once `n²` passes a threshold, controlled
  independently by `Edge highlight`.

The additive light is attenuated by the refracted background luminance
(`1 − 0.75·luma`): the glass can still glow on a dark background without burning
the whole bevel to pure white on a bright one.

**9. Output.** In premultiplied alpha, RGB is clamped to `[0, a]`, then blended
with the original by `mix`.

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
