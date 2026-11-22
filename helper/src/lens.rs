// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 MOSSLS

//! mos_lens v2.0.0:
//! - 6 shapes: Circle, Ellipse, Polygon (3–12), Star (3–12, inner radius), Heart, and Custom Layer
//!   (Luminance / Alpha threshold extraction with exact 2D Felzenszwalb-Huttenlocher EDT);
//! - Independently zoomable center flat plane (clean magnifying glass effect);
//! - Internal transition feathering controlling the smoothness between the center plane and the
//!   curved liquid-glass rim while keeping the outer lens silhouette crisp.

use crate::blur;
use std::f32::consts::PI;
use std::thread;

pub const I_SHAPE: usize = 0;
pub const I_SIZE: usize = 1;
pub const I_ANCHOR: usize = 2; // point: 2 f64s (2, 3)
pub const I_ASPECT: usize = 4;
pub const I_SHAPE_ANGLE: usize = 5;
pub const I_SIDES: usize = 6;
pub const I_STAR_INNER: usize = 7;
pub const I_ROUNDNESS: usize = 8;
pub const I_CENTER_FLAT: usize = 9;
pub const I_CENTER_ZOOM: usize = 10;
pub const I_EDGE_FEATHER: usize = 11;

pub const I_CUSTOM_LAYER: usize = 12;
pub const I_CUSTOM_CHANNEL: usize = 13;
pub const I_CUSTOM_INVERT: usize = 14;
pub const I_CUSTOM_THRESHOLD: usize = 15;

pub const I_AMOUNT: usize = 16;
pub const I_DISPERSION: usize = 17;
pub const I_HIGHLIGHT: usize = 18;
pub const I_EDGE_HIGHLIGHT: usize = 19;
pub const I_LIGHT_ANGLE: usize = 20;
pub const I_RIM: usize = 21;
pub const I_FROST: usize = 22;
pub const I_BLUR: usize = 23;
pub const I_TINT: usize = 24; // color: 4 f64s (24, 25, 26, 27)
pub const I_TINT_AMOUNT: usize = 28;

pub const I_SAMPLING: usize = 29;
pub const I_EDGE_MODE: usize = 30;
pub const I_MIX: usize = 31;

pub trait Layers {
    fn layer_image(
        &mut self,
        param: &str,
        layer_id: i64,
        time: f64,
        target_w: usize,
        target_h: usize,
    ) -> Option<(usize, usize, Vec<f32>)>;
}

pub fn manifest() -> serde_json::Value {
    serde_json::json!({
        "api": 2,
        "id": "mos.lens",
        "name": "mos_透镜",
        "category": "MOS 形变",
        "version": "2.0.0",
        "author": "MOSSLS",
        "description": "真实折射的液态玻璃透镜（v2.0）：支持圆形、椭圆、多边形、星星、心形与自定义图层（按亮度或 Alpha 提取轮廓）；中心平面可单独放大成清晰放大镜效果，羽化控制中心平面到液态边缘的内部顺滑过渡，外轮廓始终保持锐利通透，并带色散、高光、边缘光、磨砂与镜内模糊。",
        "params": [
            {"id": "shape", "name": "形状", "type": "popup", "options": ["圆形", "椭圆", "多边形", "星星", "心形", "自定义图层"], "default": 0, "group": "形态"},
            {"id": "size", "name": "镜片大小 %", "type": "slider", "default": 60, "min": 2, "max": 100, "decimals": 1, "group": "形态"},
            {"id": "anchor", "name": "中心", "type": "point", "default": [0.5, 0.5], "group": "形态"},
            {"id": "aspect", "name": "宽高比 %", "type": "slider", "default": 100, "min": 25, "max": 400, "sliderMin": 40, "sliderMax": 250, "decimals": 1, "group": "形态"},
            {"id": "shape_angle", "name": "形状旋转", "type": "angle", "default": 0, "group": "形态"},
            {"id": "sides", "name": "多边形/星角数", "type": "slider", "default": 5, "min": 3, "max": 12, "integer": true, "decimals": 0, "group": "形态"},
            {"id": "star_inner", "name": "星形内径 %", "type": "slider", "default": 48, "min": 15, "max": 90, "decimals": 1, "group": "形态"},
            {"id": "roundness", "name": "圆角 %", "type": "slider", "default": 12, "min": 0, "max": 100, "decimals": 1, "group": "形态"},
            {"id": "center_flat", "name": "中心平面 %", "type": "slider", "default": 35, "min": 0, "max": 90, "decimals": 1, "group": "形态"},
            {"id": "center_zoom", "name": "中心放大 %", "type": "slider", "default": 125, "min": 50, "max": 300, "sliderMin": 80, "sliderMax": 220, "decimals": 1, "group": "形态"},
            {"id": "edge_feather", "name": "内过渡羽化 %", "type": "slider", "default": 35, "min": 0, "max": 100, "decimals": 1, "group": "形态"},

            {"id": "custom_layer", "name": "自定义图层", "type": "layer", "group": "自定义形状"},
            {"id": "custom_channel", "name": "提取方式", "type": "popup", "options": ["亮度", "Alpha"], "default": 0, "group": "自定义形状"},
            {"id": "custom_invert", "name": "反转提取", "type": "checkbox", "default": false, "group": "自定义形状"},
            {"id": "custom_threshold", "name": "边缘阈值 %", "type": "slider", "default": 18, "min": 0, "max": 95, "decimals": 1, "group": "自定义形状"},

            {"id": "amount", "name": "折射强度 %", "type": "slider", "default": 100, "min": 0, "max": 300, "decimals": 1, "group": "质感"},
            {"id": "dispersion", "name": "色散 %", "type": "slider", "default": 14, "min": 0, "max": 100, "decimals": 1, "group": "质感"},
            {"id": "highlight", "name": "高光 %", "type": "slider", "default": 100, "min": 0, "max": 300, "decimals": 1, "group": "质感"},
            {"id": "edge_highlight", "name": "边缘高光 %", "type": "slider", "default": 75, "min": 0, "max": 300, "decimals": 1, "group": "质感"},
            {"id": "light_angle", "name": "光照角度", "type": "angle", "default": 135, "group": "质感"},
            {"id": "rim", "name": "边缘光 %", "type": "slider", "default": 45, "min": 0, "max": 300, "decimals": 1, "group": "质感"},
            {"id": "frost", "name": "磨砂 %", "type": "slider", "default": 0, "min": 0, "max": 100, "decimals": 1, "group": "质感"},
            {"id": "blur", "name": "镜内模糊 %", "type": "slider", "default": 0, "min": 0, "max": 100, "decimals": 1, "group": "质感"},
            {"id": "tint", "name": "色调", "type": "color", "default": [0.72, 0.88, 1.0, 1.0], "group": "质感"},
            {"id": "tint_amount", "name": "染色 %", "type": "slider", "default": 0, "min": 0, "max": 100, "decimals": 1, "group": "质感"},

            {"id": "sampling", "name": "采样", "type": "popup", "options": ["双线性", "双三次", "最近邻"], "default": 0, "group": "输出"},
            {"id": "edge_mode", "name": "边缘", "type": "popup", "options": ["拉伸边缘", "重复", "镜像", "透明"], "default": 0, "group": "输出"},
            {"id": "mix", "name": "混合 %", "type": "slider", "default": 100, "min": 0, "max": 100, "decimals": 0, "group": "输出"}
        ]
    })
}

