"""
Generate Spotify-inspired circular soundwave logos in Spicetify colors with an update ring for AutoSpicetify.
Exports SVG, PNG, multi-size ICO, and 64x64 RGBA for native window icons.
"""
import math
from pathlib import Path
from PIL import Image, ImageDraw

ROOT = Path(__file__).resolve().parent.parent
OUT_DIR = ROOT / ".source" / "assets" / "icons"
OUT_DIR.mkdir(parents=True, exist_ok=True)

SPICETIFY_SVG = """<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 256 256" fill="none">
  <defs>
    <linearGradient id="spGrad" x1="128" y1="10" x2="128" y2="246" gradientUnits="userSpaceOnUse">
      <stop offset="0%" stop-color="#FF9A2E"/>
      <stop offset="55%" stop-color="#FF5E3A"/>
      <stop offset="100%" stop-color="#E91E63"/>
    </linearGradient>
  </defs>
  <circle cx="128" cy="128" r="118" fill="url(#spGrad)"/>
  <path d="M67 104C102 91 148 94 182 114" stroke="#141416" stroke-width="19" stroke-linecap="round"/>
  <path d="M75 135C105 124 143 127 171 144" stroke="#141416" stroke-width="16" stroke-linecap="round"/>
  <path d="M84 164C108 156 136 158 159 172" stroke="#141416" stroke-width="14" stroke-linecap="round"/>
</svg>
"""

AUTOSPICETIFY_SVG = """<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 256 256" fill="none">
  <defs>
    <linearGradient id="spDisc" x1="128" y1="48" x2="128" y2="208" gradientUnits="userSpaceOnUse">
      <stop offset="0%" stop-color="#FF9A2E"/>
      <stop offset="55%" stop-color="#FF5E3A"/>
      <stop offset="100%" stop-color="#E91E63"/>
    </linearGradient>
    <linearGradient id="upRing" x1="20" y1="20" x2="236" y2="236" gradientUnits="userSpaceOnUse">
      <stop offset="0%" stop-color="#FF9A2E"/>
      <stop offset="100%" stop-color="#FF5E3A"/>
    </linearGradient>
  </defs>
  <circle cx="128" cy="128" r="120" fill="#141416"/>
  <!-- Outer Circular Update Arcs -->
  <path d="M40 106A92 92 0 0 1 204 66" stroke="url(#upRing)" stroke-width="14" stroke-linecap="round"/>
  <polygon points="216,86 214,46 180,70" fill="#FF8A2B"/>
  <path d="M216 150A92 92 0 0 1 52 190" stroke="url(#upRing)" stroke-width="14" stroke-linecap="round"/>
  <polygon points="40,170 42,210 76,186" fill="#FF5E3A"/>
  <!-- Inner Spotify-style disc in Spicetify colors -->
  <circle cx="128" cy="128" r="74" fill="url(#spDisc)"/>
  <path d="M89 113C112 104 142 106 164 119" stroke="#141416" stroke-width="12.5" stroke-linecap="round"/>
  <path d="M94 133C114 126 138 128 156 138" stroke="#141416" stroke-width="10.5" stroke-linecap="round"/>
  <path d="M100 151C116 146 134 147 148 156" stroke="#141416" stroke-width="9" stroke-linecap="round"/>
</svg>
"""


def lerp(c1, c2, t):
    return tuple(int(c1[i] + (c2[i] - c1[i]) * t) for i in range(4))


def draw_grad_circle(img, cx, cy, r, c_top, c_mid, c_bot):
    px = img.load()
    x0 = max(0, int(cx - r - 2))
    x1 = min(img.width - 1, int(cx + r + 2))
    y0 = max(0, int(cy - r - 2))
    y1 = min(img.height - 1, int(cy + r + 2))
    for y in range(y0, y1 + 1):
        dy = y - cy
        t = max(0.0, min(1.0, (y - (cy - r)) / (2.0 * r)))
        col = lerp(c_top, c_mid, t * 2) if t < 0.5 else lerp(c_mid, c_bot, (t - 0.5) * 2)
        for x in range(x0, x1 + 1):
            dx = x - cx
            dist = math.sqrt(dx * dx + dy * dy)
            if dist <= r - 1.0:
                px[x, y] = col
            elif dist < r + 1.0:
                alpha = int(col[3] * (1.0 - (dist - (r - 1.0)) / 2.0))
                if alpha > 0:
                    bg = px[x, y]
                    a = alpha / 255.0
                    px[x, y] = (
                        int(bg[0] * (1 - a) + col[0] * a),
                        int(bg[1] * (1 - a) + col[1] * a),
                        int(bg[2] * (1 - a) + col[2] * a),
                        max(bg[3], alpha),
                    )


def draw_thick_arc(draw, cx, cy, r, a0, a1, width, color):
    dot_r = width / 2.0
    steps = 160
    for i in range(steps + 1):
        ang = math.radians(a0 + (a1 - a0) * (i / steps))
        px = cx + r * math.cos(ang)
        py = cy + r * math.sin(ang)
        draw.ellipse((px - dot_r, py - dot_r, px + dot_r, py + dot_r), fill=color)


def draw_spotify_waves(draw, size, scale=1.0):
    cx = size * 0.48
    cy = size * 0.5 + size * 0.40 * scale
    dark = (20, 20, 22, 255)
    for r_n, a0, a1, w_n in [
        (0.56, -113, -57, 0.072),
        (0.44, -112, -58, 0.062),
        (0.32, -110, -60, 0.052),
    ]:
        draw_thick_arc(draw, cx, cy, size * r_n * scale, a0, a1, size * w_n * scale, dark)


def make_spicetify_png(size=1024):
    img = Image.new("RGBA", (size, size), (0, 0, 0, 0))
    draw_grad_circle(img, size / 2.0, size / 2.0, size * 0.46, (255, 154, 46, 255), (255, 94, 58, 255), (233, 30, 99, 255))
    draw = ImageDraw.Draw(img)
    draw_spotify_waves(draw, size, scale=1.0)
    return img


def make_autospicetify_png(size=1024):
    img = Image.new("RGBA", (size, size), (0, 0, 0, 0))
    cx = cy = size / 2.0
    draw_grad_circle(img, cx, cy, size * 0.47, (20, 20, 22, 255), (20, 20, 22, 255), (20, 20, 22, 255))
    draw = ImageDraw.Draw(img)

    # Circular update ring in Spicetify colors
    r_arc = size * 0.37
    stroke = size * 0.054
    draw_thick_arc(draw, cx, cy, r_arc, -162, -32, stroke, (255, 154, 46, 255))
    draw_thick_arc(draw, cx, cy, r_arc, 18, 148, stroke, (255, 94, 58, 255))

    for ang_deg, col in [(-24, (255, 154, 46, 255)), (156, (255, 94, 58, 255))]:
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

    # Inner Spotify-style disc in Spicetify gradient
    draw_grad_circle(img, cx, cy, size * 0.29, (255, 154, 46, 255), (255, 94, 58, 255), (233, 30, 99, 255))
    draw_spotify_waves(draw, size, scale=0.63)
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
