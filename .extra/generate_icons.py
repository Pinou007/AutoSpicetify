"""
Generate high-DPI anti-aliased icons (SVG, PNG, multi-size ICO) for Spicetify & AutoSpicetify.
Uses 4x supersampling with Pillow for crisp edges across 16px..256px.
"""
import math
import os
from pathlib import Path
from PIL import Image, ImageDraw

ROOT = Path(__file__).resolve().parent.parent
OUT_DIR = ROOT / ".source" / "assets" / "icons"
OUT_DIR.mkdir(parents=True, exist_ok=True)


def lerp_color(c1, c2, t):
    return tuple(int(c1[i] + (c2[i] - c1[i]) * t) for i in range(4))


def draw_gradient_circle(img, cx, cy, r, c_top, c_bot):
    px = img.load()
    r2 = r * r
    x0 = max(0, int(cx - r - 2))
    x1 = min(img.width - 1, int(cx + r + 2))
    y0 = max(0, int(cy - r - 2))
    y1 = min(img.height - 1, int(cy + r + 2))
    for y in range(y0, y1 + 1):
        dy = y - cy
        t = max(0.0, min(1.0, (y - (cy - r)) / (2.0 * r)))
        col = lerp_color(c_top, c_bot, t)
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


def draw_thick_arc(draw, bbox, start_deg, end_deg, width, color):
    # Draw smooth rounded-cap arc via sampled circles along the arc
    x0, y0, x1, y1 = bbox
    cx = (x0 + x1) / 2.0
    cy = (y0 + y1) / 2.0
    rx = (x1 - x0) / 2.0
    ry = (y1 - y0) / 2.0
    steps = 120
    r_dot = width / 2.0
    for i in range(steps + 1):
        ang = math.radians(start_deg + (end_deg - start_deg) * (i / steps))
        px = cx + rx * math.cos(ang)
        py = cy + ry * math.sin(ang)
        draw.ellipse((px - r_dot, py - r_dot, px + r_dot, py + r_dot), fill=color)


def create_spicetify_icon(size=1024):
    # 4x supersampled canvas
    img = Image.new("RGBA", (size, size), (0, 0, 0, 0))
    cx = cy = size / 2.0
    outer_r = size * 0.45

    # Outer Spicetify coral-flame ring
    draw_gradient_circle(
        img, cx, cy, outer_r,
        (255, 94, 58, 255),   # #FF5E3A
        (233, 30, 99, 255),   # #E91E63
    )
    # Inner dark obsidian surface
    draw_gradient_circle(
        img, cx, cy, outer_r * 0.87,
        (24, 24, 28, 255),    # #18181C
        (14, 14, 16, 255),    # #0E0E10
    )

    draw = ImageDraw.Draw(img)
    # Subtle warm glow inner accent
    # Three iconic sound wave arcs tilted slightly (like Spotify waves in Spicetify coral-white)
    wave_color_1 = (255, 255, 255, 255)
    wave_color_2 = (255, 118, 72, 255)
    wave_color_3 = (255, 72, 92, 255)

    # Top wave
    r1 = size * 0.42
    ox, oy = cx - size * 0.03, cy + size * 0.34
    draw_thick_arc(draw, (ox - r1, oy - r1, ox + r1, oy + r1), -122, -52, size * 0.068, wave_color_1)

    # Middle wave
    r2 = size * 0.32
    draw_thick_arc(draw, (ox - r2, oy - r2, ox + r2, oy + r2), -120, -54, size * 0.060, wave_color_2)

    # Bottom wave
    r3 = size * 0.22
    draw_thick_arc(draw, (ox - r3, oy - r3, ox + r3, oy + r3), -118, -56, size * 0.052, wave_color_3)

    # Spicetify subtle flame/spark diamond in upper-right inside the circle
    sx, sy = cx + size * 0.21, cy - size * 0.20
    sr = size * 0.065
    spark = [
        (sx, sy - sr),
        (sx + sr * 0.32, sy - sr * 0.32),
        (sx + sr, sy),
        (sx + sr * 0.32, sy + sr * 0.32),
        (sx, sy + sr),
        (sx - sr * 0.32, sy + sr * 0.32),
        (sx - sr, sy),
        (sx - sr * 0.32, sy - sr * 0.32),
    ]
    draw.polygon(spark, fill=(255, 94, 58, 255))
    return img