struct Params {
    shape: i32,
    size: f32,
    ax: f32,
    ay: f32,
    aspect: f32,
    shape_angle: f32,
    sides: i32,
    star_inner: f32,
    roundness: f32,
    center_flat: f32,
    center_zoom: f32,
    edge_feather: f32,

    custom_layer: i64,
    custom_channel: i32,
    custom_invert: bool,
    custom_threshold: f32,

    amount: f32,
    dispersion: f32,
    highlight: f32,
    edge_highlight: f32,
    light_angle: f32,
    rim: f32,
    frost: f32,
    blur: f32,
    tint_r: f32,
    tint_g: f32,
    tint_b: f32,
    tint_amount: f32,

    sampling: i32,
    edge_mode: i32,
    mix: f32,
}

impl Params {
    fn parse(flat: &[f64], wf: f32, hf: f32) -> Self {
        let f = |i: usize, d: f64| -> f32 {
            let v = flat.get(i).copied().unwrap_or(d);
            if v.is_finite() { v as f32 } else { d as f32 }
        };
        let layer_v = flat.get(I_CUSTOM_LAYER).copied().unwrap_or(-1.0);
        let custom_layer = if layer_v.is_finite() { layer_v as i64 } else { -1 };
        Self {
            shape: (f(I_SHAPE, 0.0).round() as i32).clamp(0, 5),
            size: f(I_SIZE, 60.0).clamp(0.0, 100.0),
            ax: f(I_ANCHOR, wf as f64 * 0.5).clamp(0.0, (wf - 1.0).max(0.0)),
            ay: f(I_ANCHOR + 1, hf as f64 * 0.5).clamp(0.0, (hf - 1.0).max(0.0)),
            aspect: f(I_ASPECT, 100.0).clamp(25.0, 400.0),
            shape_angle: f(I_SHAPE_ANGLE, 0.0),
            sides: (f(I_SIDES, 5.0).round() as i32).clamp(3, 12),
            star_inner: f(I_STAR_INNER, 48.0).clamp(15.0, 90.0),
            roundness: clamp01(f(I_ROUNDNESS, 12.0) * 0.01),
            center_flat: f(I_CENTER_FLAT, 35.0).clamp(0.0, 90.0) * 0.01,
            center_zoom: f(I_CENTER_ZOOM, 125.0).clamp(50.0, 300.0),
            edge_feather: clamp01(f(I_EDGE_FEATHER, 35.0) * 0.01),

            custom_layer,
            custom_channel: (f(I_CUSTOM_CHANNEL, 0.0).round() as i32).clamp(0, 1),
            custom_invert: f(I_CUSTOM_INVERT, 0.0) != 0.0,
            custom_threshold: f(I_CUSTOM_THRESHOLD, 18.0).clamp(0.0, 95.0),

            amount: f(I_AMOUNT, 100.0).clamp(0.0, 300.0),
            dispersion: clamp01(f(I_DISPERSION, 14.0) * 0.01),
            highlight: f(I_HIGHLIGHT, 100.0).clamp(0.0, 300.0) * 0.01,
            edge_highlight: f(I_EDGE_HIGHLIGHT, 75.0).clamp(0.0, 300.0) * 0.01,
            light_angle: f(I_LIGHT_ANGLE, 135.0),
            rim: f(I_RIM, 45.0).clamp(0.0, 300.0) * 0.01,
            frost: clamp01(f(I_FROST, 0.0) * 0.01),
            blur: clamp01(f(I_BLUR, 0.0) * 0.01),
            tint_r: clamp01(f(I_TINT, 0.72)),
            tint_g: clamp01(f(I_TINT + 1, 0.88)),
            tint_b: clamp01(f(I_TINT + 2, 1.0)),
            tint_amount: clamp01(f(I_TINT_AMOUNT, 0.0) * 0.01),

            sampling: f(I_SAMPLING, 0.0).round() as i32,
            edge_mode: f(I_EDGE_MODE, 0.0).round() as i32,
            mix: clamp01(f(I_MIX, 100.0) * 0.01),
        }
    }
}

// ---------------------------------------------------------------- Math & Sampling Helpers

#[inline]
fn clamp01(v: f32) -> f32 {
    v.clamp(0.0, 1.0)
}

#[inline]
fn smoothstep01(t: f32) -> f32 {
    let t = clamp01(t);
    t * t * (3.0 - 2.0 * t)
}

#[inline]
fn inv_sqrt(v: f32) -> f32 {
    if v > 0.0 { 1.0 / v.sqrt() } else { 0.0 }
}

#[derive(Clone, Copy, Default)]
struct Rgba {
    r: f32,
    g: f32,
    b: f32,
    a: f32,
}

#[inline]
fn wrap1(i: i32, n: i32, edge: i32) -> (usize, bool) {
    match edge {
        1 => ((i.rem_euclid(n)) as usize, true),
        2 => {
            let p = n * 2;
            let m = i.rem_euclid(p);
            ((if m < n { m } else { p - 1 - m }) as usize, true)
        }
        3 => {
            if i < 0 || i >= n {
                (0, false)
            } else {
                (i as usize, true)
            }
        }
        _ => (i.clamp(0, n - 1) as usize, true),
    }
}

#[inline]
fn cubic_weight(t: f32) -> f32 {
    let a = t.abs();
    if a <= 1.0 {
        (1.5 * a - 2.5) * a * a + 1.0
    } else if a < 2.0 {
        ((-0.5 * a + 2.5) * a - 4.0) * a + 2.0
    } else {
        0.0
    }
}

#[inline]
fn sample_nearest(src: &[f32], w: i32, h: i32, edge: i32, fx: f32, fy: f32) -> Rgba {
    let xi = fx.round() as i32;
    let yi = fy.round() as i32;
    let (xx, okx) = wrap1(xi, w, edge);
    let (yy, oky) = wrap1(yi, h, edge);
    if !okx || !oky {
        return Rgba::default();
    }
    let o = (yy * w as usize + xx) * 4;
    Rgba {
        r: src[o],
        g: src[o + 1],
        b: src[o + 2],
        a: src[o + 3],
    }
}

#[inline]
fn sample_bilinear(src: &[f32], w: i32, h: i32, edge: i32, fx: f32, fy: f32) -> Rgba {
    if fx >= 0.0 && fy >= 0.0 && fx < (w - 1) as f32 && fy < (h - 1) as f32 {
        let x0f = fx.floor();
        let y0f = fy.floor();
        let x0 = x0f as usize;
        let y0 = y0f as usize;
        let tx = fx - x0f;
        let ty = fy - y0f;
        let wi = w as usize;
        let o00 = (y0 * wi + x0) * 4;
        let o01 = o00 + 4;
        let o10 = o00 + wi * 4;
        let o11 = o10 + 4;
        let w00 = (1.0 - tx) * (1.0 - ty);
        let w01 = tx * (1.0 - ty);
        let w10 = (1.0 - tx) * ty;
        let w11 = tx * ty;
        return Rgba {
            r: src[o00] * w00 + src[o01] * w01 + src[o10] * w10 + src[o11] * w11,
            g: src[o00 + 1] * w00 + src[o01 + 1] * w01 + src[o10 + 1] * w10 + src[o11 + 1] * w11,
            b: src[o00 + 2] * w00 + src[o01 + 2] * w01 + src[o10 + 2] * w10 + src[o11 + 2] * w11,
            a: src[o00 + 3] * w00 + src[o01 + 3] * w01 + src[o10 + 3] * w10 + src[o11 + 3] * w11,
        };
    }
    let x0f = fx.floor();
    let y0f = fy.floor();
    let x0 = x0f as i32;
    let y0 = y0f as i32;
    let tx = fx - x0f;
    let ty = fy - y0f;
    let mut out = Rgba::default();
    for j in 0..2 {
        let (yy, oky) = wrap1(y0 + j, h, edge);
        if oky {
            let wy = if j == 0 { 1.0 - ty } else { ty };
            if wy > 0.0 {
                for i in 0..2 {
                    let (xx, okx) = wrap1(x0 + i, w, edge);
                    if okx {
                        let wx = if i == 0 { 1.0 - tx } else { tx };
                        let wt = wx * wy;
                        if wt > 0.0 {
                            let o = (yy * w as usize + xx) * 4;
                            out.r += src[o] * wt;
                            out.g += src[o + 1] * wt;
                            out.b += src[o + 2] * wt;
                            out.a += src[o + 3] * wt;
                        }
                    }
                }
            }
        }
    }
    out
}

