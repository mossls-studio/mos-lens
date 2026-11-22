"""mos_透镜 v2.0.0 外部辅助程序协议、形状、放大镜、内过渡羽化与视觉样张自测。

用法：
  python tools/test_helper.py [effectcraft-helper-mos-lens.exe 路径]
"""

import array
import json
import math
import os
import queue
import struct
import subprocess
import sys
import tempfile
import threading
import time
import zlib

PROTO = 1
EFFECT = "mos.lens"
HERE = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
OUT_DIR = os.path.join(HERE, "tests", "out")


class Helper:
    def __init__(self, exe, env_extra=None):
        env = dict(os.environ)
        if env_extra:
            env.update(env_extra)
        self.proc = subprocess.Popen(
            [exe, "--effectcraft-helper"],
            stdin=subprocess.PIPE,
            stdout=subprocess.PIPE,
            stderr=subprocess.DEVNULL,
            bufsize=0,
            env=env,
        )
        self.q = queue.Queue()
        threading.Thread(target=self._read, daemon=True).start()

    def _read(self):
        for raw in self.proc.stdout:
            line = raw.decode("utf-8", "replace").strip()
            if not line:
                continue
            if line.startswith("@ec-helper "):
                line = line[len("@ec-helper "):]
            try:
                self.q.put(json.loads(line))
            except ValueError:
                self.q.put({"op": "@@raw", "line": line})

    def send(self, obj):
        self.proc.stdin.write((json.dumps(obj) + "\n").encode("utf-8"))
        self.proc.stdin.flush()

    def recv(self, timeout=15.0):
        return self.q.get(timeout=timeout)

    def drain(self):
        while True:
            try:
                self.q.get_nowait()
            except queue.Empty:
                return

    def close(self):
        try:
            self.proc.stdin.close()
        except OSError:
            pass
        try:
            self.proc.wait(timeout=5)
        except subprocess.TimeoutExpired:
            self.proc.kill()


def make_params(w=960, h=540, **overrides):
    # 28 UI params flattened to 32 f64 slots
    defaults = [
        0.0,                        # 0 shape
        60.0,                       # 1 size
        w * 0.5, h * 0.5,           # 2,3 anchor (buffer px)
        100.0,                      # 4 aspect
        0.0,                        # 5 shape_angle
        5.0,                        # 6 sides
        48.0,                       # 7 star_inner
        12.0,                       # 8 roundness
        35.0,                       # 9 center_flat
        125.0,                      # 10 center_zoom
        35.0,                       # 11 edge_feather
        -1.0,                       # 12 custom_layer
        0.0,                        # 13 custom_channel
        0.0,                        # 14 custom_invert
        18.0,                       # 15 custom_threshold
        100.0,                      # 16 amount
        14.0,                       # 17 dispersion
        100.0,                      # 18 highlight
        75.0,                       # 19 edge_highlight
        135.0,                      # 20 light_angle
        45.0,                       # 21 rim
        0.0,                        # 22 frost
        0.0,                        # 23 blur
        0.72, 0.88, 1.0, 1.0,       # 24..27 tint
        0.0,                        # 28 tint_amount
        0.0,                        # 29 sampling
        0.0,                        # 30 edge_mode
        100.0,                      # 31 mix
    ]
    idx = {
        "shape": 0, "size": 1, "ax": 2, "ay": 3, "aspect": 4, "shape_angle": 5,
        "sides": 6, "star_inner": 7, "roundness": 8, "center_flat": 9,
        "center_zoom": 10, "edge_feather": 11,
        "custom_layer": 12, "custom_channel": 13, "custom_invert": 14, "custom_threshold": 15,
        "amount": 16, "dispersion": 17, "highlight": 18, "edge_highlight": 19,
        "light_angle": 20, "rim": 21, "frost": 22, "blur": 23,
        "tint_r": 24, "tint_g": 25, "tint_b": 26, "tint_a": 27, "tint_amount": 28,
        "sampling": 29, "edge_mode": 30, "mix": 31,
    }
    p = list(defaults)
    for k, v in overrides.items():
        p[idx[k]] = float(v)
    return p


