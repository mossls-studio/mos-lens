# mos_lens — Multi-Shape Liquid Glass Lens & Magnifier for EffectCraft

v2.0.0 upgrades `mos_lens` to an **External Effect Helper** (`effectcraft-helper-mos-lens.exe`, Plug-in API 2) supporting **Circle, Ellipse, Polygon, Star, Heart, and Custom Layer** shapes (extracted by **Luminance** or **Alpha** with an exact multithreaded 2D Felzenszwalb-Huttenlocher EDT). It adds an independently zoomable **Center Zoom %** magnifier on the center plane and redefines **Inner Transition Feather %** to soften the optical transition between the magnified center plane and the Snell-refracted curved rim while keeping the outer lens silhouette crisp.

| Field | Value |
| --- | --- |
| Effect ID | `mos.lens` |
| Name | `mos_lens` (Chinese UI: `mos_透镜`) |
| Category | `MOS Deform` (Chinese UI: `MOS 形变`) |
| Version | 2.0.0 |
| Author | MOSSLS |
| Interface | Plug-in API 2 (External Effect Helper protocol v1) |
| Parameters | 28 UI parameters (32 flattened `f64` values across 4 groups) |

## Build & Install

```powershell
.\build.ps1
```

Compiles the release helper binary to `dist\effectcraft-helper-mos-lens.exe`, installs it to `%APPDATA%\EffectCraft\helpers\`, disables any legacy `%APPDATA%\EffectCraft\Plug-ins\mos_lens.wasm` in `Plug-ins-disabled\`, and ensures `%APPDATA%\EffectCraft\Scripts\Startup\mos-load-helpers.jsx` is installed. Restart EffectCraft or click **Effect ▸ Scan for Effect Helpers...** in an already-open window.

## Parameters (28 UI / 32 f64)

- **Shape (`形态`)**: `shape` (`Circle` / `Ellipse` / `Polygon` / `Star` / `Heart` / `Custom Layer`), `size` (2–100%), `anchor`, `aspect` (25–400%), `shape_angle`, `sides` (3–12), `star_inner` (15–90%), `roundness` (0–100%), `center_flat` (0–90%), `center_zoom` (50–300%, magnifying glass on center plane), `edge_feather` (0–100%, C¹ transition feather between center plane and curved rim — outer edge stays crisp)
- **Custom Shape (`自定义形状`)**: `custom_layer`, `custom_channel` (`Luminance` / `Alpha`), `custom_invert`, `custom_threshold` (0–95%)
- **Glass (`质感`)**: `amount`, `dispersion`, `highlight`, `edge_highlight`, `light_angle`, `rim`, `frost`, `blur`, `tint`, `tint_amount`
- **Output (`输出`)**: `sampling`, `edge_mode`, `mix`

## Note on Custom Layer Transforms

EffectCraft's `layer_input` returns the custom layer's rendered pixels without its composition Position/Scale/Rotation transforms. Precompose animated custom shapes at comp size before picking them in `custom_layer`.

## Test & Verification

```powershell
python tools/test_helper.py
```

See `tools/engine_check.jsx` for real EffectCraft CLI verification via `effectcraft-cli run --commands -` (`effect.helpers.scan` + `script.run`).

## License

AGPL-3.0-or-later. See `LICENSE`.