def create_autospicetify_icon(size=1024):
    # Start from Spicetify base icon (slightly modified per user request!)
    img = create_spicetify_icon(size)
    cx = cy = size / 2.0
    draw = ImageDraw.Draw(img)

    # Modify subtly: Add Spotify Green (#1DB954 -> #1ED760) auto-sync badge in bottom-right quadrant
    bx = cx + size * 0.25
    by = cy + size * 0.25
    br = size * 0.175

    # Dark separator halo around badge
    draw_gradient_circle(img, bx, by, br * 1.18, (18, 18, 18, 255), (18, 18, 18, 255))
    # Spotify Green badge
    draw_gradient_circle(img, bx, by, br, (30, 215, 96, 255), (29, 185, 84, 255))

    # Draw crisp dark circular sync arrows inside badge
    ar = br * 0.54
    stroke = size * 0.032
    dark = (16, 16, 18, 255)
    draw_thick_arc(draw, (bx - ar, by - ar, bx + ar, by + ar), -145, -20, stroke, dark)
    draw_thick_arc(draw, (bx - ar, by - ar, bx + ar, by + ar), 35, 160, stroke, dark)

    # Tangent arrowheads
    def arrow_tip(angle_deg, cw=True):
        ang = math.radians(angle_deg)
        tx = bx + ar * math.cos(ang)
        ty = by + ar * math.sin(ang)
        # Tangent vector (clockwise in screen coords is (-sin, cos))
        tang = math.radians(angle_deg + (90 if cw else -90))
        rad = math.radians(angle_deg)
        tip_len = size * 0.052
        wing = size * 0.044
        p_tip = (tx + tip_len * math.cos(tang), ty + tip_len * math.sin(tang))
        p_out = (tx + wing * math.cos(rad), ty + wing * math.sin(rad))
        p_in = (tx - wing * math.cos(rad), ty - wing * math.sin(rad))
        draw.polygon([p_tip, p_out, p_in], fill=dark)

    arrow_tip(-20, cw=True)
    arrow_tip(160, cw=True)

    return img


def save_icon_variants(img_hi, name):
    # PNGs
    img_512 = img_hi.resize((512, 512), Image.Resampling.LANCZOS)
    img_256 = img_hi.resize((256, 256), Image.Resampling.LANCZOS)
    img_128 = img_hi.resize((128, 128), Image.Resampling.LANCZOS)
    img_64 = img_hi.resize((64, 64), Image.Resampling.LANCZOS)
    img_512.save(OUT_DIR / f"{name}.png", format="PNG")
    img_256.save(OUT_DIR / f"{name}-256.png", format="PNG")
    img_128.save(OUT_DIR / f"{name}-128.png", format="PNG")
    img_64.save(OUT_DIR / f"{name}-64.png", format="PNG")

    # Multi-size ICO for Windows Explorer, Desktop, Start Menu, Taskbar
    ico_sizes = [(16, 16), (24, 24), (32, 32), (48, 48), (64, 64), (128, 128), (256, 256)]
    img_hi.save(OUT_DIR / f"{name}.ico", format="ICO", sizes=ico_sizes)
    print(f"Generated {name}.png / {name}.ico")