def write_frame(fh, offset, floats):
    arr = array.array("f", floats)
    if sys.byteorder != "little":
        arr.byteswap()
    fh.seek(offset)
    fh.write(arr.tobytes())
    fh.flush()


def read_frame(fh, offset, n_floats):
    fh.seek(offset)
    raw = fh.read(n_floats * 4)
    arr = array.array("f")
    arr.frombytes(raw)
    if sys.byteorder != "little":
        arr.byteswap()
    return arr


def save_png(path, w, h, floats):
    os.makedirs(os.path.dirname(path), exist_ok=True)
    raw_rows = bytearray()
    stride = w * 4
    for y in range(h):
        raw_rows.append(0)
        row_start = y * stride
        row = bytearray(stride)
        for x in range(w):
            o = row_start + x * 4
            r, g, b, a = floats[o], floats[o + 1], floats[o + 2], floats[o + 3]
            if a > 1e-4:
                inv = 1.0 / a
                rr = int(max(0.0, min(1.0, r * inv)) * 255.0 + 0.5)
                gg = int(max(0.0, min(1.0, g * inv)) * 255.0 + 0.5)
                bb = int(max(0.0, min(1.0, b * inv)) * 255.0 + 0.5)
            else:
                rr = gg = bb = 0
            aa = int(max(0.0, min(1.0, a)) * 255.0 + 0.5)
            xo = x * 4
            row[xo] = rr
            row[xo + 1] = gg
            row[xo + 2] = bb
            row[xo + 3] = aa
        raw_rows.extend(row)

    def chunk(tag, data):
        return (
            struct.pack(">I", len(data))
            + tag
            + data
            + struct.pack(">I", zlib.crc32(tag + data) & 0xFFFFFFFF)
        )

    ihdr = struct.pack(">IIBBBBB", w, h, 8, 6, 0, 0, 0)
    idat = zlib.compress(bytes(raw_rows), 3)
    png = b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", ihdr) + chunk(b"IDAT", idat) + chunk(b"IEND", b"")
    with open(path, "wb") as f:
        f.write(png)


def crop_zoom(floats, w, h, x0, y0, cw, ch, zoom=3):
    zw = cw * zoom
    zh = ch * zoom
    out = array.array("f", [0.0] * (zw * zh * 4))
    for sy in range(ch):
        src_y = min(h - 1, max(0, y0 + sy))
        for sx in range(cw):
            src_x = min(w - 1, max(0, x0 + sx))
            so = (src_y * w + src_x) * 4
            r, g, b, a = floats[so], floats[so + 1], floats[so + 2], floats[so + 3]
            for zy in range(zoom):
                dy = sy * zoom + zy
                row_off = (dy * zw + sx * zoom) * 4
                for zx in range(zoom):
                    do = row_off + zx * 4
                    out[do] = r
                    out[do + 1] = g
                    out[do + 2] = b
                    out[do + 3] = a
    return zw, zh, out