#[inline]
fn sample_bicubic(src: &[f32], w: i32, h: i32, edge: i32, fx: f32, fy: f32) -> Rgba {
    let x0 = fx.floor() as i32;
    let y0 = fy.floor() as i32;
    let mut out = Rgba::default();
    for j in -1..=2 {
        let (yy, oky) = wrap1(y0 + j, h, edge);
        if oky {
            let wy = cubic_weight(fy - (y0 + j) as f32);
            if wy != 0.0 {
                for i in -1..=2 {
                    let (xx, okx) = wrap1(x0 + i, w, edge);
                    if okx {
                        let wt = wy * cubic_weight(fx - (x0 + i) as f32);
                        if wt != 0.0 {
                            let o = (yy * w as usize + xx) * 4;
                            out.r += src[o] * wt;
                            out.g += src[o + 1] * wt;
                            out.b += src[o + 2] * wt;
                            out.a += src[o + 3] * wt;
                        }
                    }
                }
            }
        }
    }
    out
}

#[inline]
fn sample(src: &[f32], w: i32, h: i32, edge: i32, method: i32, fx: f32, fy: f32) -> Rgba {
    if method == 2 {
        sample_nearest(src, w, h, edge, fx, fy)
    } else if method == 1 {
        sample_bicubic(src, w, h, edge, fx, fy)
    } else {
        sample_bilinear(src, w, h, edge, fx, fy)
    }
}

fn resample_rgba(src: &[f32], sw: usize, sh: usize, dw: usize, dh: usize) -> Vec<f32> {
    if sw == dw && sh == dh {
        return src.to_vec();
    }
    let mut out = vec![0.0f32; dw * dh * 4];
    if sw == 0 || sh == 0 {
        return out;
    }
    for y in 0..dh {
        let sy = ((y as f32 + 0.5) * sh as f32 / dh as f32 - 0.5).clamp(0.0, (sh - 1) as f32);
        let y0 = sy.floor() as usize;
        let y1 = (y0 + 1).min(sh - 1);
        let fy = sy - y0 as f32;
        for x in 0..dw {
            let sx =
                ((x as f32 + 0.5) * sw as f32 / dw as f32 - 0.5).clamp(0.0, (sw - 1) as f32);
            let x0 = sx.floor() as usize;
            let x1 = (x0 + 1).min(sw - 1);
            let fx = sx - x0 as f32;
            for c in 0..4 {
                let p00 = src[(y0 * sw + x0) * 4 + c];
                let p10 = src[(y0 * sw + x1) * 4 + c];
                let p01 = src[(y1 * sw + x0) * 4 + c];
                let p11 = src[(y1 * sw + x1) * 4 + c];
                let top = p00 + (p10 - p00) * fx;
                let bot = p01 + (p11 - p01) * fx;
                out[(y * dw + x) * 4 + c] = top + (bot - top) * fy;
            }
        }
    }
    out
}

// ---------------------------------------------------------------- Exact 2D Procedural SDFs

struct ProcShape {
    shape: i32,
    rad_full: f32,
    r_in_max: f32,
    r_bound: f32,
    sx_k: f32,
    sy_k: f32,
    asp_scale: f32,
    rot_cos: f32,
    rot_sin: f32,
    sides: f32,
    star_inner: f32,
    roundness: f32,
    eps: f32,
    is_iso_circle: bool,
}

impl ProcShape {
    fn from_params(p: &Params, min_dim: f32) -> Self {
        let rad_full = (0.5 * p.size * 0.01 * min_dim).max(3.0);
        let base_asp = if p.shape == 1 { 1.45 } else { 1.0 };
        let asp_eff = (p.aspect * 0.01 * base_asp).clamp(0.25, 4.0);
        let sx_k = asp_eff.sqrt();
        let sy_k = 1.0 / sx_k;
        let min_s = sx_k.min(sy_k);
        let is_iso_circle = p.shape == 0 && (asp_eff - 1.0).abs() < 1.0e-3;

        let ang = p.shape_angle * PI / 180.0;
        let (rot_sin, rot_cos) = ang.sin_cos();

        let sides = p.sides as f32;
        let star_inner = p.star_inner * 0.01;
        let roundness = p.roundness;

        let r_in_max = match p.shape {
            0 | 1 => rad_full * min_s,
            2 => (rad_full * (PI / sides).cos() * min_s).max(2.0),
            3 => (rad_full * star_inner * min_s).max(2.0),
            4 => (rad_full * 0.62 * min_s).max(2.0),
            _ => rad_full,
        };
        let r_bound = rad_full * sx_k.max(sy_k) * 1.15 + 6.0;
        let eps = (r_in_max * 0.035).clamp(0.75, 4.0);

        Self {
            shape: p.shape,
            rad_full,
            r_in_max,
            r_bound,
            sx_k,
            sy_k,
            asp_scale: min_s,
            rot_cos,
            rot_sin,
            sides,
            star_inner,
            roundness,
            eps,
            is_iso_circle,
        }
    }

    #[inline]
    fn to_local(&self, cdx: f32, cdy: f32) -> (f32, f32) {
        // Positive shape_angle rotates clockwise on screen (+Y down).
        (
            cdx * self.rot_cos + cdy * self.rot_sin,
            -cdx * self.rot_sin + cdy * self.rot_cos,
        )
    }

    #[inline]
    fn eval_local_sdf(&self, lx: f32, ly: f32) -> f32 {
        if self.is_iso_circle {
            return lx.hypot(ly) - self.rad_full;
        }
        match self.shape {
            0 | 1 => sd_ellipse(lx, ly, self.rad_full * self.sx_k, self.rad_full * self.sy_k),
            2 => {
                let ux = lx / self.sx_k;
                let uy = ly / self.sy_k;
                sd_polygon(ux, uy, self.rad_full, self.sides, self.roundness) * self.asp_scale
            }
            3 => {
                let ux = lx / self.sx_k;
                let uy = ly / self.sy_k;
                sd_star(
                    ux,
                    uy,
                    self.rad_full,
                    self.sides,
                    self.star_inner,
                    self.roundness,
                ) * self.asp_scale
            }
            4 => {
                let ux = lx / self.sx_k;
                let uy = ly / self.sy_k;
                sd_heart(ux, uy, self.rad_full) * self.asp_scale
            }
            _ => lx.hypot(ly) - self.rad_full,
        }
    }

