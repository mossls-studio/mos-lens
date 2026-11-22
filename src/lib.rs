// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 MOSSLS
//
// mos_lens —— 玻璃透镜：一块圆形厚玻璃压在画面上，中心放大，边缘顺滑过渡。
// 逐像素解析圆形透镜：单调凸透镜光学曲线把中心放大与边缘透射融为一体；
// 羽化严格作用在透镜内部，镜外零泄漏；折射区带轻柔光学滤波，避免细节过锐或折返噪点。

#![no_std]

mod kit;

use core::panic::PanicInfo;
use kit::*;

static MANIFEST: &[u8] = include_bytes!(env!("MOS_MANIFEST_FILE"));

#[panic_handler]
fn on_panic(_: &PanicInfo) -> ! {
    core::arch::wasm32::unreachable()
}

#[no_mangle]
pub extern "C" fn ec_api_version() -> i32 {
    1
}

#[no_mangle]
pub extern "C" fn ec_manifest_ptr() -> i32 {
    MANIFEST.as_ptr() as i32
}

#[no_mangle]
pub extern "C" fn ec_manifest_len() -> i32 {
    MANIFEST.len() as i32
}

#[no_mangle]
pub extern "C" fn ec_alloc(n: i32) -> i32 {
    arena_reset(n.max(16) as usize)
}

// ---------------------------------------------------------------- 渲染