def make_test_card(w, h):
    out = array.array("f", [0.0] * (w * h * 4))
    for y in range(h):
        ny = y / max(1, h - 1)
        row = y * w * 4
        for x in range(w):
            nx = x / max(1, w - 1)
            r = 0.12 + 0.45 * nx + 0.12 * math.sin(ny * 8.0)
            g = 0.16 + 0.50 * (1.0 - ny) + 0.14 * math.sin(nx * 10.0)
            b = 0.25 + 0.58 * ny + 0.15 * math.cos(nx * 6.0)
            # Fine grid to verify magnifying glass enlargement & rim bending
            if (x % 32) < 2 or (y % 32) < 2:
                r = r * 0.35 + 0.62
                g = g * 0.35 + 0.62
                b = b * 0.35 + 0.65
            # Center bullseye cross-hatch (to verify crisp magnification inside center_flat)
            dx = x - w * 0.5
            dy = y - h * 0.5
            if abs(dx) < 85 and abs(dy) < 85:
                if (int(dx + 1000) % 16) < 2 or (int(dy + 1000) % 16) < 2:
                    r, g, b = 0.98, 0.85, 0.25
            for bx, by, br, col in [
                (0.24 * w, 0.28 * h, 0.08 * h, (0.98, 0.55, 0.20)),
                (0.74 * w, 0.34 * h, 0.09 * h, (0.25, 0.88, 0.96)),
                (0.65 * w, 0.74 * h, 0.08 * h, (0.95, 0.32, 0.65)),
            ]:
                d2 = (x - bx) ** 2 + (y - by) ** 2
                if d2 < br * br:
                    k = (1.0 - d2 / (br * br)) ** 2
                    r += (col[0] - r) * k * 0.85
                    g += (col[1] - g) * k * 0.85
                    b += (col[2] - b) * k * 0.85
            o = row + x * 4
            out[o] = max(0.0, min(1.0, r))
            out[o + 1] = max(0.0, min(1.0, g))
            out[o + 2] = max(0.0, min(1.0, b))
            out[o + 3] = 1.0
    return out


def make_alpha_map(w, h):
    """Bold rounded pill + clover/shield shape on transparent alpha."""
    out = array.array("f", [0.0] * (w * h * 4))
    cx, cy = w * 0.5, h * 0.5
    for y in range(h):
        row = y * w * 4
        dy = y - cy
        for x in range(w):
            dx = x - cx
            # Pill bar + top circle overlapping smoothly into a glass badge
            d_box = math.hypot(max(abs(dx) - 120.0, 0.0), max(abs(dy) - 45.0, 0.0)) - 65.0
            d_top = math.hypot(dx, dy + 60.0) - 95.0
            d = min(d_box, d_top)
            a = max(0.0, min(1.0, 0.5 - d))
            if a > 0.0:
                o = row + x * 4
                out[o] = a
                out[o + 1] = a
                out[o + 2] = a
                out[o + 3] = a
    return out


def make_luma_map(w, h):
    """Soft lit radial blob / ring shape on black background."""
    out = array.array("f", [0.0] * (w * h * 4))
    cx, cy = w * 0.48, h * 0.5
    for y in range(h):
        row = y * w * 4
        dy = (y - cy) / (h * 0.34)
        for x in range(w):
            dx = (x - cx) / (h * 0.44)
            r = math.hypot(dx, dy)
            v = max(0.0, min(1.0, 1.0 - r * r * 0.72)) if r < 1.18 else 0.0
            if r >= 0.95:
                v *= max(0.0, min(1.0, (1.18 - r) / 0.23))
            o = row + x * 4
            out[o] = v
            out[o + 1] = v * 0.96
            out[o + 2] = v * 0.90
            out[o + 3] = 1.0
    return out


results = []


def check(name, ok, detail=""):
    results.append((name, ok, detail))
    print(("  PASS  " if ok else "  FAIL  ") + name + (("  <- " + detail) if detail else ""))


def diff_stats(a, b, n_floats, region=None, w=960):
    max_d = 0.0
    changed_px = 0
    total_px = 0
    if region is None:
        total_px = n_floats // 4
        for i in range(0, n_floats, 4):
            d = max(abs(a[i] - b[i]), abs(a[i + 1] - b[i + 1]), abs(a[i + 2] - b[i + 2]), abs(a[i + 3] - b[i + 3]))
            if d > max_d:
                max_d = d
            if d > 0.004:
                changed_px += 1
    else:
        x0, y0, x1, y1 = region
        for y in range(y0, y1):
            for x in range(x0, x1):
                total_px += 1
                i = (y * w + x) * 4
                d = max(abs(a[i] - b[i]), abs(a[i + 1] - b[i + 1]), abs(a[i + 2] - b[i + 2]), abs(a[i + 3] - b[i + 3]))
                if d > max_d:
                    max_d = d
                if d > 0.004:
                    changed_px += 1
    return max_d, changed_px / max(1, total_px)


