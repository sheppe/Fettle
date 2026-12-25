# Fettle logo — directions explored (R1)

![Four explored Fettle logo directions: mended cube (chosen), stitched hex, mesh F, snap tile](previews/concepts.png)

Brief: a simple, distinctive mark for a local, honest 3D-printing repair tool; a lowercase `fettle` wordmark that works beside it; dark, light and one-colour cuts; legible at 16–32 px.

## Directions considered

1. **A — Mended cube (chosen).** *Coordinator seed, refined.* Regular isometric cube; the amber top face is lifted a uniform seam gap and held by three ink stitches on the top-right edge. The whole thing is built from the app's existing palette (amber + teal/mint) and can become the app tile. Refinements in R1: uniform seam gap derived from the lift (20.8 units at 0.122 R), three bolt-like round-capped ink stitches at 25/50/75 %, a single Ink thread construction that meets the ≥ 3:1 contrast bar on every face (on dark it merges with the Ink seam to form a stitched band; on light it bridges a Paper gap), deeper light-ground face set, a mono cut with a split lower edge, the `#12595A` app tile using the same drawing, and a custom `tt` ligature in the wordmark.
2. **C — Stitched hex.** *Coordinator draft.* Teal hexagon outline, jagged amber crack, three teal stitch bars. Rejected: an outline hexagon reads as a generic node/hexagon and loses solidity at 16 px; the crack says "broken" more than "mended"; outline detail collapses before the stitches do.
3. **D — Mesh F.** *Coordinator draft.* A blocked `F` built from triangulated mesh facets, one mint facet. Rejected: busy triangle edges at 32 px and below; the low-poly look is a cliché; the wordmark already starts with `f`; and the facets say "mesh data", not "put right".
4. **E — Snap tile.** *Coordinator draft.* Rounded tile split by a zigzag seam into teal/amber halves with dark stitches. Rejected: a tile inside a tile fights the app-icon container; the zigzag reads like a broken-image placeholder; dark stitches and a dark outline disappear at small sizes.

## Why the mended cube wins

- **Legible at 16 px:** the amber diamond lid, two distinct teal faces and the seam still read as a solid at 32 px and as an amber-topped cube/tile at 16 px with the app tile; stitches are a deliberate second-level detail (full at ≥ 48 px). [Brand board](previews/brand-board.png) shows 96/64/32/16 px and the mono cut.
- **Distinctive and on-message:** a lifted-and-stitched solid is "fettle" made visual — **visible** repair, nothing hidden — and it is a 3D-print object in the app's own colours, not a wrench or a generic wireframe cube. The fused `tt` crossbar repeats the same stitch idea in the wordmark, and the lowercase humanist letterforms keep it friendly rather than clinical.
- **One system, not a badge plus an unrelated icon:** the same mark is the standalone mark, the wordmark's partner and the `#12595A` app tile (coherent replacement of the old amber-`F` + wireframe icon, which had two competing symbols and could not hold the stitches).
- **Production-simple:** six SVG paths plus three strokes (seven shapes total), no gradients, no fonts in the files, pure geometry on a 60° grid; the same construction produces the one-colour cut, tile and favicons; palettes and contrast are computed in [LOGO.md](LOGO.md).

## Owner decision (2026-12-25)

**Approved as proposed** — no R2 tuning:
- app tile: the mended cube on `#12595A` replaces the old amber-`F` icon (`assets/icon.svg`, `icon-256/512/1024.png`, About dialog);
- seam voice: three stitches, lift 24 units (0.122 R) — as in the committed files;
- wordmark: fused `tt` crossbar kept;
- Cantarell Bold outlines, README lockup at 360 × 96 — as committed.
