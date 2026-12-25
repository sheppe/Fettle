# Fettle logo & brand sheet

**Repair. Reshape. Print.** — the identity for Fettle, the open-source mesh-repair and small-editing workbench for 3D-printing.

![Fettle brand board — dark and light lockups, mark sizes, app tile, mono cut and wordmark](previews/brand-board.png)

## The idea

**Fettle** means to put something into good order. The mark is a solid isometric cube whose amber top face has been lifted and stitched back on: the seam stays open and the three ink stitches stay visible, because a repair should be visible, not disguised. The lowercase `fettle` wordmark is a warm humanist sans with one custom detail — the two `t` crossbars are fused into a single continuous bar, a stitch that holds the word together. Friendly, but drawn with an engineer's straight edge.

## Construction

- **Mark (512 × 512 viewBox):** regular isometric cube on a 60°/120° grid (hex circumradius **R = 196**; hexagon height 392; artwork box 339.5 × 416, centred at x = 256, y = 256 + lift/2). The top face is lifted **24 units** (0.122 R), giving a uniform **20.78-unit** (0.106 R) seam gap where the lift × cos 30° is vertical. The three lower faces meet flush in colour versions; the mono cut splits the left/right faces with a 10-unit vertical gap so the cube reads without colour.
- **Stitches:** three round-capped bars across the **top–right seam**, at **25 / 50 / 75 %** of the edge, perpendicular to it, centred on the gap; length **0.28 R** (54.9 units), width **0.068 R** (13.3 units), drawn in **Ink**, overlapping **17.1 units** into each face. They bridge the seam while the gap stays negative space (the ground shows through).
- **Wordmark:** lowercase `fettle`, **Cantarell Bold** (OFL 1.1) converted to outlines. The second `t` is moved 73/1000 em toward the first so the two crossbars overlap by 6 units and fuse into one bar; `l` and the final `e` move with it. Ink bounds: 2,382 × 759 units (ascender 749, x-height 496). No live text or font dependency is shipped.
- **Horizontal lockup (viewBox 1200 × 320):** mark ink height 280 (R = 131.9, lift = 16.2), gap 60, wordmark ink height 188 (ascender), optically centred on the mark; content 878.5 wide, centred. **Stacked lockup (600 × 560):** mark 240 tall, gap 44, wordmark 150 ink height.
- **App tile (512 × 512, 464 tile, radius 104):** the same mark (R = 156, lift = 20) on the existing deep-teal tile `#12595A` with the `#1E7473` rim, sized so the face colours stay ≥ 3:1 on the tile. `favicon-16/32.png` are direct exports of the tile.

## Colour & contrast

WCAG 2.x relative-luminance contrast ratios. Required: ≥ 4.5:1 for wordmark text, ≥ 3:1 for mark graphics against their ground.

| Token | Hex | Use | Contrast |
|---|---|---|---|
| **Ink** | `#1C1F25` | dark ground; light-ground wordmark; seam/stitch thread | 14.63:1 on Paper |
| **Paper** | `#F4F1EA` | light ground; dark-ground wordmark | 14.63:1 on Ink |
| **Amber** | `#F5A623` | dark-ground top face; app accent | **8.15:1** on Ink |
| **Mint** | `#7FD1C1` | dark-ground left face | **9.27:1** on Ink |
| **Teal** | `#2FB6A8` | dark-ground right face; app accent | **6.59:1** on Ink |
| **Amber Deep** | `#C07607` | light-ground top face | **3.19:1** on Paper |
| **Teal Deep** | `#12595A` | light-ground left face; app tile | **7.15:1** on Paper |
| **Teal Mid** | `#1B8D85` | light-ground right face | **3.58:1** on Paper |
| **Tile** | `#12595A` (+ rim `#1E7473`) | app icon, favicons | Amber 3.98:1 · Mint 4.53:1 · Teal 3.22:1 |

- **Wordmark:** Paper on Ink **14.63:1** and Ink on Paper **14.63:1** (both far above 4.5:1). The mono cut is Ink on Paper / Paper on Ink, also 14.63:1.
- **Stitches (Ink) on the faces they cross:** dark ground — Amber **8.15:1**, Teal **6.59:1**; light ground — Amber Deep **4.59:1**, Teal Mid **4.08:1**; app tile — 8.15:1 / 6.59:1. All above 3:1. The seam itself is negative space, so it always shows the ground; on the dark mark the Ink threads meet the Ink ground at the seam by design.
- **Adjacent faces** are separated by hue or lightness plus the seam gap; the light palette's Amber Deep / Teal Mid / Teal Deep sit at 3.19 / 3.58 / 7.15:1 against Paper, and the dark palette's Amber / Mint / Teal at 8.15 / 9.27 / 6.59:1 against Ink.

## Clear space & minimum sizes

