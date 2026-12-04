# AutoSpicetify — Persistent Design System & Visual Charter

## 1. Aesthetic Philosophy
AutoSpicetify blends **Spotify's iconic dark obsidian minimalism** with **Spicetify's energetic coral-flame accent** ("la petite touche Spicetify"). Every surface prioritizes clarity, zero visual clutter, zero terminal raw output by default, smooth pill controls, and instant readability.

## 2. Color Palette Tokens
| Token | Hex | Usage |
| :--- | :--- | :--- |
| `--bg-base` | `#121212` | Primary application canvas background |
| `--bg-surface` | `#181818` | Cards, navigation sidebar, installer steps |
| `--bg-elevated` | `#242424` | Interactive tiles, hover surfaces, inputs |
| `--bg-highlight` | `#2A2A2A` | Pressed / active rows |
| `--border-subtle` | `rgba(255, 255, 255, 0.08)` | Hairline borders & dividers |
| `--brand-spotify` | `#1DB954` | Primary Spotify Green CTA buttons & active toggles |
| `--brand-spotify-hover` | `#1ED760` | Hover state for primary pill CTAs |
| `--brand-spicetify` | `#FF5733` | Spicetify accent badge, flame dot, highlight tags |
| `--brand-spicetify-glow` | `#FF2E63` | Gradient endpoint for Spicetify emblem & hero badges |
| `--text-primary` | `#FFFFFF` | Primary headings & high-emphasis labels |
| `--text-secondary` | `#B3B3B3` | Subtitles, helper descriptions, metadata |
| `--text-muted` | `#727272` | Placeholders & tertiary captions |
| `--status-success` | `#1DB954` | Verified / Patched / Active |
| `--status-warning` | `#FFA42B` | Spotify Update Detected / Store Version Warning |
| `--status-danger` | `#E91429` | Destructive actions / Unpatched errors |

## 3. Typography & Radii
- **Font Stack**: `'Circular Std', 'Inter', -apple-system, BlinkMacSystemFont, 'Segoe UI', Roboto, Helvetica, Arial, sans-serif`
- **Monospace Stack** (expandable logs/CLI preview only): `'JetBrains Mono', 'Cascadia Code', Consolas, monospace`
- **Pill Buttons**: `border-radius: 9999px; font-weight: 700; letter-spacing: 0.02em;`
- **Cards**: `border-radius: 12px;`
- **Modals / Windows**: `border-radius: 16px;`

## 4. Accessibility & Motion
- WCAG 2.1 AA contrast compliance (`#FFFFFF` on `#121212` = 18.7:1, `#B3B3B3` on `#181818` = 8.4:1, `#000000` on `#1DB954` = 9.0:1).
- Keyboard-navigable controls with `:focus-visible` `2px solid #1ED760`.
- Respects `@media (prefers-reduced-motion: reduce)`.
- Full RTL layout support (`dir="rtl"`) for Arabic (`ar`).

## 5. Iconography
1. **Spicetify Icon (`spicetify.ico` / `.svg` / `.png`)**: Dark obsidian badge with Spicetify's coral-red gradient ring (`#FF5733` -> `#FF2E63`), stylized triple sound-wave arcs, and a crisp white/coral flame spark accent. Used for the `Spicetify` launcher shortcut replacing Spotify.
2. **AutoSpicetify Icon (`autospicetify.ico` / `.svg` / `.png`)**: Builds directly on the Spicetify emblem with a subtle modification — integrating Spotify Green (`#1DB954`) and a sleek circular auto-sync/refresh arc + gear-arrow badge in the lower-right quadrant to represent automated restoration and configuration.
