"""
Generate clean, flat Spotify-authentic icons (SVG, PNG, multi-size ICO) for Spicetify & AutoSpicetify.
Uses the classic Spotify circular soundwave geometry with subtle color variations.
"""
import math
from pathlib import Path
from PIL import Image, ImageDraw

ROOT = Path(__file__).resolve().parent.parent
OUT_DIR = ROOT / ".source" / "assets" / "icons"
OUT_DIR.mkdir(parents=True, exist_ok=True)


def draw_aa_circle(img, cx, cy, r, color):
    px = img.load()
    x0 = max(0, int(cx - r - 2))
    x1 = min(img.width - 1, int(cx + r + 2))
    y0 = max(0, int(cy - r - 2))
    y1 = min(img.height - 1, int(cy + r + 2))
    for y in range(y0, y1 + 1):
        dy = y - cy
        for x in range(x0, x1 + 1):
            dx = x - cx
            dist = math.sqrt(dx * dx + dy * dy)
            if dist <= r - 1.0:
                px[x, y] = color
            elif dist < r + 1.0:
                alpha = int(color[3] * (1.0 - (dist - (r - 1.0)) / 2.0))
                if alpha > 0:
                    bg = px[x, y]
                    a = alpha / 255.0
                    px[x, y] = (
                        int(bg[0] * (1 - a) + color[0] * a),
                        int(bg[1] * (1 - a) + color[1] * a),
                        int(bg[2] * (1 - a) + color[2] * a),
                        max(bg[3], alpha),
                    )


def draw_spotify_waves(draw, size, c1, c2, c3):
    # Official Spotify soundwave proportions (slightly tilted clockwise)
    cx = size * 0.48
    cy = size * 0.90
    waves = [
        (size * 0.56, -113, -57, size * 0.072, c1),
        (size * 0.44, -112, -58, size * 0.062, c2),
        (size * 0.32, -110, -60, size * 0.052, c3),
    ]
    for r, a0, a1, width, col in waves:
        dot_r = width / 2.0
        steps = 160
        for i in range(steps + 1):
            ang = math.radians(a0 + (a1 - a0) * (i / steps))
            px = cx + r * math.cos(ang)
            py = cy + r * math.sin(ang)
            draw.ellipse((px - dot_r, py - dot_r, px + dot_r, py + dot_r), fill=col)


def create_spicetify_icon(size=1024):
    # Classic Spotify circle in Spicetify Coral-Orange (#FF5E3A) with dark #121212 waves
    img = Image.new("RGBA", (size, size), (0, 0, 0, 0))
    draw_aa_circle(img, size / 2.0, size / 2.0, size * 0.46, (255, 94, 58, 255))
    draw = ImageDraw.Draw(img)
    dark = (18, 18, 18, 255)
    draw_spotify_waves(draw, size, dark, dark, dark)
    return img


def create_autospicetify_icon(size=1024):
    # Subtle variation of official Spotify Green (#1DB954) with dark waves + Spicetify Coral top wave
    img = Image.new("RGBA", (size, size), (0, 0, 0, 0))
    draw_aa_circle(img, size / 2.0, size / 2.0, size * 0.46, (29, 185, 84, 255))
    draw = ImageDraw.Draw(img)
    dark = (18, 18, 18, 255)
    coral = (255, 255, 255, 255)
    draw_spotify_waves(draw, size, dark, dark, coral)
    return img


def save_variants(img_hi, name):
    for s, suffix in [(512, ""), (256, "-256"), (128, "-128"), (64, "-64")]:
        img_hi.resize((s, s), Image.Resampling.LANCZOS).save(OUT_DIR / f"{name}{suffix}.png", format="PNG")
    ico_sizes = [(16, 16), (24, 24), (32, 32), (48, 48), (64, 64), (128, 128), (256, 256)]
    img_hi.save(OUT_DIR / f"{name}.ico", format="ICO", sizes=ico_sizes)
    print(f"Generated {name} icons")


SPICETIFY_SVG = """<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 256 256" fill="none">
  <circle cx="128" cy="128" r="118" fill="#FF5E3A"/>
  <path d="M67 104C102 91 148 94 182 114" stroke="#121212" stroke-width="19" stroke-linecap="round"/>
  <path d="M75 135C105 124 143 127 171 144" stroke="#121212" stroke-width="16" stroke-linecap="round"/>
  <path d="M84 164C108 156 136 158 159 172" stroke="#121212" stroke-width="14" stroke-linecap="round"/>
</svg>
"""

AUTOSPICETIFY_SVG = """<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 256 256" fill="none">
  <circle cx="128" cy="128" r="118" fill="#1DB954"/>
  <path d="M67 104C102 91 148 94 182 114" stroke="#121212" stroke-width="19" stroke-linecap="round"/>
  <path d="M75 135C105 124 143 127 171 144" stroke="#121212" stroke-width="16" stroke-linecap="round"/>
  <path d="M84 164C108 156 136 158 159 172" stroke="#FFFFFF" stroke-width="14" stroke-linecap="round"/>
</svg>
"""


def main():
    save_variants(create_spicetify_icon(1024), "spicetify")
    save_variants(create_autospicetify_icon(1024), "autospicetify")
    (OUT_DIR / "spicetify.svg").write_text(SPICETIFY_SVG, encoding="utf-8")
    (OUT_DIR / "autospicetify.svg").write_text(AUTOSPICETIFY_SVG, encoding="utf-8")


if __name__ == "__main__":
    main()
