# RustPlay Design System (`DESIGN.md`)

Single source of truth for all visual tokens, spacing, typography, icons, and interaction states.
All values live in [`rust-port/crates/app/ui/theme.slint`](rust-port/crates/app/ui/theme.slint) and are referenced everywhere in `app.slint`, `widgets.slint`, `dialogs.slint`, and `icons.slint` — no ad-hoc hex colors or random spacing.

## 1. Visual Principles
- **Video first:** Neutral low-glare surfaces frame the picture. Controls sit quiet and compact; fullscreen hides chrome and shows a floating translucent bar only on pointer activity.
- **No generic AI palettes:** Strictly graphite/zinc neutrals + intentional warm rust-amber accent matching the RustPlay logo (`#DE752B` / `#D97706`). Zero purple, indigo, violet, or neon glows.
- **Predictable VLC-like layout:** Classic top menu bar → video viewport (+ optional docked playlist) → optional advanced controls bar → seek row + transport row → slim status bar.
- **Crisp, subtle motion:** Short hover/press/track transitions (`100–140 ms`). Zero continuous idle animations so idle CPU stays near `0%`.

## 2. Color Tokens (Dark & Light)

| Token | Dark | Light | Usage |
|---|---|---|---|
| `bg-canvas` | `#09090b` | `#f4f4f5` | Viewport & idle canvas backdrop |
| `bg-video` | `#000000` | `#000000` | Active video letterbox/pillarbox frame |
| `bg-surface` | `#121215` | `#ffffff` | Menu bar, transport deck, playlist, dialog cards |
| `bg-elevated` | `#1b1b20` | `#f1f1f4` | Secondary buttons, status bar, popups, rows |
| `bg-hover` | `#26262e` | `#e4e4e9` | Hover wash on ghost buttons & menu rows |
| `bg-active` | `#31313b` | `#d4d4dc` | Pressed wash, slider rail, open menu tab |
| `bg-overlay` | `#121215eb` | `#ffffffee` | Fullscreen floating controller |
| `border` | `#25252d` | `#d4d4dc` | Hairline dividers & default input/card borders |
| `border-strong` | `#3c3c48` | `#a1a1aa` | Popup borders, hover borders, raised cards |
| `text-primary` | `#f4f4f5` | `#18181b` | Headings, active labels, menu text (contrast ≥ 13:1) |
| `text-secondary` | `#a1a1aa` | `#52525b` | Labels, shortcuts, inactive icons (contrast ≥ 6:1) |
| `text-muted` | `#7e7e8a` | `#71717a` | Tertiary captions, disabled labels |
| `accent` | `#d97706` | `#b45309` | Primary CTA, seek progress, active toggles, focus ring |
| `accent-hover` | `#f59e0b` | `#92400e` | Accent hover/pressed state |
| `accent-soft` | `#2c1d09` | `#fef3c7` | Tinted fill for active toggles & current playlist row |
| `accent-text` | `#ffffff` | `#ffffff` | Foreground on solid `accent` fills |
| `danger` | `#ef4444` | `#b91c1c` | Recording dot, error indicators |
| `danger-soft` | `#2c1215` | `#fee2e2` | Error callout backdrop |
| `success` | `#22c55e` | `#15803d` | Playing status dot |
| `warning` | `#f59e0b` | `#b45309` | Paused/buffering status dot |

## 3. Spacing Scale (4 / 8 px Grid)

| Token | Value | Usage |
|---|---|---|
| `space-1` | `4px` | Tight icon/label gap, inline row padding, separator margin |
| `space-2` | `8px` | Control gaps, compact padding, horizontal cluster spacing |
| `space-3` | `12px` | Section padding, card inner padding, toolbar horizontal inset |
| `space-4` | `16px` | Dialog outer padding, centered empty/ended state spacing |
| `space-5` | `20px` | Hero spacing on first-run/about screens |

## 4. Layout Dimensions

| Element | Size |
|---|---|
| Menu bar height | `26px` |
| Resume banner height | `32px` |
| Advanced controls bar height | `34px` |
| Bottom transport deck height | `74px` |
| Status bar height | `22px` |
| Docked playlist width | `288px` |
| Fullscreen controller size | `680px × 70px` (or full-width minus `16px`) |
| Dialog label column | `120px` (unified across all forms) |
| Minimum click target | `28px × 28px` (`34px × 34px` for hero play/pause/replay) |

## 5. Corner Radius

| Token | Value | Usage |
|---|---|---|
| `radius-xs` | `3px` | Indicators, thin bars, chapter ticks |
| `radius-sm` | `5px` | Ghost icon buttons, menu rows, list rows |
| `radius-md` | `6px` | Standard buttons, pill buttons, cards, popups |
| `radius-lg` | `8px` | Hero play/pause/replay button, fullscreen bar, hero badges |

## 6. Typography Scale

| Token | Size | Weight | Usage |
|---|---|---|---|
| `font-xs` | `10px` | `400/500` | Secondary metadata, volume `%`, playlist duration |
| `font-sm` | `11px` | `400/500` | Status bar, shortcuts, timestamps, pill buttons |
| `font-md` | `12px` | `400/500` | Menus, buttons, body text, form labels |
| `font-lg` | `14px` | `600` | Dialog headers, section titles |
| `font-xl` | `18px` | `600` | Empty/ended state headings, About title |

Font family: OS default (`Segoe UI` on Windows, full Unicode/Telugu/Kannada/Hindi fallback).

## 7. Icon System
- **Source:** **Lucide Icons** (ISC license, credited in `rust-port/CREDITS.md`).
- **Grid:** Exact `24 × 24` viewBox, uniform `stroke-width: 2px`, round line caps & joins (`fill: transparent` for line icons, solid `tint` only where semantically filled like `play`/`pause`/`square` transport glyphs or recording dot).
- **Sizes:** `14px` inline/compact pills, `16px` standard buttons/transport, `18px` hero transport button, `24px–32px` status badges.
- **No mixing:** Zero emojis or Unicode arrow substitutes inside buttons/headers.

## 8. Interaction States
Every interactive component (`RpButton`, `RpIconButton`, `RpHeroButton`, `RpPillButton`, `RpMenuTab`, `RpMenuRow`, `RpProgressSlider`) implements all five states:
- **Default:** Quiet neutral surface or transparent ghost; `text-secondary` / `text-primary`.
- **Hover:** `bg-hover` wash (`110ms` transition), `border-strong` (when bordered), foreground brightens to `text-primary`.
- **Pressed:** `bg-active` wash (or base `accent` on primary buttons).
- **Focus (`FocusScope`):** Crisp `1.5px` `accent` focus ring visible during keyboard Tab navigation; `Enter`/`Space` activates focused buttons.
- **Disabled:** Transparent / `bg-canvas`, `text-muted`, default cursor, click ignored.
