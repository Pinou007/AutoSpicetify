"""
Generate Spicetify Flame + AutoSpicetify Update-Flame icons in SVG, PNG, and multi-size ICO.
Matches the official Spicetify flame aesthetic while clearly differentiating AutoSpicetify as an auto-updater.
"""
import math
from pathlib import Path
from PIL import Image, ImageDraw

ROOT = Path(__file__).resolve().parent.parent
OUT_DIR = ROOT / ".source" / "assets" / "icons"
OUT_DIR.mkdir(parents=True, exist_ok=True)

SPICETIFY_SVG = """<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 256 256" fill="none">
  <defs>
    <linearGradient id="spiceFlame" x1="128" y1="18" x2="128" y2="234" gradientUnits="userSpaceOnUse">
      <stop offset="0%" stop-color="#FF9A2E"/>
      <stop offset="55%" stop-color="#FF5E3A"/>
      <stop offset="100%" stop-color="#EE3B2B"/>
    </linearGradient>
  </defs>
  <!-- Flame body -->
  <path d="M148 20C148 20 162 56 135 84C121 98 117 110 121 122C127 108 144 98 156 104C156 104 150 116 157 125C169 114 185 103 185 103C198 122 204 146 198 172C190 208 159 234 124 234C82 234 52 202 52 160C52 126 70 100 84 81C84 81 80 101 92 108C92 80 118 46 148 20Z" fill="url(#spiceFlame)"/>
  <!-- Three Spicetify curved wave bars -->
  <path d="M84 152C109 142 143 144 167 158" stroke="#141416" stroke-width="13" stroke-linecap="round"/>
  <path d="M90 176C112 168 139 170 159 182" stroke="#141416" stroke-width="11.5" stroke-linecap="round"/>
  <path d="M97 198C115 192 135 194 150 203" stroke="#141416" stroke-width="10" stroke-linecap="round"/>
</svg>
"""

AUTOSPICETIFY_SVG = """<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 256 256" fill="none">
  <defs>
    <linearGradient id="autoFlame" x1="124" y1="38" x2="124" y2="212" gradientUnits="userSpaceOnUse">
      <stop offset="0%" stop-color="#FF9A2E"/>
      <stop offset="55%" stop-color="#FF5E3A"/>
      <stop offset="100%" stop-color="#EE3B2B"/>
    </linearGradient>
    <linearGradient id="syncRing" x1="24" y1="24" x2="232" y2="232" gradientUnits="userSpaceOnUse">
      <stop offset="0%" stop-color="#1ED760"/>
      <stop offset="100%" stop-color="#1DB954"/>
    </linearGradient>
  </defs>
  <!-- Subtle dark backing disc -->
  <circle cx="128" cy="128" r="118" fill="#141416"/>
  <!-- Outer Auto-Update Circular Sync Arcs -->
  <path d="M44 108A88 88 0 0 1 198 68" stroke="url(#syncRing)" stroke-width="15" stroke-linecap="round"/>
  <polygon points="212,86 208,48 176,72" fill="#1ED760"/>
  <path d="M212 148A88 88 0 0 1 58 188" stroke="url(#syncRing)" stroke-width="15" stroke-linecap="round"/>
  <polygon points="44,170 48,208 80,184" fill="#1DB954"/>
  <!-- Centered Spicetify-style Flame -->
  <path d="M142 56C142 56 152 80 133 100C123 110 120 119 123 127C127 118 139 110 147 114C147 114 143 123 148 129C156 121 168 113 168 113C177 127 181 143 177 161C171 186 150 204 125 204C96 204 75 182 75 153C75 129 88 111 97 98C97 98 95 112 103 117C103 97 121 74 142 56Z" fill="url(#autoFlame)"/>
  <!-- Three wave bars inside flame -->
  <path d="M97 148C115 141 139 142 156 152" stroke="#141416" stroke-width="9.5" stroke-linecap="round"/>
  <path d="M101 165C117 159 136 161 150 169" stroke="#141416" stroke-width="8.5" stroke-linecap="round"/>
  <path d="M106 181C119 177 133 178 144 184" stroke="#141416" stroke-width="7.5" stroke-linecap="round"/>
</svg>
"""


def lerp(c1, c2, t):
    return tuple(int(c1[i] + (c2[i] - c1[i]) * t) for i in range(4))


def draw_thick_arc(draw, cx, cy, r, a0, a1, width, color):
    dot_r = width / 2.0
    steps = 160
    for i in range(steps + 1):
        ang = math.radians(a0 + (a1 - a0) * (i / steps))
        px = cx + r * math.cos(ang)
        py = cy + r * math.sin(ang)
        draw.ellipse((px - dot_r, py - dot_r, px + dot_r, py + dot_r), fill=color)


def catmull_rom_chain(pts, subdivisions=10):
    out = []
    n = len(pts)
    for i in range(n):
        p0 = pts[(i - 1) % n]
        p1 = pts[i]
        p2 = pts[(i + 1) % n]
        p3 = pts[(i + 2) % n]
        for s in range(subdivisions):
            t = s / subdivisions
            t2 = t * t
            t3 = t2 * t
            x = 0.5 * ((2 * p1[0]) + (-p0[0] + p2[0]) * t + (2 * p0[0] - 5 * p1[0] + 4 * p2[0] - p3[0]) * t2 + (-p0[0] + 3 * p1[0] - 3 * p2[0] + p3[0]) * t3)
            y = 0.5 * ((2 * p1[1]) + (-p0[1] + p2[1]) * t + (2 * p0[1] - 5 * p1[1] + 4 * p2[1] - p3[1]) * t2 + (-p0[1] + 3 * p1[1] - 3 * p2[1] + p3[1]) * t3)
            out.append((x, y))
    return out


