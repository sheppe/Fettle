# phase3-fix11 after-fix real-pointer capture (code pin 2e6eb44)

App: `target/release/fettle-app` built at code pin `2e6eb44`, sha256 `902c9ad6b79a141cef008ed162c74282a9977fec10fa9b35f0e74a77fdaf0992`. Same script/method/sizes as baseline (`../baseline/ui/capture_real.py`).

| shot | modal | primary fill h | secondary fill h | verdict |
|---|---|---|---|---|
| `1280x800_about.png` | (405,319) 482x303 | [32] | [] | **PASS** |
| `1280x800_cut.png` | (385,306) 522x330 | [32] | [32] | **PASS** |
| `1280x800_cut_custom.png` | (385,306) 522x330 | [32] | [32] | **PASS** |
| `1280x800_emboss.png` | (365,270) 562x402 | [32] | [30, 32] | **PASS** |
| `1280x800_emboss_error.png` | (365,156) 562x630 | [32] | [30, 32] | **PASS** |
| `1280x800_export.png` | (385,304) 522x334 | [32] | [30, 32] | **PASS** |
| `1280x800_exportwarn.png` | (385,293) 522x356 | [32] | [30, 32, 32] | **PASS** |
| `1280x800_hollow.png` | (405,350) 482x242 | [32] | [32] | **PASS** |
| `1280x800_importstl.png` | (405,343) 482x256 | [32] | [32] | **PASS** |
| `1280x800_kbdshortcuts.png` | (385,195) 522x551 | [32] | [] | **PASS** |
| `1280x800_lithophane.png` | (365,263) 562x417 | [32] | [30, 32] | **PASS** |
| `1280x800_preferences.png` | (385,303) 522x337 | [32] | [32] | **PASS** |
| `1280x800_repairreport.png` | (365,333) 562x276 | [32] | [] | **PASS** |
| `1280x800_savechanges.png` | (405,387) 482x168 | [32] | [32] | **PASS** |
| `1280x800_simplify.png` | (385,331) 522x279 | [30, 32] | [30, 32] | **PASS** |
| `960x600_about.png` | (245,221) 482x300 | [32] | [] | **PASS** |
| `960x600_cut.png` | (225,206) 522x330 | [32] | [32] | **PASS** |
| `960x600_cut_custom.png` | (225,134) 522x474 | [32] | [32] | **PASS** |
| `960x600_emboss.png` | (205,170) 562x402 | [32] | [30, 32] | **PASS** |
| `960x600_emboss_error.png` | (205,83) 562x577 | [32] | [30, 32] | **PASS** |
| `960x600_export.png` | (225,203) 522x335 | [32] | [30, 32] | **PASS** |
| `960x600_exportwarn.png` | (225,193) 522x356 | [32] | [30, 32, 32] | **PASS** |
| `960x600_hollow.png` | (245,251) 482x240 | [32] | [32] | **PASS** |
| `960x600_importstl.png` | (245,244) 482x254 | [32] | [32] | **PASS** |
| `960x600_kbdshortcuts.png` | (225,96) 522x550 | [32] | [] | **PASS** |
| `960x600_lithophane.png` | (205,163) 562x416 | [32] | [30, 32] | **PASS** |
| `960x600_preferences.png` | (225,202) 522x338 | [32] | [32] | **PASS** |
| `960x600_repairreport.png` | (205,233) 562x276 | [32] | [] | **PASS** |
| `960x600_savechanges.png` | (245,289) 482x164 | [32] | [32] | **PASS** |
| `960x600_simplify.png` | (225,233) 522x277 | [30, 32] | [30, 32] | **PASS** |

Summary: **30 of 30 dialog-size captures PASS** (every action button fill 32 px painted, no accent fill missing; modal heights follow the size: e.g. fresh dialogs 236–550 px; Emboss with long-font-path error at 960x600 capped to 576 px = V−24 with the error text in the scrolling body and the `Apply`/`Cancel` footer fully visible at 32 px; the 1280x800 equivalent 629 px < 776).

## Extras at code pin 2e6eb44 (`extras.json`, `after_extras.py`)

- `1280x800_cut_custom.png`: Cut Custom (Custom radio clicked) — modal 474 px, primary fill 32/32, inside modal (recaptured after the OCR click missed `Custom` in the bulk run).
- `960x600_tall_error_before_scroll.png` / `960x600_tall_error_after_scroll.png`: Emboss with a 1200-char bad font path at 960x600 — modal 562x577 at (205,83) in **both** shots (V−24 cap); footer `Apply` (662,611 88x32) and `Cancel` (566,611 88x32) identical and inside the modal before and after 6 wheel notches over the body; a body field component visible at (548,185) before scrolling is gone after → the body moved, the footer did not.
- `1280x800_resize_before.png` → `960x600_resize_after.png`: Emboss open, window resized 1280x800 → 960x600: modal 562x402 re-centred (365,270)→(205,170); footer buttons still 32 px and inside the modal after the resize.