    #[inline]
    fn eval_with_normal(&self, cdx: f32, cdy: f32) -> (f32, f32, f32, f32) {
        if cdx.abs() > self.r_bound || cdy.abs() > self.r_bound {
            return (1000.0, 0.0, 0.0, 0.0);
        }
        let (lx, ly) = self.to_local(cdx, cdy);
        let sdf = self.eval_local_sdf(lx, ly);
        if sdf >= 2.0 {
            return (sdf, 0.0, 0.0, 0.0);
        }
        if self.is_iso_circle {
            let r = lx.hypot(ly);
            let (ux, uy) = if r > 1.0e-5 {
                let lnx = lx / r;
                let lny = ly / r;
                (
                    lnx * self.rot_cos - lny * self.rot_sin,
                    lnx * self.rot_sin + lny * self.rot_cos,
                )
            } else {
                (0.0, 0.0)
            };
            return (sdf, ux, uy, r);
        }

        // Smooth 4-tap finite difference only on pixels inside/bordering the shape.
        let e = self.eps;
        let gx = self.eval_local_sdf(lx + e, ly) - self.eval_local_sdf(lx - e, ly);
        let gy = self.eval_local_sdf(lx, ly + e) - self.eval_local_sdf(lx, ly - e);
        let gmag = gx.hypot(gy);
        let (ux, uy) = if gmag > 1.0e-6 {
            let lnx = gx / gmag;
            let lny = gy / gmag;
            (
                lnx * self.rot_cos - lny * self.rot_sin,
                lnx * self.rot_sin + lny * self.rot_cos,
            )
        } else {
            (0.0, 0.0)
        };
        let r_approx = self.r_in_max - sdf;
        (sdf, ux, uy, r_approx)
    }
}

struct ProcField {
    sdf: Vec<f32>,
    d_smooth: Vec<f32>,
}

/// Evaluate polygon / star / heart SDF once over its bounding box and smooth the inward distance
/// field so glass bevels flow smoothly without medial-axis creases while keeping `sdf` AA crisp.
fn build_proc_field(w: usize, h: usize, ax: f32, ay: f32, ps: &ProcShape) -> ProcField {
    let n = w * h;
    let mut sdf_buf = vec![1000.0f32; n];
    let mut d_in = vec![0.0f32; n];

    let x0 = ((ax - ps.r_bound).floor().max(0.0) as usize).min(w - 1);
    let x1 = ((ax + ps.r_bound).ceil().min((w - 1) as f32).max(0.0)) as usize;
    let y0 = ((ay - ps.r_bound).floor().max(0.0) as usize).min(h - 1);
    let y1 = ((ay + ps.r_bound).ceil().min((h - 1) as f32).max(0.0)) as usize;

    let r_b2 = ps.r_bound * ps.r_bound;
    let sub_h = y1 - y0 + 1;
    let threads = thread::available_parallelism()
        .map(|t| t.get())
        .unwrap_or(1)
        .min(sub_h)
        .max(1);
    let rows_per = sub_h.div_ceil(threads);

    thread::scope(|scope| {
        for (ci, (s_chunk, d_chunk)) in sdf_buf[y0 * w..(y1 + 1) * w]
            .chunks_mut(rows_per * w)
            .zip(d_in[y0 * w..(y1 + 1) * w].chunks_mut(rows_per * w))
            .enumerate()
        {
            let sy = y0 + ci * rows_per;
            scope.spawn(move || {
                let rows = s_chunk.len() / w;
                for ry in 0..rows {
                    let y = sy + ry;
                    let cdy = y as f32 + 0.5 - ay;
                    let cdy2 = cdy * cdy;
                    let off = ry * w;
                    for x in x0..=x1 {
                        let cdx = x as f32 + 0.5 - ax;
                        if cdx * cdx + cdy2 > r_b2 {
                            continue;
                        }
                        let (lx, ly) = ps.to_local(cdx, cdy);
                        let s = ps.eval_local_sdf(lx, ly);
                        s_chunk[off + x] = s;
                        if s < 0.0 {
                            d_chunk[off + x] = -s;
                        }
                    }
                }
            });
        }
    });

    let sigma = (ps.r_in_max * 0.14).clamp(2.5, 12.0);
    let d_smooth = blur::gauss_plane_downsampled(&d_in, w, h, sigma);

    ProcField {
        sdf: sdf_buf,
        d_smooth,
    }
}

#[inline]
fn sd_ellipse(px_in: f32, py_in: f32, a_in: f32, b_in: f32) -> f32 {
    let mut px = px_in.abs();
    let mut py = py_in.abs();
    let mut a = a_in;
    let mut b = b_in;
    if (a - b).abs() <= 1.0e-3 * a.max(b) {
        return px.hypot(py) - 0.5 * (a + b);
    }
    let inside = (px / a) * (px / a) + (py / b) * (py / b) < 1.0;
    if px > py {
        core::mem::swap(&mut px, &mut py);
        core::mem::swap(&mut a, &mut b);
    }
    let l = b * b - a * a;
    let m = a * px / l;
    let m2 = m * m;
    let n = b * py / l;
    let n2 = n * n;
    let c = (m2 + n2 - 1.0) / 3.0;
    let c3 = c * c * c;
    let q = c3 + m2 * n2 * 2.0;
    let d = c3 + m2 * n2;
    let g = m + m * n2;
    let co = if d < 0.0 {
        let h = (q / c3).clamp(-1.0, 1.0).acos() / 3.0;
        let s = h.cos();
        let t = h.sin() * 3.0f32.sqrt();
        let rx = (-c * (s + t + 2.0) + m2).max(1.0e-6).sqrt();
        let ry = (-c * (s - t + 2.0) + m2).max(1.0e-6).sqrt();
        let sign_l = if l >= 0.0 { 1.0 } else { -1.0 };
        (ry + sign_l * rx + g.abs() / (rx * ry) - m) * 0.5
    } else {
        let h = 2.0 * m * n * d.sqrt();
        let s = (q + h).cbrt();
        let u = (q - h).cbrt();
        let rx = -s - u - c * 4.0 + 2.0 * m2;
        let ry = (s - u) * 3.0f32.sqrt();
        let rm = rx.hypot(ry).max(1.0e-6);
        (ry / (rm - rx).max(1.0e-6).sqrt() + 2.0 * g / rm - m) * 0.5
    };
    let rx_e = a * co.clamp(-1.0, 1.0);
    let ry_e = b * (1.0 - co * co).max(0.0).sqrt();
    let dist = (rx_e - px).hypot(ry_e - py);
    if inside { -dist } else { dist }
}

#[inline]
fn sd_polygon(lx: f32, ly: f32, r_outer: f32, n: f32, roundness: f32) -> f32 {
    let an = PI / n;
    let ap_full = r_outer * an.cos();
    let rr = roundness * ap_full * 0.42;
    let ap = (ap_full - rr).max(1.0);

    let r_pt = lx.hypot(ly);
    if r_pt < 1.0e-5 {
        return -(ap + rr);
    }
    let angle = lx.atan2(-ly);
    let sector = 2.0 * an;
    let d_ang = (angle + an).rem_euclid(sector) - an;
    let px = r_pt * d_ang.sin().abs();
    let py = r_pt * d_ang.cos();
    let ex = ap * an.tan();
    let base = if px <= ex {
        py - ap
    } else {
        (px - ex).hypot(py - ap)
    };
    base - rr
}