def draw_flame_polygon(size, scale=1.0, dy=0.0):
    pts_norm = [
        (0.58, 0.08), (0.61, 0.19), (0.56, 0.30), (0.50, 0.39), (0.48, 0.47),
        (0.54, 0.41), (0.61, 0.39), (0.60, 0.45), (0.62, 0.49), (0.68, 0.44),
        (0.73, 0.40), (0.78, 0.50), (0.80, 0.62), (0.77, 0.74), (0.69, 0.85),
        (0.57, 0.91), (0.45, 0.91), (0.32, 0.85), (0.23, 0.74), (0.20, 0.61),
        (0.22, 0.48), (0.28, 0.37), (0.33, 0.31), (0.33, 0.39), (0.37, 0.42),
        (0.38, 0.31), (0.45, 0.19),
    ]
    smooth = catmull_rom_chain(pts_norm, 8)
    cx = size * 0.5
    cy = size * 0.5 + dy * size
    return [(cx + (x - 0.5) * size * scale, cy + (y - 0.5) * size * scale) for x, y in smooth]


def paint_flame_gradient(img, poly):
    mask = Image.new("L", img.size, 0)
    mdraw = ImageDraw.Draw(mask)
    mdraw.polygon(poly, fill=255)
    grad = Image.new("RGBA", img.size, (0, 0, 0, 0))
    px = grad.load()
    c_top = (255, 154, 46, 255)
    c_mid = (255, 94, 58, 255)
    c_bot = (238, 59, 43, 255)
    h = img.height
    for y in range(h):
        t = y / max(1, h - 1)
        col = lerp(c_top, c_mid, t * 2) if t < 0.5 else lerp(c_mid, c_bot, (t - 0.5) * 2)
        for x in range(img.width):
            px[x, y] = col
    img.paste(grad, (0, 0), mask)


def draw_flame_waves(draw, size, scale=1.0, dy=0.0):
    cx = size * 0.50
    cy = size * 0.98 * scale + size * (1.0 - scale) * 0.5 + dy * size
    dark = (20, 20, 22, 255)
    for r_n, a0, a1, w_n in [
        (0.41, -116, -62, 0.052),
        (0.32, -115, -63, 0.046),
        (0.23, -113, -65, 0.040),
    ]:
        draw_thick_arc(draw, cx, cy, size * r_n * scale, a0, a1, size * w_n * scale, dark)


def make_spicetify_png(size=1024):
    img = Image.new("RGBA", (size, size), (0, 0, 0, 0))
    poly = draw_flame_polygon(size, scale=1.0)
    paint_flame_gradient(img, poly)
    draw = ImageDraw.Draw(img)
    draw_flame_waves(draw, size, scale=1.0)
    return img


def make_autospicetify_png(size=1024):
    img = Image.new("RGBA", (size, size), (0, 0, 0, 0))
    draw = ImageDraw.Draw(img)
    cx = cy = size * 0.5
    # Dark backing circle
    r_bg = size * 0.46
    draw.ellipse((cx - r_bg, cy - r_bg, cx + r_bg, cy + r_bg), fill=(20, 20, 22, 255))

    # Auto-update circular sync arcs in Spotify Green
    r_arc = size * 0.36
    stroke = size * 0.056
    draw_thick_arc(draw, cx, cy, r_arc, -162, -32, stroke, (30, 215, 96, 255))
    draw_thick_arc(draw, cx, cy, r_arc, 18, 148, stroke, (29, 185, 84, 255))

    # Arrowheads
    for ang_deg, col in [(-24, (30, 215, 96, 255)), (156, (29, 185, 84, 255))]:
        ang = math.radians(ang_deg)
        tx = cx + r_arc * math.cos(ang)
        ty = cy + r_arc * math.sin(ang)
        tang = math.radians(ang_deg + 90)
        rad = math.radians(ang_deg)
        tip = size * 0.078
        wing = size * 0.068
        draw.polygon([
            (tx + tip * math.cos(tang), ty + tip * math.sin(tang)),
            (tx + wing * math.cos(rad), ty + wing * math.sin(rad)),
            (tx - wing * math.cos(rad), ty - wing * math.sin(rad)),
        ], fill=col)

    # Centered smaller Spicetify flame inside sync ring
    poly = draw_flame_polygon(size, scale=0.66, dy=0.01)
    paint_flame_gradient(img, poly)
    draw_flame_waves(draw, size, scale=0.66, dy=0.01)
    return img


def save_all(img_hi, name, svg_str):
    for s, suf in [(512, ""), (256, "-256"), (128, "-128"), (64, "-64")]:
        resized = img_hi.resize((s, s), Image.Resampling.LANCZOS)
        resized.save(OUT_DIR / f"{name}{suf}.png", format="PNG")
        if s == 64:
            (OUT_DIR / f"{name}-64.rgba").write_bytes(resized.convert("RGBA").tobytes())
    ico_sizes = [(16, 16), (24, 24), (32, 32), (48, 48), (64, 64), (128, 128), (256, 256)]
    img_hi.save(OUT_DIR / f"{name}.ico", format="ICO", sizes=ico_sizes)
    (OUT_DIR / f"{name}.svg").write_text(svg_str, encoding="utf-8")
    print(f"Generated {name} (.svg, .png, .ico, .rgba)")


def main():
    save_all(make_spicetify_png(1024), "spicetify", SPICETIFY_SVG)
    save_all(make_autospicetify_png(1024), "autospicetify", AUTOSPICETIFY_SVG)


if __name__ == "__main__":
    main()