def sanity_check_buffer(buf):
    for i in range(0, len(buf), 4):
        r, g, b, a = buf[i], buf[i + 1], buf[i + 2], buf[i + 3]
        if not (math.isfinite(r) and math.isfinite(g) and math.isfinite(b) and math.isfinite(a)):
            return False, "NaN/Inf detected"
        if r < -1e-5 or g < -1e-5 or b < -1e-5 or a < -1e-5 or a > 1.0001:
            return False, f"Out of range ({r},{g},{b},{a})"
        if r > a + 1e-4 or g > a + 1e-4 or b > a + 1e-4:
            return False, f"Premultiplied bound violated ({r},{g},{b}) > {a}"
    return True, "ok"


def render_once(h, fh, src_floats, w, ht, params, layer_map=None, time_s=0.0, scale=1.0):
    n = w * ht * 4
    layer_offset = n * 4
    write_frame(fh, 0, src_floats)
    if layer_map is not None:
        _, _, lfloats = layer_map
        write_frame(fh, layer_offset, lfloats)
    h.drain()
    t0 = time.perf_counter()
    h.send({
        "op": "render",
        "effect": EFFECT,
        "instance": 1,
        "time": time_s,
        "frame": {"offset": 0, "width": w, "height": ht, "origin": [0.0, 0.0], "scale": scale},
        "layer_size": [float(w), float(ht)],
        "flat": params,
    })
    layer_reqs = 0
    while True:
        m = h.recv(timeout=15.0)
        op = m.get("op")
        if op == "layer_input":
            layer_reqs += 1
            if layer_map is not None:
                lw, lh, _ = layer_map
                h.send({
                    "op": "image",
                    "image": {"offset": layer_offset, "width": lw, "height": lh, "origin": [0.0, 0.0], "scale": scale},
                })
            else:
                h.send({"op": "image", "image": None})
        elif op == "done":
            dt_ms = (time.perf_counter() - t0) * 1000.0
            return read_frame(fh, 0, n), dt_ms, layer_reqs
        elif op == "error":
            raise RuntimeError(f"render error: {m}")


