// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 MOSSLS
//
// mos_lens —— 玻璃透镜：一块圆形厚玻璃压在画面上，中心放大，边缘压边。
// 高度场是抛物面穹顶 + 可调宽度的压边环 + 可调羽化的外缘；
// 折射、色散、高光、边缘光、边缘高光各自独立。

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

// ---------------------------------------------------------------- 高度场

/// 抛物面穹顶 + 压边 + 外缘羽化，返回 (折射基准尺度, 法线增益)。
unsafe fn build_height(
    hb: *mut f32,
    gw: usize,
    gh: usize,
    size: f32,
    ax: f32,
    ay: f32,
    edge_w: f32,
    edge_f: f32,
    inv_g: f32,
) -> (f32, f32) {
    let wf = gw as f32;
    let hf = gh as f32;
    let min_full = minf(wf, hf) / inv_g;
    let rad_full = maxf(3.0, 0.5 * size * 0.01 * min_full);
    let rad = maxf(1.5, rad_full * inv_g);
    let inv_r = 1.0 / rad;
    let bw = clamp01(edge_w * 0.01) * 0.85;
    // 羽化至少留 1 个网格像素，避免硬切。
    let feather = 0.01 + clamp01(edge_f * 0.01) * 0.55;

    let mut y = 0;
    while y < gh {
        let dy = (y as f32 + 0.5) - ay;
        let row = y * gw;
        let mut x = 0;
        while x < gw {
            let dx = (x as f32 + 0.5) - ax;
            let q = sqrtf(dx * dx + dy * dy) * inv_r;
            let v = if q >= 1.0 {
                0.0
            } else {
                let mut h = 1.0 - q * q;
                if bw > 0.02 {
                    // 边缘压边：一圈正高度，让最外沿的法线反向，
                    // 采样被推到外侧，形成透镜的压缩环。
                    let s = clamp01((q - (1.0 - bw)) / bw);
                    // 两端导数为 0 的平滑鼓包：压边和穹顶接得上，不会留一圈折痕。
                    // 幅度只取 0.14：再高采样会被推到画面外，压边里全是折返的碎点。
                    let bump = 16.0 * s * s * (1.0 - s) * (1.0 - s);
                    h += 0.14 * bump;
                }
                // 外缘羽化：在最后一段半径里平滑归零，边界不再是刀切。
                h * smoothstep01((1.0 - q) / feather)
            };
            *hb.add(row + x) = v;
            x += 1;
        }
        y += 1;
    }
    // k = 2·disp/R² ≈ 0.56，中心约 2.3× 放大。
    (0.28 * rad_full * rad_full, 0.6 * rad)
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
    let inv_g = 0.5;
    let gw = maxf(2.0, floorf(wf * inv_g)) as usize;
    let gh = maxf(2.0, floorf(hf * inv_g)) as usize;
    let gn = gw * gh;

    let hbuf = arena_alloc(gn * 4) as *mut f32;
    let gbuf = arena_alloc(gn * 4) as *mut f32;
    let src = arena_alloc(n * 16) as *mut f32;
    let long = if w > h { w } else { h };
    let pre = arena_alloc((long + 1) * 16) as *mut f32;
    if hbuf.is_null() || gbuf.is_null() || src.is_null() || pre.is_null() {
        return 1;
    }
    let mut blur_buf: *mut f32 = core::ptr::null_mut();
    let mut bw = 0usize;
    let mut bh = 0usize;
    if frost > 0.001 || blur > 0.001 {
        bw = maxf(2.0, floorf(wf * 0.5)) as usize;
        bh = maxf(2.0, floorf(hf * 0.5)) as usize;
        blur_buf = arena_alloc(bw * bh * 16) as *mut f32;
        if blur_buf.is_null() {
            return 1;
        }
    }

    unsafe {
        let mut i = 0;
        while i < n4 {
            *src.add(i) = *px.add(i);
            i += 1;
        }

        let (base_disp, normal_gain) = build_height(
            hbuf,
            gw,
            gh,
            size,
            ax * inv_g,
            ay * inv_g,
            edge_w,
            edge_f,
            inv_g,
        );
        make_gradients(hbuf, gbuf, gw, gh);
        // 半分辨率高度场是分片线性的，压边这种高曲率处直接插值会留下
        // 一圈圈阶梯。给梯度做一次约 1 像素的低通，法线变平滑，
        // 压边的“编织”噪声随之消失，代价只有半分辨率上的两趟扫描。
        blur1_inplace(hbuf, gw, gh, 1.5, pre);
        blur1_inplace(gbuf, gw, gh, 1.5, pre);

        if !blur_buf.is_null() {
            let mut by = 0;
            while by < bh {
                let sy0 = by * 2;
                let sy1 = minf((sy0 + 1) as f32, hf - 1.0) as usize;
                let mut bx = 0;
                while bx < bw {
                    let sx0 = bx * 2;
                    let sx1 = minf((sx0 + 1) as f32, wf - 1.0) as usize;
                    let o00 = (sy0 * w + sx0) * 4;
                    let o01 = (sy0 * w + sx1) * 4;
                    let o10 = (sy1 * w + sx0) * 4;
                    let o11 = (sy1 * w + sx1) * 4;
                    let d = (by * bw + bx) * 4;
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
            // 磨砂和镜内模糊共用这一份半分辨率模糊层，半径取两者较大值：
            // 模糊层只建一次，逐像素最多采样一次。
            let frost_radius = frost * 0.035 * min_dim * 0.5;
            let blur_radius = blur * 0.045 * min_dim * 0.5;
            let radius = maxf(frost_radius, blur_radius);
            blur_inplace(blur_buf, bw, bh, radius, pre);
        }

        let amt = amount * 0.01;
        let disp_scale = base_disp * amt;
        let sharp_k = 1.0 - frost * 0.75;
        let soft_k = 1.0 - frost * 0.35;
        let disp_k = inv_g * disp_scale * soft_k;
        let rad_full = maxf(3.0, 0.5 * size * 0.01 * min_dim);
        let dmax = rad_full * 1.15;
        // 镜内模糊只作用在镜片覆盖范围内：用与外缘羽化同一段过渡收边，
        // 盘外保持原样，盘边不会出现一刀切的模糊边界。
        let blur_feather = 0.01 + clamp01(edge_f * 0.01) * 0.55;
        let inv_rad2 = 1.0 / (rad_full * rad_full);
        let inv_mask_span = 1.0 / (1.0 - (1.0 - blur_feather) * (1.0 - blur_feather));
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
        let edge_k = clamp01(edge_f * 0.01);
        let ring_lo = 0.9 - edge_k * 0.45;
        let ring_slope = 1.2 + edge_k * 1.2;
        let gwi = gw as i32;
        let ghi = gh as i32;
        let gx_base = hbuf as *const f32;
        let gy_base = gbuf as *const f32;

        let mut y = 0;
        while y < h {
            let row = y * w;
            let gy_pos = y as f32 * inv_g;
            let mut x = 0;
            while x < w {
                let i = row + x;
                let (gx, gy) = grad_at(gx_base, gy_base, gwi, ghi, x as f32 * inv_g, gy_pos);
                let o = i * 4;
                let orr = *px.add(o);
                let org = *px.add(o + 1);
                let orb = *px.add(o + 2);
                let ora = *px.add(o + 3);

                let mut dx = gx * disp_k;
                let mut dy = gy * disp_k;
                if dx > dmax {
                    dx = dmax;
                } else if dx < -dmax {
                    dx = -dmax;
                }
                if dy > dmax {
                    dy = dmax;
                } else if dy < -dmax {
                    dy = -dmax;
                }

                let fxg = x as f32 + dx;
                let fyg = y as f32 + dy;

                let blur_gate = if blur > 0.0 {
                    let cdx = x as f32 + 0.5 - ax;
                    let cdy = y as f32 + 0.5 - ay;
                    smoothstep01((1.0 - (cdx * cdx + cdy * cdy) * inv_rad2) * inv_mask_span)
                } else {
                    0.0
                };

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

                if !blur_buf.is_null() && (blur_gate > 0.0 || frost > 0.0) {
                    let soft = sample(
                        blur_buf,
                        bw as i32,
                        bh as i32,
                        edge,
                        sampling,
                        fxg * 0.5,
                        fyg * 0.5,
                    );
                    // 镜内模糊：镜片覆盖范围内整块内容换成模糊层，糊的程度
                    // 由模糊半径决定；边界按外缘羽化淡出。压边、高光仍用
                    // 下面的清晰梯度算。
                    if blur_gate > 0.0 {
                        r += (soft.r - r) * blur_gate;
                        g += (soft.g - g) * blur_gate;
                        b += (soft.b - b) * blur_gate;
                        a += (soft.a - a) * blur_gate;
                    }
                    // 磨砂只负责轻散射感，在（可能已模糊的）结果上再混一点。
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

                if highlight > 0.0 || rim > 0.0 || edge_highlight > 0.0 {
                    let nx = -gx * normal_gain * soft_k;
                    let ny = -gy * normal_gain * soft_k;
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
                    let tt = clampf(1.0 - dd * 12.0, 0.0, 1.0);
                    let glint = tt * tt * (3.0 - 2.0 * tt);
                    // 亮背景上的玻璃只该被“提亮”，整圈烧成纯白就不像玻璃了。
                    // 按折射后的亮度衰减叠加光，暗背景几乎不减。
                    let lum = clamp01(r * 0.299 + g * 0.587 + b * 0.114);
                    let atten = 1.0 - 0.75 * lum;
                    let spec = (sheen * 0.12 + glint * 0.55) * highlight * sharp_k;
                    let g1 = 1.0 - invn;
                    let g2 = g1 * g1;
                    let g4 = g2 * g2;
                    let fres = g4 * g1 * rim * (0.6 + 1.4 * dir) * sharp_k;
                    let e = clamp01((n2 - ring_lo) * ring_slope);
                    let e2 = e * e * (3.0 - 2.0 * e);
                    let ring = e2 * edge_highlight * (0.12 + 0.88 * dir) * 0.55 * sharp_k;
                    let light_k = a * atten;
                    r += (spec * 0.98 + fres * 0.62 + ring * 0.90) * light_k;
                    g += (spec * 0.99 + fres * 0.76 + ring * 0.95) * light_k;
                    b += (spec * 1.00 + fres * 0.90 + ring * 1.00) * light_k;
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