#[no_mangle]
pub extern "C" fn ec_render(
    pixels: i32,
    width: i32,
    height: i32,
    params: i32,
    nparams: i32,
    _time: f64,
    _scale: f64,
) -> i32 {
    if width <= 0 || height <= 0 || pixels == 0 || params == 0 {
        return 0;
    }
    if nparams < 21 {
        return 1;
    }
    let w = width as usize;
    let h = height as usize;
    let n = w * h;
    if n == 0 || n > 16_000_000 {
        return 1;
    }
    let wf = w as f32;
    let hf = h as f32;
    let min_dim = minf(wf, hf);

    let px = pixels as *mut f32;
    let prm = params as *const f64;
    let p = |i: usize| -> f32 {
        let v = unsafe { *prm.add(i) };
        if v.is_finite() {
            v as f32
        } else {
            0.0
        }
    };

    let amount = clampf(p(0), 0.0, 300.0);
    let size = clampf(p(1), 0.0, 100.0);
    let ax = clampf(p(2), 0.0, wf - 1.0);
    let ay = clampf(p(3), 0.0, hf - 1.0);
    let edge_w = clampf(p(4), 0.0, 100.0);
    let edge_f = clampf(p(5), 0.0, 100.0);
    let dispersion = clamp01(p(6) * 0.01);
    let highlight = clampf(p(7), 0.0, 300.0) * 0.01;
    let edge_highlight = clampf(p(8), 0.0, 300.0) * 0.01;
    let light_angle = p(9);
    let rim = clampf(p(10), 0.0, 300.0) * 0.01;
    let frost = clamp01(p(11) * 0.01);
    let blur = clamp01(p(12) * 0.01);
    let tint_r = clamp01(p(13));
    let tint_g = clamp01(p(14));
    let tint_b = clamp01(p(15));
    let tint_amount = clamp01(p(17) * 0.01);
    let sampling = p(18) as i32;
    let edge = p(19) as i32;
    let mix = clamp01(p(20) * 0.01);

    if mix <= 0.0
        || (amount <= 0.0
            && frost <= 0.0
            && blur <= 0.0
            && tint_amount <= 0.0
            && highlight <= 0.0
            && edge_highlight <= 0.0
            && rim <= 0.0)
    {
        return 0;
    }

    let wi = w as i32;
    let hi = h as i32;
    let n4 = n * 4;
    let amt = amount * 0.01;

    let src = arena_alloc(n * 16) as *mut f32;
    if src.is_null() {
        return 1;
    }
    let mut blur_buf: *mut f32 = core::ptr::null_mut();
    let mut pre: *mut f32 = core::ptr::null_mut();
    let mut bw_pix = 0usize;
    let mut bh_pix = 0usize;
    if frost > 0.001 || blur > 0.001 || amount > 0.001 {
        bw_pix = maxf(2.0, floorf(wf * 0.5)) as usize;
        bh_pix = maxf(2.0, floorf(hf * 0.5)) as usize;
        let long = if w > h { w } else { h };
        pre = arena_alloc((long + 1) * 16) as *mut f32;
        blur_buf = arena_alloc(bw_pix * bh_pix * 16) as *mut f32;
        if pre.is_null() || blur_buf.is_null() {
            return 1;
        }
    }

    unsafe {
        let mut i = 0;
        while i < n4 {
            *src.add(i) = *px.add(i);
            i += 1;
        }

        if !blur_buf.is_null() {
            let mut by = 0;
            while by < bh_pix {
                let sy0 = by * 2;
                let sy1 = minf((sy0 + 1) as f32, hf - 1.0) as usize;
                let mut bx = 0;
                while bx < bw_pix {
                    let sx0 = bx * 2;
                    let sx1 = minf((sx0 + 1) as f32, wf - 1.0) as usize;
                    let o00 = (sy0 * w + sx0) * 4;
                    let o01 = (sy0 * w + sx1) * 4;
                    let o10 = (sy1 * w + sx0) * 4;
                    let o11 = (sy1 * w + sx1) * 4;
                    let d = (by * bw_pix + bx) * 4;
                    let mut c = 0;
                    while c < 4 {
                        *blur_buf.add(d + c) = (*src.add(o00 + c)
                            + *src.add(o01 + c)
                            + *src.add(o10 + c)
                            + *src.add(o11 + c))
                            * 0.25;
                        c += 1;
                    }
                    bx += 1;
                }
                by += 1;
            }
            // 柔和光学预滤波 + 镜内模糊 + 磨砂共用同一半分辨率模糊层。
            let refract_soft_r = if amount > 0.001 {
                clampf(0.0042 * min_dim * 0.5 * minf(amt, 1.5), 0.75, 2.8)
            } else {
                0.0
            };
            let frost_r = frost * 0.035 * min_dim * 0.5;
            let blur_r = blur * 0.045 * min_dim * 0.5;
            let radius = maxf(maxf(frost_r, blur_r), refract_soft_r);
            blur_inplace(blur_buf, bw_pix, bh_pix, radius, pre);
        }

        let sharp_k = 1.0 - frost * 0.75;
        let soft_k = 1.0 - frost * 0.35;
        let rad_full = maxf(3.0, 0.5 * size * 0.01 * min_dim);
        let inv_rad = 1.0 / rad_full;
        let rad2 = rad_full * rad_full;
        let feath = clamp01(edge_f * 0.01);
        let feath_w = feath * 0.78;
        let soft_feather = feath_w >= 0.025;
        let rim_center = 1.0 - feath_w * 0.30;
        let bw = clamp01(edge_w * 0.01);
        let bevel_start = 1.0 - (0.14 + 0.56 * bw);
        let inv_bevel_span = 1.0 / maxf(1.0 - bevel_start, 0.01);
        let ca = dispersion * 0.10;
        let la = light_angle * PI / 180.0;
        let lx = fcos(la);
        let ly = -fsin(la);
        let lz = 0.75;
        let inv_hl = inv_sqrt(lx * lx + ly * ly + (lz + 1.0) * (lz + 1.0));
        let hx = lx * inv_hl;
        let hy = ly * inv_hl;
        let hz = (lz + 1.0) * inv_hl;
        let tint_k = tint_amount;
        let tgx = hx / hz;
        let tgy = hy / hz;
        let two_phase = ca > 0.005;
        let chroma_method = if sampling == 1 { 0 } else { sampling };
        let rim_w = maxf(0.08, bw * 0.42);
        let inv_rim_w = 1.0 / rim_w;
        let has_light = highlight > 0.0 || rim > 0.0 || edge_highlight > 0.0;
        let bwi = bw_pix as i32;
        let bhi = bh_pix as i32;

        let mut y = 0;
        while y < h {
            let row = y * w;
            let cdy = y as f32 + 0.5 - ay;
            let cdy2 = cdy * cdy;
            let mut x = 0;
            while x < w {
                let cdx = x as f32 + 0.5 - ax;
                let r2 = cdx * cdx + cdy2;

                // 镜外：若无全局磨砂和染色，直接跳过（零泄漏、零改动）。
                if r2 >= rad2 {
                    if frost > 0.0 || tint_k > 0.0 {
                        let o = (row + x) * 4;
                        let orr = *px.add(o);
                        let org = *px.add(o + 1);
                        let orb = *px.add(o + 2);
                        let ora = *px.add(o + 3);
                        let (mut r, mut g, mut b, mut a) = (orr, org, orb, ora);

                        if !blur_buf.is_null() && frost > 0.0 {
                            let soft = sample(
                                blur_buf,
                                bwi,
                                bhi,
                                edge,
                                sampling,
                                x as f32 * 0.5,
                                y as f32 * 0.5,
                            );
                            r += (soft.r - r) * frost;
                            g += (soft.g - g) * frost;
                            b += (soft.b - b) * frost;
                            a += (soft.a - a) * frost;
                        }
                        if tint_k > 0.0 {
                            r *= 1.0 - tint_k + tint_r * tint_k;
                            g *= 1.0 - tint_k + tint_g * tint_k;
                            b *= 1.0 - tint_k + tint_b * tint_k;
                        }
                        if mix < 1.0 {
                            r = orr + (r - orr) * mix;
                            g = org + (g - org) * mix;
                            b = orb + (b - orb) * mix;
                            a = ora + (a - ora) * mix;
                        }
                        if a >= 0.0 {
                            r = clampf(r, 0.0, a);
                            g = clampf(g, 0.0, a);
                            b = clampf(b, 0.0, a);
                        } else {
                            r = maxf(0.0, r);
                            g = maxf(0.0, g);
                            b = maxf(0.0, b);
                            a = 0.0;
                        }
                        *px.add(o) = r;
                        *px.add(o + 1) = g;
                        *px.add(o + 2) = b;
                        *px.add(o + 3) = a;
                    }
                    x += 1;
                    continue;
                }

                let o = (row + x) * 4;
                let orr = *px.add(o);
                let org = *px.add(o + 1);
                let orb = *px.add(o + 2);
                let ora = *px.add(o + 3);

                let rad_d = sqrtf(r2);
                let q = rad_d * inv_rad;
                let (ux, uy) = if rad_d > 1.0e-5 {
                    (cdx / rad_d, cdy / rad_d)
                } else {
                    (0.0, 0.0)
                };

                // 镜内羽化遮罩：严格约束在 q < 1.0 的透镜内部。
                // 分离空间变形与透明混合：有羽化时位移在羽化带内平滑归零，绝不与原图做宽范围透明重影混合。
                let aa = smoothstep01((1.0 - q) * rad_full * 0.67);
                let in_mask = if feath_w > 0.001 {
                    smoothstep01((1.0 - q) / feath_w)
                } else {
                    1.0
                };
                let opt_mask = minf(aa, in_mask);
                let (disp_m, edge_alpha) = if soft_feather {
                    (in_mask, aa)
                } else {
                    (1.0, opt_mask)
                };

                // 统一单调凸透镜光学曲线：中心放大与边缘透射融为一体，无反折双环割裂。
                let u_b = clamp01((q - bevel_start) * inv_bevel_span);
                let b_curve = u_b * u_b * (2.0 - u_b);
                let pull_raw = (0.58 * q + bw * 0.42 * b_curve) * amt * soft_k * disp_m;
                let max_pull = 0.90;
                let pull = (max_pull * pull_raw) / (max_pull + pull_raw);
                let dx = -ux * (pull * rad_full);
                let dy = -uy * (pull * rad_full);

                let fxg = x as f32 + dx;
                let fyg = y as f32 + dy;

                let (mut r, mut g, mut b, mut a);
                if two_phase {
                    let sr = sample(
                        src,
                        wi,
                        hi,
                        edge,
                        chroma_method,
                        x as f32 + dx * (1.0 - ca),
                        y as f32 + dy * (1.0 - ca),
                    );
                    let sb = sample(
                        src,
                        wi,
                        hi,
                        edge,
                        chroma_method,
                        x as f32 + dx * (1.0 + ca),
                        y as f32 + dy * (1.0 + ca),
                    );
                    r = sr.r;
                    g = (sr.g + sb.g) * 0.5;
                    b = sb.b;
                    a = (sr.a + sb.a) * 0.5;
                } else {
                    let s = sample(src, wi, hi, edge, sampling, fxg, fyg);
                    r = s.r;
                    g = s.g;
                    b = s.b;
                    a = s.a;
                }

                if !blur_buf.is_null() {
                    let soft = sample(blur_buf, bwi, bhi, edge, sampling, fxg * 0.5, fyg * 0.5);
                    if blur > 0.001 {
                        // 镜内模糊：按羽化遮罩在同一折射坐标上平滑融回清晰采样，零重影。
                        r += (soft.r - r) * opt_mask;
                        g += (soft.g - g) * opt_mask;
                        b += (soft.b - b) * opt_mask;
                        a += (soft.a - a) * opt_mask;
                    } else if amount > 0.001 {
                        // 折射区与羽化过渡带轻柔滤波，防止细节过锐。
                        let refract_soft = clamp01(0.14 + 0.50 * q * q + 0.30 * (1.0 - in_mask))
                            * clamp01(amt)
                            * opt_mask;
                        r += (soft.r - r) * refract_soft;
                        g += (soft.g - g) * refract_soft;
                        b += (soft.b - b) * refract_soft;
                        a += (soft.a - a) * refract_soft;
                    }
                    if frost > 0.0 {
                        r += (soft.r - r) * frost;
                        g += (soft.g - g) * frost;
                        b += (soft.b - b) * frost;
                        a += (soft.a - a) * frost;
                    }
                }

                if tint_k > 0.0 {
                    r *= 1.0 - tint_k + tint_r * tint_k;
                    g *= 1.0 - tint_k + tint_g * tint_k;
                    b *= 1.0 - tint_k + tint_b * tint_k;
                }

                if has_light {
                    let slope = (0.72 * q + bw * 1.15 * b_curve) * soft_k;
                    let nx = ux * slope;
                    let ny = uy * slope;
                    let n2 = nx * nx + ny * ny;
                    let invn = inv_sqrt(n2 + 1.0);
                    let ndh = (nx * hx + ny * hy + hz) * invn;
                    let dir = clamp01(ndh);
                    let sheen = if ndh > 0.0 {
                        let nd2 = ndh * ndh;
                        let nd4 = nd2 * nd2;
                        nd4 * nd4
                    } else {
                        0.0
                    };
                    let ddx = nx - tgx;
                    let ddy = ny - tgy;
                    let dd = sqrtf(ddx * ddx + ddy * ddy);
                    let glint = smoothstep01(clamp01(1.0 - dd * 4.0)) * 0.34;
                    let lum = clamp01(r * 0.299 + g * 0.587 + b * 0.114);
                    let atten = 1.0 - 0.72 * lum;
                    let spec = (sheen * 0.08 * smoothstep01(q * 2.2) + glint) * highlight * sharp_k;
                    let g1 = 1.0 - invn;
                    let fres = (g1 * g1) * 1.35 * rim * (0.25 + 0.75 * dir) * sharp_k;
                    let rim_band = smoothstep01((q - (rim_center - rim_w)) * inv_rim_w) * opt_mask;
                    let lit_dot = ux * lx + uy * ly;
                    let lit_arc = clamp01(lit_dot * 0.65 + 0.35);
                    let opp_arc = clamp01(-lit_dot);
                    let ring = rim_band
                        * rim_band
                        * (lit_arc * 0.75 + opp_arc * opp_arc * 0.25)
                        * 0.32
                        * edge_highlight
                        * sharp_k;
                    let light_k = a * atten * opt_mask;
                    r += (spec * 0.98 + fres * 0.62 + ring * 0.90) * light_k;
                    g += (spec * 0.99 + fres * 0.76 + ring * 0.95) * light_k;
                    b += (spec * 1.00 + fres * 0.90 + ring * 1.00) * light_k;
                }

                // 仅在最外沿抗锯齿（或 0 羽化硬边）时与背景做窄混合，彻底消除宽羽化重影。
                if edge_alpha < 1.0 {
                    let (mut br, mut bg_g, mut bb, mut ba) = (orr, org, orb, ora);
                    if !blur_buf.is_null() && frost > 0.0 {
                        let soft = sample(
                            blur_buf,
                            bwi,
                            bhi,
                            edge,
                            sampling,
                            x as f32 * 0.5,
                            y as f32 * 0.5,
                        );
                        br += (soft.r - br) * frost;
                        bg_g += (soft.g - bg_g) * frost;
                        bb += (soft.b - bb) * frost;
                        ba += (soft.a - ba) * frost;
                    }
                    if tint_k > 0.0 {
                        br *= 1.0 - tint_k + tint_r * tint_k;
                        bg_g *= 1.0 - tint_k + tint_g * tint_k;
                        bb *= 1.0 - tint_k + tint_b * tint_k;
                    }
                    r = br + (r - br) * edge_alpha;
                    g = bg_g + (g - bg_g) * edge_alpha;
                    b = bb + (b - bb) * edge_alpha;
                    a = ba + (a - ba) * edge_alpha;
                }

                if mix < 1.0 {
                    r = orr + (r - orr) * mix;
                    g = org + (g - org) * mix;
                    b = orb + (b - orb) * mix;
                    a = ora + (a - ora) * mix;
                }

                if a >= 0.0 {
                    r = clampf(r, 0.0, a);
                    g = clampf(g, 0.0, a);
                    b = clampf(b, 0.0, a);
                } else {
                    r = maxf(0.0, r);
                    g = maxf(0.0, g);
                    b = maxf(0.0, b);
                    a = 0.0;
                }

                *px.add(o) = r;
                *px.add(o + 1) = g;
                *px.add(o + 2) = b;
                *px.add(o + 3) = a;

                x += 1;
            }
            y += 1;
        }
    }

    0
}