SPICETIFY_SVG = """<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 256 256" fill="none">
  <defs>
    <linearGradient id="spiceGrad" x1="128" y1="12" x2="128" y2="244" gradientUnits="userSpaceOnUse">
      <stop offset="0%" stop-color="#FF5E3A"/>
      <stop offset="100%" stop-color="#E91E63"/>
    </linearGradient>
    <linearGradient id="darkBg" x1="128" y1="26" x2="128" y2="230" gradientUnits="userSpaceOnUse">
      <stop offset="0%" stop-color="#18181C"/>
      <stop offset="100%" stop-color="#0E0E10"/>
    </linearGradient>
  </defs>
  <circle cx="128" cy="128" r="115" fill="url(#spiceGrad)"/>
  <circle cx="128" cy="128" r="100" fill="url(#darkBg)"/>
  <path d="M68 106C101 92 146 95 178 115" stroke="#FFFFFF" stroke-width="17" stroke-linecap="round"/>
  <path d="M76 135C104 124 140 126 167 142" stroke="#FF7648" stroke-width="15" stroke-linecap="round"/>
  <path d="M84 162C106 154 133 156 155 168" stroke="#FF485C" stroke-width="13" stroke-linecap="round"/>
  <path d="M182 58L187 71L200 76L187 81L182 94L177 81L164 76L177 71Z" fill="#FF5E3A"/>
</svg>
"""

AUTOSPICETIFY_SVG = """<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 256 256" fill="none">
  <defs>
    <linearGradient id="spiceGradA" x1="128" y1="12" x2="128" y2="244" gradientUnits="userSpaceOnUse">
      <stop offset="0%" stop-color="#FF5E3A"/>
      <stop offset="100%" stop-color="#E91E63"/>
    </linearGradient>
    <linearGradient id="darkBgA" x1="128" y1="26" x2="128" y2="230" gradientUnits="userSpaceOnUse">
      <stop offset="0%" stop-color="#18181C"/>
      <stop offset="100%" stop-color="#0E0E10"/>
    </linearGradient>
    <linearGradient id="spotGreen" x1="194" y1="140" x2="194" y2="248" gradientUnits="userSpaceOnUse">
      <stop offset="0%" stop-color="#1ED760"/>
      <stop offset="100%" stop-color="#1DB954"/>
    </linearGradient>
  </defs>
  <circle cx="128" cy="128" r="115" fill="url(#spiceGradA)"/>
  <circle cx="128" cy="128" r="100" fill="url(#darkBgA)"/>
  <path d="M68 106C101 92 146 95 178 115" stroke="#FFFFFF" stroke-width="17" stroke-linecap="round"/>
  <path d="M76 135C104 124 140 126 167 142" stroke="#FF7648" stroke-width="15" stroke-linecap="round"/>
  <path d="M84 162C106 154 133 156 155 168" stroke="#FF485C" stroke-width="13" stroke-linecap="round"/>
  <path d="M182 58L187 71L200 76L187 81L182 94L177 81L164 76L177 71Z" fill="#FF5E3A"/>
  <circle cx="194" cy="194" r="56" fill="#121212"/>
  <circle cx="194" cy="194" r="47" fill="url(#spotGreen)"/>
  <path d="M172 186A25 25 0 0 1 217 184" stroke="#121212" stroke-width="9" stroke-linecap="round"/>
  <path d="M216 202A25 25 0 0 1 171 204" stroke="#121212" stroke-width="9" stroke-linecap="round"/>
  <polygon points="222,193 224,173 206,184" fill="#121212"/>
  <polygon points="166,195 164,215 182,204" fill="#121212"/>
</svg>
"""


def main():
    sp = create_spicetify_icon(1024)
    save_icon_variants(sp, "spicetify")
    au = create_autospicetify_icon(1024)
    save_icon_variants(au, "autospicetify")
    (OUT_DIR / "spicetify.svg").write_text(SPICETIFY_SVG, encoding="utf-8")
    (OUT_DIR / "autospicetify.svg").write_text(AUTOSPICETIFY_SVG, encoding="utf-8")
    print("Generated SVG icons in", OUT_DIR)


if __name__ == "__main__":
    main()