- **Clear space:** keep at least **25 % of the mark height** clear on every side of the artwork — **70 units** around the horizontal lockup at 1× (0.25 × 280; the stacked lockup uses 60 units). The shipped files carry transparent padding toward this (20 units vertical / 160 units horizontal in the horizontal lockup); add the remainder in layout and never let type or UI enter the 70-unit field or the seam gap.
- **Minimum sizes:** mark **16 px** in colour or mono (**24 px** preferred; at 16 px the amber lid, two teal faces and seam still read, the stitches are deliberate detail from ~48 px up). Horizontal lockup **140 px** wide digital / **32 mm** wide in print; stacked lockup **96 px** wide. At 16–32 px use the tiled favicon for app/tab/profile contexts — the `#12595A` tile guarantees contrast on any background.
- **Favicon / avatar:** use `assets/brand/favicon-16.png` / `favicon-32.png` (or `assets/icon.svg`); the tile supplies its own ground, so it works on any tab or profile colour.

## Files

```
assets/brand/
  logo-mark.svg                 mark, transparent — dark grounds (Ink)
  logo-mark-light.svg           mark, transparent — light grounds (Paper)
  logo-mark-mono.svg            one-colour mark, Ink (also logo-mark-mono-light.svg, Paper)
  wordmark.svg                  wordmark outlines, Ink (wordmark-light.svg, Paper)
  logo-lockup-dark.svg/.png     horizontal lockup for dark grounds (PNG 1200 × 320)
  logo-lockup-light.svg/.png    horizontal lockup for light grounds (PNG 1200 × 320)
  logo-lockup-stacked-dark.svg/.png   stacked lockup (PNG 600 × 560)
  logo-lockup-stacked-light.svg/.png
  logo-mono.svg/.png            one-colour horizontal lockup, Ink (logo-mono-light: Paper)
  logo-mark-1024/512/256.png    transparent mark exports (primary / dark grounds)
  favicon-16.png, favicon-32.png  app-tile exports
  wordmark.png                  1200-wide wordmark preview
assets/icon.svg + icon-256/512/1024.png   app tile using the same mark (coherent replacement)
docs/brand/LOGO.md, CONCEPTS.md
docs/brand/previews/brand-board.png, concepts.png, about-dialog.png
```

`assets/icon.svg` now carries the same mended-cube mark on the deep-teal `#12595A` tile; `icon-256.png`, `icon-512.png` and `icon-1024.png` were regenerated from it at the same paths/sizes, so packaging (`scripts/build-appimage.sh`, Flatpak, MSI, DMG, release workflow) needs no changes and the app's `Help ▸ About Fettle` dialog (which embeds `icon-256.png`) was rebuilt and checked.

## Do / don't

- **Do** use `logo-lockup-light` on Paper/white and `logo-lockup-dark` on Ink/near-black; use the SVG lockups for screens and keep **25 % of mark height** clear. Use `logo-mono` for single-colour print, stamps, engraving and one-ink merch.
- **Don't** fill the seam gap or recolour individual faces; don't outline the faces, move or rotate the stitches, or replace the fused `tt` with ordinary lettering. The visible seam and the fused `tt` are the identity.
- **Don't** place the vivid dark-ground mark on Paper or the deeper light-ground mark on Ink (contrast drops below 3:1); don't stretch, squash or add effects/gradients/shadows.
- **Don't** redraw the mark in the old `F`-plus-wireframe-cube style; the app tile is the same mark on `#12595A`.

## Where it appears

- **README header** — the horizontal lockup, light/dark switched with `<picture>` (`prefers-color-scheme`), 360 px wide (fixed 1200 × 320 files).
- **App** — `Help ▸ About Fettle` shows the new app tile; window/packaging icons come from `assets/icon.svg` / `icon-256/512/1024.png`. The empty-state/Objects panel wordmark idea in `docs/ux-review/UI_REVIEW.md` can use `logo-mark.svg` at 20–24 px.
- **Homepage / docs later** — `logo-lockup-light.svg` or `logo-lockup-dark.svg` in the header, `logo-mark.svg` as favicon source (or the tiled favicons), stacked lockup for square/social cards.
- **Print / one-colour** — `logo-mono.svg` (Ink) or `logo-mono-light.svg` (Paper), `logo-mark-mono*.svg`.

## Licensing

- **Wordmark outlines:** derived from **Cantarell Bold** (Copyright 2009–2010 Dave Crossland and contributors; SIL Open Font License 1.1, as shipped with GNOME), converted to paths and modified (fused `tt` crossbar). The wordmark is a logotype illustration; no font software is redistributed in this repo. Cantarell is installed at `/usr/share/fonts/cantarell/Cantarell-VF.otf` on this machine.
- **Mark, tile and lockup construction:** original vector work for Fettle, released under the repository's MIT licence. The generator lives in scratch (`fettle-logo/brandgen.py`) — the repo holds only the clean final SVGs/PNGs.