def main():
    exe = sys.argv[1] if len(sys.argv) > 1 else os.path.join(
        os.environ.get("APPDATA", ""), "EffectCraft", "helpers", "effectcraft-helper-mos-lens.exe"
    )
    if not os.path.isfile(exe):
        print("找不到 helper：" + exe)
        return 2
    print("helper:", exe)

    W, H = 960, 540
    tmpdir = tempfile.mkdtemp(prefix="mos-lens-check-")
    frames_path = os.path.join(tmpdir, "frames.bin")
    with open(frames_path, "wb") as fh:
        fh.truncate(W * H * 16 * 3)

    # 1. en-en localization
    h_en = Helper(exe, {"MOS_NAMES_LANG": "en", "MOS_PARAMS_LANG": "en"})
    try:
        h_en.send({"op": "hello", "version": PROTO, "frames": frames_path})
        m_hello = h_en.recv()
        h_en.send({"op": "describe"})
        m_desc = h_en.recv()
        eff = (m_desc.get("effects") or [{}])[0]
        man = eff.get("manifest", {})
        check(
            "en-en 本地化 manifest 正确",
            m_hello.get("name") == "mos_lens"
            and man.get("name") == "mos_lens"
            and man.get("category") == "MOS Deform"
            and len(man.get("params", [])) == 28,
            f"name={man.get('name')} cat={man.get('category')} params={len(man.get('params', []))}",
        )
        h_en.send({"op": "shutdown"})
    finally:
        h_en.close()

    # 2. Functional & visual tests
    h = Helper(exe, {
        "MOS_NAMES_LANG": "zh",
        "MOS_PARAMS_LANG": "zh",
        "MOS_LENS_LAYER_TIMEOUT": "2",
        "MOS_LENS_LAYER_CACHE_SECS": "5",
    })
    try:
        h.send({"op": "hello", "version": PROTO, "frames": frames_path})
        m = h.recv()
        check("hello 应答正常", m.get("op") == "hello" and m.get("name") == "mos_透镜", str(m))

        h.send({"op": "describe"})
        m = h.recv()
        effects = m.get("effects") or []
        man = effects[0].get("manifest", {}) if effects else {}
        params_meta = man.get("params", [])
        check(
            "describe 返回 mos.lens / 28 参数 / shape=popup(6) / padding=false",
            bool(effects)
            and man.get("id") == EFFECT
            and effects[0].get("padding") is False
            and len(params_meta) == 28
            and params_meta[0].get("id") == "shape"
            and len(params_meta[0].get("options", [])) == 6,
            f"len={len(params_meta)} p0={params_meta[0] if params_meta else None}",
        )

        h.send({"op": "padding", "effect": EFFECT, "instance": 1, "time": 0.0, "scale": 1.0,
                "layer_size": [float(W), float(H)], "flat": make_params(W, H)})
        m = h.recv()
        check("padding 请求返回 0", m.get("op") == "padding" and m.get("pixels") == 0, str(m))

        src = make_test_card(W, H)
        alpha_map = make_alpha_map(W, H)
        luma_map = make_luma_map(W, H)
        save_png(os.path.join(OUT_DIR, "00-source.png"), W, H, src)
        save_png(os.path.join(OUT_DIR, "10-custom-alpha-map.png"), W, H, alpha_map)
        save_png(os.path.join(OUT_DIR, "11-custom-luma-map.png"), W, H, luma_map)

        with open(frames_path, "r+b") as fh:
            # 01 Circle default magnifier + crisp exterior check
            out_circle, ms_circle, reqs_circle = render_once(
                h, fh, src, W, H, make_params(W, H, shape=0), time_s=0.0
            )
            ok_c, msg_c = sanity_check_buffer(out_circle)
            _, chg_circle = diff_stats(src, out_circle, len(src))
            ext_diff, _ = diff_stats(src, out_circle, len(src), region=(0, 0, 120, 120), w=W)
            save_png(os.path.join(OUT_DIR, "01-circle-magnifier.png"), W, H, out_circle)
            zw, zh, z_buf = crop_zoom(out_circle, W, H, int(W * 0.30), int(H * 0.14), 240, 220, 3)
            save_png(os.path.join(OUT_DIR, "01-circle-magnifier-zoom.png"), zw, zh, z_buf)
            check(
                "圆形默认（含中心放大）：不请求图层、镜外零改动、效果饱满",
                reqs_circle == 0 and ok_c and ext_diff < 1e-5 and chg_circle > 0.12,
                f"{ms_circle:.1f}ms, changed={chg_circle*100:.1f}%, ext_diff={ext_diff:.2e}, {msg_c}",
            )

            # 02 & 03 Internal transition feather = 0% vs 85%: BOTH keep outer edge crisp (5px outside vs just inside!), transition zone differs!
            out_f0, _, _ = render_once(
                h, fh, src, W, H, make_params(W, H, shape=0, center_flat=45, edge_feather=0), time_s=0.0
            )
            out_f85, _, _ = render_once(
                h, fh, src, W, H, make_params(W, H, shape=0, center_flat=45, edge_feather=85), time_s=0.0
            )
            save_png(os.path.join(OUT_DIR, "02-feather-0.png"), W, H, out_f0)
            save_png(os.path.join(OUT_DIR, "03-feather-85.png"), W, H, out_f85)
            ext_f85, _ = diff_stats(src, out_f85, len(src), region=(0, 0, 120, 120), w=W)
            # Check a ring just 4px inside the outer perimeter (q ~ 0.98) — still full lens intensity even when feather=85!
            rad = 0.5 * 0.60 * min(W, H)
            rim_x = int(W * 0.5 + rad - 3)
            rim_y = int(H * 0.5)
            ro = (rim_y * W + rim_x) * 4
            rim_diff_f85 = max(abs(out_f85[ro] - src[ro]), abs(out_f85[ro + 1] - src[ro + 1]), abs(out_f85[ro + 2] - src[ro + 2]))
            # Check transition zone around q=0.35 (inside center_flat=45 when feather widens it)
            _, trans_diff = diff_stats(out_f0, out_f85, len(src), region=(int(W * 0.5 - 80), int(H * 0.5 - 80), int(W * 0.5 + 80), int(H * 0.5 + 80)), w=W)
            check(
                "内过渡羽化：控制中心平面到边缘的过渡、不模糊外边界",
                ext_f85 < 1e-5 and rim_diff_f85 > 0.05 and trans_diff > 0.03,
                f"ext_f85={ext_f85:.2e}, rim3px={rim_diff_f85:.3f}, trans_diff={trans_diff*100:.1f}%",
            )

            # 04 & 05 Center zoom = 100% vs 180% with center_flat=55, feather=0
            out_z100, _, _ = render_once(
                h, fh, src, W, H, make_params(W, H, shape=0, center_flat=55, edge_feather=0, center_zoom=100), time_s=0.0
            )
            out_z180, _, _ = render_once(
                h, fh, src, W, H, make_params(W, H, shape=0, center_flat=55, edge_feather=0, center_zoom=180), time_s=0.0
            )
            save_png(os.path.join(OUT_DIR, "04-zoom-100.png"), W, H, out_z100)
            save_png(os.path.join(OUT_DIR, "05-zoom-180.png"), W, H, out_z180)
            # Core center 50x50 should be 100% identical to source when zoom=100%, and clearly zoomed when zoom=180%!
            z100_core, _ = diff_stats(src, out_z100, len(src), region=(int(W * 0.5 - 25), int(H * 0.5 - 25), int(W * 0.5 + 25), int(H * 0.5 + 25)), w=W)
            _, z180_core = diff_stats(src, out_z180, len(src), region=(int(W * 0.5 - 35), int(H * 0.5 - 35), int(W * 0.5 + 35), int(H * 0.5 + 35)), w=W)
            check(
                "中心放大 %：100% 时中心平面无畸变、180% 时清晰放大",
                z100_core < 1e-5 and z180_core > 0.20,
                f"z100_core={z100_core:.2e}, z180_core_changed={z180_core*100:.1f}%",
            )

            # 06..09 Shapes: Ellipse, Polygon(6), Star(5), Heart
            out_ell, ms_ell, _ = render_once(
                h, fh, src, W, H, make_params(W, H, shape=1, shape_angle=15, size=62, center_zoom=135), time_s=0.0
            )
            out_poly, ms_poly, _ = render_once(
                h, fh, src, W, H, make_params(W, H, shape=2, sides=6, roundness=18, size=62, center_zoom=135), time_s=0.0
            )
            out_star, ms_star, _ = render_once(
                h, fh, src, W, H, make_params(W, H, shape=3, sides=5, star_inner=48, roundness=15, size=68, center_zoom=135), time_s=0.0
            )
            out_heart, ms_heart, _ = render_once(
                h, fh, src, W, H, make_params(W, H, shape=4, size=68, center_zoom=135), time_s=0.0
            )
            save_png(os.path.join(OUT_DIR, "06-ellipse.png"), W, H, out_ell)
            save_png(os.path.join(OUT_DIR, "07-polygon-hex.png"), W, H, out_poly)
            save_png(os.path.join(OUT_DIR, "08-star-5.png"), W, H, out_star)
            save_png(os.path.join(OUT_DIR, "09-heart.png"), W, H, out_heart)
            ok_shapes = all(sanity_check_buffer(x)[0] for x in [out_ell, out_poly, out_star, out_heart])
            diffs_ok = (
                diff_stats(out_circle, out_ell, len(src))[1] > 0.03
                and diff_stats(out_circle, out_poly, len(src))[1] > 0.03
                and diff_stats(out_poly, out_star, len(src))[1] > 0.03
                and diff_stats(out_circle, out_heart, len(src))[1] > 0.03
            )
            check(
                "椭圆 / 六边形 / 五角星 / 心形全部正确渲染且互不相同",
                ok_shapes and diffs_ok,
                f"ell={ms_ell:.1f}ms, hex={ms_poly:.1f}ms, star={ms_star:.1f}ms, heart={ms_heart:.1f}ms",
            )

            # 10 Custom Shape (Alpha)
            out_ca, ms_ca, reqs_ca = render_once(
                h, fh, src, W, H,
                make_params(W, H, shape=5, custom_layer=20, custom_channel=1, center_flat=38, center_zoom=145, dispersion=30),
                layer_map=(W, H, alpha_map), time_s=0.0,
            )
            ok_ca, msg_ca = sanity_check_buffer(out_ca)
            _, chg_ca = diff_stats(src, out_ca, len(src))
            ext_ca, _ = diff_stats(src, out_ca, len(src), region=(0, 0, 100, 100), w=W)
            save_png(os.path.join(OUT_DIR, "10-custom-alpha-out.png"), W, H, out_ca)
            zw, zh, z_buf = crop_zoom(out_ca, W, H, int(W * 0.25), int(H * 0.20), 260, 220, 3)
            save_png(os.path.join(OUT_DIR, "10-custom-alpha-zoom.png"), zw, zh, z_buf)
            check(
                "自定义图层（Alpha 提取 + 2D EDT）：中心放大、液态折射边、外部零泄露",
                reqs_ca == 1 and ok_ca and ext_ca < 1e-5 and chg_ca > 0.08,
                f"{ms_ca:.1f}ms, changed={chg_ca*100:.1f}%, ext_diff={ext_ca:.2e}, {msg_ca}",
            )

            # Cache hit check at same (layer_id=20, time=0.0)
            _, _, reqs_ca_cached = render_once(
                h, fh, src, W, H,
                make_params(W, H, shape=5, custom_layer=20, custom_channel=1, center_flat=38, center_zoom=145, dispersion=30),
                layer_map=(W, H, alpha_map), time_s=0.0,
            )
            check("自定义图层缓存命中：同层同时间不重复请求", reqs_ca_cached == 0, f"reqs={reqs_ca_cached}")

            # 11 Custom Shape (Luminance + threshold/invert + cache miss on id change)
            out_cl, ms_cl, reqs_cl = render_once(
                h, fh, src, W, H,
                make_params(W, H, shape=5, custom_layer=21, custom_channel=0, custom_threshold=18, center_flat=40, center_zoom=140, dispersion=28),
                layer_map=(W, H, luma_map), time_s=0.0,
            )
            ok_cl, msg_cl = sanity_check_buffer(out_cl)
            _, chg_cl = diff_stats(src, out_cl, len(src))
            save_png(os.path.join(OUT_DIR, "11-custom-luma-out.png"), W, H, out_cl)

            out_cl_hi, _, _ = render_once(
                h, fh, src, W, H,
                make_params(W, H, shape=5, custom_layer=21, custom_channel=0, custom_threshold=62, center_flat=40, center_zoom=140),
                layer_map=(W, H, luma_map), time_s=0.0,
            )
            _, chg_cl_hi = diff_stats(src, out_cl_hi, len(src))
            check(
                "自定义图层（亮度提取）缓存失效正确、阈值越高透镜面积越小",
                reqs_cl == 1 and ok_cl and chg_cl > chg_cl_hi + 0.04,
                f"{ms_cl:.1f}ms, t18={chg_cl*100:.1f}% vs t62={chg_cl_hi*100:.1f}%, {msg_cl}",
            )

            # Mix = 0 passthrough
            out_mix0, _, reqs_mix0 = render_once(
                h, fh, src, W, H, make_params(W, H, shape=5, custom_layer=20, mix=0),
                layer_map=(W, H, alpha_map), time_s=0.0,
            )
            max_d_mix0, _ = diff_stats(src, out_mix0, len(src))
            check("混合=0% 完全直通原图", max_d_mix0 == 0.0 and reqs_mix0 == 0, f"max_diff={max_d_mix0}")

            # 1080p performance benchmark (warm-up best-of-2)
            W2, H2 = 1920, 1080
            with open(frames_path, "r+b") as fh2:
                fh2.truncate(W2 * H2 * 16 * 3)
            src2 = make_test_card(W2, H2)
            map2 = make_alpha_map(W2, H2)
            with open(frames_path, "r+b") as fh2:
                _, ms_1080_star, _ = min(
                    render_once(h, fh2, src2, W2, H2, make_params(W2, H2, shape=3, sides=5, center_zoom=135), time_s=1.0),
                    render_once(h, fh2, src2, W2, H2, make_params(W2, H2, shape=3, sides=5, center_zoom=135), time_s=1.5),
                    key=lambda x: x[1],
                )
                _, ms_1080_cust, _ = min(
                    render_once(
                        h, fh2, src2, W2, H2,
                        make_params(W2, H2, shape=5, custom_layer=22, custom_channel=1, center_zoom=140),
                        layer_map=(W2, H2, map2), time_s=1.0,
                    ),
                    render_once(
                        h, fh2, src2, W2, H2,
                        make_params(W2, H2, shape=5, custom_layer=22, custom_channel=1, center_zoom=140),
                        layer_map=(W2, H2, map2), time_s=2.0,
                    ),
                    key=lambda x: x[1],
                )
            check(
                "1920x1080 原生多线程渲染速度达标",
                ms_1080_star < 300.0 and ms_1080_cust < 320.0,
                f"1080p star={ms_1080_star:.1f}ms, custom={ms_1080_cust:.1f}ms",
            )

        # Timeout + padding-while-waiting + survive test
        with open(frames_path, "r+b") as fh:
            write_frame(fh, 0, src)
        h.drain()
        t0 = time.time()
        h.send({
            "op": "render", "effect": EFFECT, "instance": 9, "time": 9.0,
            "frame": {"offset": 0, "width": W, "height": H, "origin": [0.0, 0.0], "scale": 1.0},
            "layer_size": [float(W), float(H)],
            "flat": make_params(W, H, shape=5, custom_layer=99),
        })
        first = h.recv(timeout=5)
        h.send({
            "op": "padding", "effect": EFFECT, "instance": 9, "time": 9.0, "scale": 1.0,
            "layer_size": [float(W), float(H)], "flat": make_params(W, H),
        })
        pad_reply = None
        err_reply = None
        for _ in range(2):
            m = h.recv(timeout=6)
            if m.get("op") == "padding":
                pad_reply = m
            elif m.get("op") == "error":
                err_reply = m
        waited = time.time() - t0
        h.send({"op": "ping"})
        pong = h.recv(timeout=3)
        check(
            "等不到图层时等待期间仍应答 padding、按时超时报 error 且进程存活",
            first.get("op") == "layer_input"
            and pad_reply is not None and pad_reply.get("pixels") == 0
            and err_reply is not None and waited < 5.0
            and pong.get("op") == "pong",
            f"waited={waited:.2f}s err={err_reply}",
        )

        h.send({"op": "shutdown"})
    finally:
        h.close()

    bad = [r for r in results if not r[1]]
    print(f"\n{len(results) - len(bad)}/{len(results)} 通过")
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main())