#[inline]
fn sd_star(lx: f32, ly: f32, r_outer: f32, n: f32, inner_k: f32, roundness: f32) -> f32 {
    let r_val_full = r_outer * inner_k;
    let rr = roundness * r_val_full * 0.28;
    let r_tip = (r_outer - rr).max(2.0);
    let r_val = (r_val_full - rr).max(1.0);

    let an = PI / n;
    let sector = 2.0 * an;
    let r_pt = lx.hypot(ly);
    let (px, py) = if r_pt > 1.0e-5 {
        let angle = lx.atan2(-ly);
        let d_ang = ((angle + an).rem_euclid(sector) - an).abs();
        (r_pt * d_ang.sin(), r_pt * d_ang.cos())
    } else {
        (0.0, 0.0)
    };

    let (sin_an, cos_an) = an.sin_cos();
    let vx = r_val * sin_an;
    let vy = r_val * cos_an;
    let sx = -vx;
    let sy = r_tip - vy;
    let wx = px - vx;
    let wy = py - vy;
    let t = ((wx * sx + wy * sy) / (sx * sx + sy * sy).max(1.0e-6)).clamp(0.0, 1.0);
    let d = (wx - t * sx).hypot(wy - t * sy);
    let cross = sx * wy - sy * wx;
    let signed = if cross >= 0.0 { -d } else { d };
    signed - rr
}

#[inline]
fn sd_heart(lx: f32, ly: f32, rad_full: f32) -> f32 {
    let scale = (rad_full / 0.85).max(3.0);
    let x = (lx / scale).abs();
    let y = 0.56 - ly / scale;
    let d = if y + x > 1.0 {
        (x - 0.25).hypot(y - 0.75) - (2.0f32).sqrt() * 0.25
    } else {
        let d1 = x.hypot(y - 1.0);
        let m = 0.5 * (x + y).max(0.0);
        let d2 = (x - m).hypot(y - m);
        let raw = d1.min(d2);
        if x < y { -raw } else { raw }
    };
    d * scale
}

// ---------------------------------------------------------------- Custom Map + Exact 2D EDT

const EDT_INF: f32 = 1.0e12;

fn edt_1d_row(f: &[f32], out: &mut [f32], v: &mut [usize], z: &mut [f32]) {
    let n = f.len();
    if n == 0 {
        return;
    }
    let mut k: usize = 0;
    v[0] = 0;
    z[0] = f32::NEG_INFINITY;
    z[1] = f32::INFINITY;
    for q in 1..n {
        let fq_q2 = f[q] + (q * q) as f32;
        let mut s;
        loop {
            let r = v[k];
            let denom = 2.0 * (q as f32 - r as f32);
            s = (fq_q2 - (f[r] + (r * r) as f32)) / denom;
            if s <= z[k] && k > 0 {
                k -= 1;
            } else {
                break;
            }
        }
        k += 1;
        v[k] = q;
        z[k] = s;
        z[k + 1] = f32::INFINITY;
    }
    let mut k2: usize = 0;
    for q in 0..n {
        while z[k2 + 1] < q as f32 {
            k2 += 1;
        }
        let r = v[k2];
        let d = q as f32 - r as f32;
        out[q] = d * d + f[r];
    }
}

fn transpose_f32(src: &[f32], dst: &mut [f32], w: usize, h: usize) {
    const BLOCK: usize = 32;
    let mut y0 = 0;
    while y0 < h {
        let y1 = (y0 + BLOCK).min(h);
        let mut x0 = 0;
        while x0 < w {
            let x1 = (x0 + BLOCK).min(w);
            for y in y0..y1 {
                let row = &src[y * w..y * w + w];
                for x in x0..x1 {
                    dst[x * h + y] = row[x];
                }
            }
            x0 = x1;
        }
        y0 = y1;
    }
}

fn compute_inward_edt(mask_in: &[f32], w: usize, h: usize) -> (Vec<f32>, f32) {
    let n = w * h;
    let mut f_in = vec![0.0f32; n];
    let mut any_dry = false;
    for (i, &m) in mask_in.iter().enumerate() {
        if m >= 0.5 {
            f_in[i] = EDT_INF;
        } else {
            any_dry = true;
        }
    }
    if !any_dry {
        return (vec![0.0f32; n], 0.0);
    }

    let threads = thread::available_parallelism()
        .map(|t| t.get())
        .unwrap_or(1)
        .max(1);

    let mut row_passed = vec![0.0f32; n];
    let th_h = threads.min(h).max(1);
    let chunk_h = h.div_ceil(th_h);
    thread::scope(|scope| {
        for (ci, out_rows) in row_passed.chunks_mut(chunk_h * w).enumerate() {
            let start = ci * chunk_h;
            let src_rows = &f_in[start * w..];
            scope.spawn(move || {
                let mut v = vec![0usize; w];
                let mut z = vec![0.0f32; w + 1];
                for (ri, out_r) in out_rows.chunks_mut(w).enumerate() {
                    let s_r = &src_rows[ri * w..(ri + 1) * w];
                    edt_1d_row(s_r, out_r, &mut v, &mut z);
                }
            });
        }
    });

    let mut trans_in = vec![0.0f32; n];
    transpose_f32(&row_passed, &mut trans_in, w, h);

    let mut trans_out = vec![0.0f32; n];
    let th_w = threads.min(w).max(1);
    let chunk_w = w.div_ceil(th_w);
    thread::scope(|scope| {
        for (ci, out_cols) in trans_out.chunks_mut(chunk_w * h).enumerate() {
            let start = ci * chunk_w;
            let src_cols = &trans_in[start * h..];
            scope.spawn(move || {
                let mut v = vec![0usize; h];
                let mut z = vec![0.0f32; h + 1];
                for (ri, out_c) in out_cols.chunks_mut(h).enumerate() {
                    let s_c = &src_cols[ri * h..(ri + 1) * h];
                    edt_1d_row(s_c, out_c, &mut v, &mut z);
                }
            });
        }
    });

    let mut d2 = vec![0.0f32; n];
    transpose_f32(&trans_out, &mut d2, h, w);

    let mut d_in = vec![0.0f32; n];
    let mut d_max = 0.0f32;
    for i in 0..n {
        if mask_in[i] >= 0.5 && d2[i] < EDT_INF * 0.5 {
            let dist = (d2[i].sqrt() - 0.5).max(0.0);
            d_in[i] = dist;
            if dist > d_max {
                d_max = dist;
            }
        }
    }
    (d_in, d_max.max(2.0))
}

struct CustomShape {
    b_edge: Vec<f32>,
    d_smooth: Vec<f32>,
    d_max: f32,
    cx_mag: f32,
    cy_mag: f32,
}

