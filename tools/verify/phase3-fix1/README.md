# Phase 3.1 fixture — `boxcyl.fettle`

Deterministic 2-object scene used by the Phase 3.1 camera-navigation harness
(`camera_nav`, `nav_presets`) and the windowed fps probe.

- **box**: 30 × 30 × 30 mm box, bbox `[-15,-15,0] .. [15,15,30]` (12 tris)
- **cylinder**: radius 8 mm, height 40 mm, 64 segments, at `[35, 0, 0]`,
  bbox `[27,-8,0] .. [43,8,40]` (252 tris)
- Combined visible bbox `[-15,-15,0] .. [43,15,40]`, centre `(14, 0, 20)`.
- Total 2 objects / 264 tris.

Generated from `boxcyl.json` with the shipped Phase 2 script runner at
baseline HEAD `db29684`:

```sh
./target/release/fettle run tools/verify/phase3-fix1/boxcyl.json
# Added Box "box" — 30 × 30 × 30 mm.
# Added Cylinder "cylinder" — radius 8 mm, height 40 mm, 64 segments.
# Saved scene: 2 objects → boxcyl.fettle.
```

`boxcyl.fettle` SHA-256:
`045a93941ac0045141d8081bc7fa8f18f96a1740386c8e8d0386568b742bfac1`
(7,025 bytes; magic `FETTLEP1`, json_len 569, payload_len 6432).

Verified to open with the real app window:
`./target/release/fettle-app --open tools/verify/phase3-fix1/boxcyl.fettle --smoke-frames 10 --screenshot /tmp/boxcyl_smoke.png`
→ exit 0, 1280×800 PNG non-blank (luma variance 416.93, 179 sampled colours).

Regenerate deterministically (bytes reproducible; delete `boxcyl.fettle`
first if you want a clean write): run the command above from the repo root.
The script is relative-path based; `save boxcyl.fettle` resolves next to the
script file.