fn build_custom_shape(
    layers: &mut dyn Layers,
    w: usize,
    h: usize,
    scale_f: f32,
    time: f64,
    p: &Params,
) -> Option<CustomShape> {
    if p.custom_layer < 0 {
        return None;
    }
    let (cw, ch, cpx) = layers.layer_image("custom_layer", p.custom_layer, time, w, h)?;
    let n = w * h;
    if cw == 0 || ch == 0 || cpx.len() < cw * ch * 4 {
        return None;
    }
    let aligned = if cw == w && ch == h {
        cpx
    } else {
        resample_rgba(&cpx, cw, ch, w, h)
    };

    let thresh = (p.custom_threshold * 0.01).clamp(0.0, 0.95);
    let lo = (thresh - 0.03).max(0.0);
    let hi = (thresh + 0.03).max(lo + 0.05);
    let inv_win = 1.0 / (hi - lo);
    let is_alpha = p.custom_channel == 1;
    let invert = p.custom_invert;

    let mut mask_in = vec![0.0f32; n];
    let mut any_wet = false;
    let mut sum_x = 0.0f64;
    let mut sum_y = 0.0f64;
    let mut sum_w = 0.0f64;

    for y in 0..h {
        let row = y * w;
        for x in 0..w {
            let i = row + x;
            let o = i * 4;
            let mut raw = if is_alpha {
                aligned[o + 3]
            } else {
                0.2126 * aligned[o] + 0.7152 * aligned[o + 1] + 0.0722 * aligned[o + 2]
            };
            raw = clamp01(raw);
            if invert {
                raw = 1.0 - raw;
            }
            if raw > lo {
                any_wet = true;
                let m = smoothstep01((raw - lo) * inv_win);
                mask_in[i] = m;
                if m >= 0.5 {
                    let mw = m as f64;
                    sum_x += (x as f64 + 0.5) * mw;
                    sum_y += (y as f64 + 0.5) * mw;
                    sum_w += mw;
                }
            }
        }
    }

    if !any_wet {
        return None;
    }

    let b_edge = blur::gauss_plane(&mask_in, w, h, (0.85 * scale_f).max(0.55));
    let (d_in, d_max) = compute_inward_edt(&mask_in, w, h);
    let d_smooth = if d_max > 0.0 {
        blur::gauss_plane_downsampled(&d_in, w, h, (d_max * 0.08).clamp(1.5, 9.0))
    } else {
        d_in
    };

    let (cx_c, cy_c) = if sum_w > 0.0 {
        ((sum_x / sum_w) as f32, (sum_y / sum_w) as f32)
    } else {
        (w as f32 * 0.5, h as f32 * 0.5)
    };
    let cx_mag = cx_c + (p.ax - w as f32 * 0.5);
    let cy_mag = cy_c + (p.ay - h as f32 * 0.5);

    Some(CustomShape {
        b_edge,
        d_smooth,
        d_max,
        cx_mag,
        cy_mag,
    })
}

#[inline]
fn sobel_grad(buf: &[f32], w: usize, h: usize, x: usize, y: usize) -> (f32, f32) {
    let xm = x.saturating_sub(1);
    let xp = (x + 1).min(w - 1);
    let ym = y.saturating_sub(1);
    let yp = (y + 1).min(h - 1);

    let r0 = ym * w;
    let r1 = y * w;
    let r2 = yp * w;

    let a = buf[r0 + xm];
    let b = buf[r0 + x];
    let c = buf[r0 + xp];
    let d = buf[r1 + xm];
    let f = buf[r1 + xp];
    let g = buf[r2 + xm];
    let h_v = buf[r2 + x];
    let i = buf[r2 + xp];

    let gx = ((c - a) + 2.0 * (f - d) + (i - g)) * 0.125;
    let gy = ((g - a) + 2.0 * (h_v - b) + (i - c)) * 0.125;
    (gx, gy)
}

// ---------------------------------------------------------------- Render

pub fn render(
    layers: &mut dyn Layers,
    px: &mut [f32],
    w: usize,
    h: usize,
    scale: f64,
    time: f64,
    flat: &[f64],
) -> Result<(), String> {
    if w == 0 || h == 0 || px.len() < w * h * 4 {
        return Err("frame too small".into());
    }
    if w * h > 16_000_000 {
        return Err("frame too large".into());
    }

    let wf = w as f32;
    let hf = h as f32;
    let min_dim = wf.min(hf);
    let scale_f = if scale.is_finite() && scale > 0.0 {
        scale as f32
    } else {
        1.0
    };
    let p = Params::parse(flat, wf, hf);

    let has_zoom = (p.center_zoom - 100.0).abs() > 0.1;
    if p.mix <= 0.0
        || (p.amount <= 0.0
            && !has_zoom
            && p.frost <= 0.0
            && p.blur <= 0.0
            && p.tint_amount <= 0.0
            && p.highlight <= 0.0
            && p.edge_highlight <= 0.0
            && p.rim <= 0.0)
    {
        return Ok(());
    }

    let custom_shape = if p.shape == 5 {
        build_custom_shape(layers, w, h, scale_f, time, &p)
    } else {
        None
    };

    if p.shape == 5 && custom_shape.is_none() && p.frost <= 0.0 && p.tint_amount <= 0.0 {
        return Ok(());
    }

    let proc_shape = ProcShape::from_params(&p, min_dim);
    let proc_field = if matches!(p.shape, 2 | 3 | 4) {
        Some(build_proc_field(w, h, p.ax, p.ay, &proc_shape))
    } else {
        None
    };
    let src = px.to_vec();

    let amt = p.amount * 0.01;
    let blur_buf = if p.frost > 0.001 || p.blur > 0.001 || p.amount > 0.001 {
        let refract_soft_r = if p.amount > 0.001 {
            (0.0042 * min_dim * 0.5 * amt.min(1.5)).clamp(0.75, 2.8)
        } else {
            0.0
        };
        let frost_r = p.frost * 0.035 * min_dim * 0.5;
        let blur_r = p.blur * 0.045 * min_dim * 0.5;
        let radius = frost_r.max(blur_r).max(refract_soft_r);
        Some(blur::gauss_rgba_downsampled(&src, w, h, radius))
    } else {
        None
    };

    let sharp_k = 1.0 - p.frost * 0.75;
    let soft_k = 1.0 - p.frost * 0.35;
    let flat = p.center_flat;
    let feath = p.edge_feather;
    let flat_lo = flat * (1.0 - 0.55 * feath);
    let inv_trans = 1.0 / (1.0 - flat_lo).max(0.02);
    let trans_pow = 1.0 + 1.8 * feath;

    let zoom = p.center_zoom * 0.01;
    let zoom_k = 1.0 - 1.0 / zoom;
    let cap_k = 0.83f32;
    let r_eff = if let Some(cs) = custom_shape.as_ref() {
        cs.d_max.max(2.0)
    } else {
        proc_shape.r_in_max.max(2.0)
    };
    let (cx_mag, cy_mag) = if let Some(cs) = custom_shape.as_ref() {
        (cs.cx_mag, cs.cy_mag)
    } else {
        (p.ax, p.ay)
    };
    let h_eff = r_eff * (0.30 + 0.85 * (1.0 - flat));

    let ca = p.dispersion * 0.14;
    let three_phase = ca >= 0.025;
    let two_phase = ca > 0.004 && !three_phase;
    let chroma_method = if p.sampling == 1 { 0 } else { p.sampling };

    let la = p.light_angle * PI / 180.0;
    let lx = la.cos();
    let ly = -la.sin();
    let lz = 0.75f32;
    let inv_hl = inv_sqrt(lx * lx + ly * ly + (lz + 1.0) * (lz + 1.0));
    let hx = lx * inv_hl;
    let hy = ly * inv_hl;
    let hz = (lz + 1.0) * inv_hl;
    let tgx = hx / hz;
    let tgy = hy / hz;
    let has_light = p.highlight > 0.0 || p.rim > 0.0 || p.edge_highlight > 0.0;

    let wi = w as i32;
    let hi = h as i32;
    let src_ref = &src;
    let blur_ref = blur_buf.as_deref();
    let custom_ref = custom_shape.as_ref();
    let proc_field_ref = proc_field.as_ref();
    let proc_ref = &proc_shape;
    let params_ref = &p;

    let shade_rows = |start_y: usize, slice: &mut [f32]| {
        let rows = slice.len() / (w * 4);
        for ry in 0..rows {
            let y = start_y + ry;
            let row = y * w;
            let yf = y as f32;
            let cdy = yf + 0.5 - params_ref.ay;
            let out_row = ry * w * 4;

            for x in 0..w {
                let idx = row + x;
                let so = idx * 4;
                let o = out_row + x * 4;
                let xf = x as f32;
                let cdx = xf + 0.5 - params_ref.ax;

                let (aa, q, ux, uy, d_in_px) = if params_ref.shape == 5 {
                    if let Some(cs) = custom_ref {
                        let be = cs.b_edge[idx];
                        if be <= 0.20 {
                            (0.0, 1.0, 0.0, 0.0, 0.0)
                        } else {
                            let aa_c = smoothstep01((be - 0.22) / 0.56);
                            let (q_c, ux_c, uy_c, dist_c) = if cs.d_max > 0.0 {
                                let d = cs.d_smooth[idx];
                                let (gx, gy) = sobel_grad(&cs.d_smooth, w, h, x, y);
                                let gm = gx.hypot(gy);
                                let (ux_v, uy_v) = if gm > 1.0e-5 {
                                    (-gx / gm, -gy / gm)
                                } else {
                                    (0.0, 0.0)
                                };
                                (clamp01(1.0 - d / cs.d_max), ux_v, uy_v, d)
                            } else {
                                (0.0, 0.0, 0.0, 1.0e6)
                            };
                            (aa_c, q_c, ux_c, uy_c, dist_c)
                        }
                    } else {
                        (0.0, 1.0, 0.0, 0.0, 0.0)
                    }
                } else if let Some(pf) = proc_field_ref {
                    let sdf = pf.sdf[idx];
                    if sdf >= 2.0 {
                        (0.0, 1.0, 0.0, 0.0, 0.0)
                    } else {
                        let aa_p = smoothstep01((-sdf + 0.75) / 1.50);
                        let d_q = 0.25 * (-sdf).max(0.0) + 0.75 * pf.d_smooth[idx];
                        let q_p = clamp01(1.0 - d_q / proc_ref.r_in_max.max(2.0));
                        let (gx, gy) = sobel_grad(&pf.d_smooth, w, h, x, y);
                        let gm = gx.hypot(gy);
                        let (ux_v, uy_v) = if gm > 1.0e-5 {
                            (-gx / gm, -gy / gm)
                        } else {
                            let rm = cdx.hypot(cdy);
                            if rm > 1.0e-5 {
                                (cdx / rm, cdy / rm)
                            } else {
                                (0.0, 0.0)
                            }
                        };
                        (aa_p, q_p, ux_v, uy_v, r_eff)
                    }
                } else {
                    let (sdf, ux_p, uy_p, d_in) = proc_ref.eval_with_normal(cdx, cdy);
                    let aa_p = smoothstep01((-sdf + 0.75) / 1.50);
                    let q_p = clamp01(1.0 - (-sdf).max(0.0) / proc_ref.r_in_max.max(2.0));
                    (aa_p, q_p, ux_p, uy_p, d_in)
                };

                let orr = src_ref[so];
                let org = src_ref[so + 1];
                let orb = src_ref[so + 2];
                let ora = src_ref[so + 3];

                if aa <= 0.001 {
                    if params_ref.frost > 0.0 || params_ref.tint_amount > 0.0 {
                        let (mut r, mut g, mut b, mut a) = (orr, org, orb, ora);
                        if let Some(bbuf) = blur_ref {
                            if params_ref.frost > 0.0 {
                                r += (bbuf[so] - r) * params_ref.frost;
                                g += (bbuf[so + 1] - g) * params_ref.frost;
                                b += (bbuf[so + 2] - b) * params_ref.frost;
                                a += (bbuf[so + 3] - a) * params_ref.frost;
                            }
                        }
                        if params_ref.tint_amount > 0.0 {
                            let tk = params_ref.tint_amount;
                            r *= 1.0 - tk + params_ref.tint_r * tk;
                            g *= 1.0 - tk + params_ref.tint_g * tk;
                            b *= 1.0 - tk + params_ref.tint_b * tk;
                        }
                        if params_ref.mix < 1.0 {
                            r = orr + (r - orr) * params_ref.mix;
                            g = org + (g - org) * params_ref.mix;
                            b = orb + (b - orb) * params_ref.mix;
                            a = ora + (a - ora) * params_ref.mix;
                        }
                        if a >= 0.0 {
                            r = r.clamp(0.0, a);
                            g = g.clamp(0.0, a);
                            b = b.clamp(0.0, a);
                        } else {
                            r = r.max(0.0);
                            g = g.max(0.0);
                            b = b.max(0.0);
                            a = 0.0;
                        }
                        slice[o] = r;
                        slice[o + 1] = g;
                        slice[o + 2] = b;
                        slice[o + 3] = a;
                    }
                    continue;
                }

                // Internal transition feather: C1 smooth power curve between center plane and curved rim.
                let t_wide = clamp01((q - flat_lo) * inv_trans);
                let u = if t_wide <= 0.0 {
                    0.0
                } else if trans_pow <= 1.001 {
                    t_wide
                } else {
                    t_wide.powf(trans_pow)
                };

                // Center plane magnifying-glass displacement:
                let dx_zoom = -(xf + 0.5 - cx_mag) * zoom_k;
                let dy_zoom = -(yf + 0.5 - cy_mag) * zoom_k;

                // Snell convex rim displacement along local outward normal:
                let sin_i = cap_k * u;
                let cos_i = (1.0 - sin_i * sin_i).max(0.0).sqrt();
                let (dx_rim, dy_rim) = if u > 0.0 && amt > 0.0 {
                    let sin_t = sin_i * 0.666_666_7;
                    let cos_t = (1.0 - sin_t * sin_t).max(0.0).sqrt();
                    let sin_d = sin_i * cos_t - cos_i * sin_t;
                    let cos_d = cos_i * cos_t + sin_i * sin_t;
                    let tan_d = sin_d / cos_d.max(1.0e-4);
                    let disp_raw = h_eff * tan_d * amt * soft_k;
                    let base_rad = if params_ref.shape == 5 {
                        r_eff
                    } else {
                        d_in_px.max(2.0)
                    };
                    let lim = (base_rad / zoom.max(1.0)) * 0.92;
                    let knee = 0.65 * lim;
                    let disp_r = if disp_raw <= knee {
                        disp_raw
                    } else {
                        let cap = 0.35 * lim;
                        let ex = disp_raw - knee;
                        knee + (cap * ex) / (cap + ex)
                    };
                    (-ux * disp_r, -uy * disp_r)
                } else {
                    (0.0, 0.0)
                };

                let dx = dx_zoom + dx_rim;
                let dy = dy_zoom + dy_rim;
                let fxg = xf + dx;
                let fyg = yf + dy;

                let (mut r, mut g, mut b, mut a);
                let ca_x = dx_rim * ca + dx_zoom * (ca * 0.25 * u);
                let ca_y = dy_rim * ca + dy_zoom * (ca * 0.25 * u);
                if three_phase && (ca_x.abs() > 0.01 || ca_y.abs() > 0.01) {
                    let sr = sample(
                        src_ref,
                        wi,
                        hi,
                        params_ref.edge_mode,
                        chroma_method,
                        fxg - ca_x,
                        fyg - ca_y,
                    );
                    let sg = sample(
                        src_ref,
                        wi,
                        hi,
                        params_ref.edge_mode,
                        params_ref.sampling,
                        fxg,
                        fyg,
                    );
                    let sb = sample(
                        src_ref,
                        wi,
                        hi,
                        params_ref.edge_mode,
                        chroma_method,
                        fxg + ca_x,
                        fyg + ca_y,
                    );
                    r = sr.r;
                    g = sg.g;
                    b = sb.b;
                    a = sg.a;
                } else if two_phase && (ca_x.abs() > 0.01 || ca_y.abs() > 0.01) {
                    let sr = sample(
                        src_ref,
                        wi,
                        hi,
                        params_ref.edge_mode,
                        chroma_method,
                        fxg - ca_x,
                        fyg - ca_y,
                    );
                    let sb = sample(
                        src_ref,
                        wi,
                        hi,
                        params_ref.edge_mode,
                        chroma_method,
                        fxg + ca_x,
                        fyg + ca_y,
                    );
                    r = sr.r;
                    g = (sr.g + sb.g) * 0.5;
                    b = sb.b;
                    a = (sr.a + sb.a) * 0.5;
                } else {
                    let s = sample(
                        src_ref,
                        wi,
                        hi,
                        params_ref.edge_mode,
                        params_ref.sampling,
                        fxg,
                        fyg,
                    );
                    r = s.r;
                    g = s.g;
                    b = s.b;
                    a = s.a;
                }

                if let Some(bbuf) = blur_ref {
                    let soft = sample(bbuf, wi, hi, params_ref.edge_mode, params_ref.sampling, fxg, fyg);
                    if params_ref.blur > 0.001 {
                        let bk = params_ref.blur;
                        r += (soft.r - r) * bk;
                        g += (soft.g - g) * bk;
                        b += (soft.b - b) * bk;
                        a += (soft.a - a) * bk;
                    } else if amt > 0.001 && u > 0.0 {
                        let refract_soft = clamp01(0.55 * u * u) * clamp01(amt);
                        r += (soft.r - r) * refract_soft;
                        g += (soft.g - g) * refract_soft;
                        b += (soft.b - b) * refract_soft;
                        a += (soft.a - a) * refract_soft;
                    }
                    if params_ref.frost > 0.0 {
                        r += (soft.r - r) * params_ref.frost;
                        g += (soft.g - g) * params_ref.frost;
                        b += (soft.b - b) * params_ref.frost;
                        a += (soft.a - a) * params_ref.frost;
                    }
                }

                if params_ref.tint_amount > 0.0 {
                    let tk = params_ref.tint_amount;
                    r *= 1.0 - tk + params_ref.tint_r * tk;
                    g *= 1.0 - tk + params_ref.tint_g * tk;
                    b *= 1.0 - tk + params_ref.tint_b * tk;
                }

                if has_light && u > 0.0 {
                    let slope = (sin_i / cos_i.max(0.25)) * soft_k;
                    let nx = ux * slope;
                    let ny = uy * slope;
                    let invn = inv_sqrt(nx * nx + ny * ny + 1.0);
                    let ndh = (nx * hx + ny * hy + hz) * invn;
                    let dir = clamp01(ndh);
                    let sheen = if ndh > 0.0 {
                        let nd2 = ndh * ndh;
                        let nd4 = nd2 * nd2;
                        nd4 * nd4
                    } else {
                        0.0
                    };
                    let dd = (nx - tgx).hypot(ny - tgy);
                    let glint = smoothstep01(clamp01(1.0 - dd * 4.0)) * 0.36;
                    let lum = clamp01(r * 0.299 + g * 0.587 + b * 0.114);
                    let atten = 1.0 - 0.72 * lum;
                    let spec =
                        (sheen * 0.08 * smoothstep01(u * 2.5) + glint) * params_ref.highlight * sharp_k;
                    let g1 = 1.0 - cos_i;
                    let fres = (g1 * g1) * 1.15 * params_ref.rim * (0.25 + 0.75 * dir) * sharp_k;
                    let rim_band = smoothstep01((u - 0.68) * 3.125);
                    let lit_dot = ux * lx + uy * ly;
                    let lit_arc = clamp01(lit_dot * 0.65 + 0.35);
                    let opp_arc = clamp01(-lit_dot);
                    let ring = rim_band
                        * rim_band
                        * (lit_arc * 0.78 + opp_arc * opp_arc * 0.22)
                        * 0.30
                        * params_ref.edge_highlight
                        * sharp_k;
                    let light_k = a * atten;
                    r += (spec * 0.98 + fres * 0.62 + ring * 0.90) * light_k;
                    g += (spec * 0.99 + fres * 0.76 + ring * 0.95) * light_k;
                    b += (spec * 1.00 + fres * 0.90 + ring * 1.00) * light_k;
                }

                // Composite with crisp outer anti-aliased silhouette ONLY (edge_feather stays inside).
                if aa < 1.0 {
                    let (mut br, mut bg_g, mut bb, mut ba) = (orr, org, orb, ora);
                    if let Some(bbuf) = blur_ref {
                        if params_ref.frost > 0.0 {
                            br += (bbuf[so] - br) * params_ref.frost;
                            bg_g += (bbuf[so + 1] - bg_g) * params_ref.frost;
                            bb += (bbuf[so + 2] - bb) * params_ref.frost;
                            ba += (bbuf[so + 3] - ba) * params_ref.frost;
                        }
                    }
                    if params_ref.tint_amount > 0.0 {
                        let tk = params_ref.tint_amount;
                        br *= 1.0 - tk + params_ref.tint_r * tk;
                        bg_g *= 1.0 - tk + params_ref.tint_g * tk;
                        bb *= 1.0 - tk + params_ref.tint_b * tk;
                    }
                    r = br + (r - br) * aa;
                    g = bg_g + (g - bg_g) * aa;
                    b = bb + (b - bb) * aa;
                    a = ba + (a - ba) * aa;
                }

                if params_ref.mix < 1.0 {
                    r = orr + (r - orr) * params_ref.mix;
                    g = org + (g - org) * params_ref.mix;
                    b = orb + (b - orb) * params_ref.mix;
                    a = ora + (a - ora) * params_ref.mix;
                }

                if a >= 0.0 {
                    r = r.clamp(0.0, a);
                    g = g.clamp(0.0, a);
                    b = b.clamp(0.0, a);
                } else {
                    r = r.max(0.0);
                    g = g.max(0.0);
                    b = b.max(0.0);
                    a = 0.0;
                }

                slice[o] = r;
                slice[o + 1] = g;
                slice[o + 2] = b;
                slice[o + 3] = a;
            }
        }
    };

    let threads = thread::available_parallelism()
        .map(|n| n.get())
        .unwrap_or(1)
        .min(h)
        .max(1);
    let total_px_floats = w * h * 4;
    if threads <= 1 || h < 64 {
        shade_rows(0, &mut px[..total_px_floats]);
    } else {
        let rows_per = h.div_ceil(threads);
        thread::scope(|scope| {
            for (ci, chunk) in px[..total_px_floats].chunks_mut(rows_per * w * 4).enumerate() {
                let start_y = ci * rows_per;
                scope.spawn(move || shade_rows(start_y, chunk));
            }
        });
    }

    Ok(())
}
