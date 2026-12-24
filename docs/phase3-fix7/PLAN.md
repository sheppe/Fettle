# Phase 3.8 (phase3-fix7) — Deep repair completeness + cancellable long ops

> **Owner report (2026-12-24):** "The deep repair option fails on the attached file. Is it due to an arbitrary timeout on deep repairs? I want this application to be able to repair anything, but definitely make the cancel option available and clear for the user (which it currently isn't)."
> **Owner file:** `Owlbear_Cub_01_32mm.stl` — 79,993,634 B, **1,599,871 triangles**, bbox 24.62 × 22.81 × 22.86 mm. Scratch copy for all agents: `/home/sheppe/.hermes/cache/scratch/fettle-deep-repair/owlbear_cub.stl` (never commit the 76 MB file).
> **Protocol:** `/goal-coding-team` — coordinator scopes/briefs/verifies; researcher diagnoses; software-engineer implements; application-tester verifies independently; ux-designer owns the UI contract; technical-writer owns close-out docs.

---

## Coordinator reproduction (release CLI at `50f53db`)

| Run | Result |
|---|---|
| `fettle repair owlbear_cub.stl --json base_report.json` | **35.5 s** → `partially_repaired`; found 115 holes / 76 flipped / 4 dup / 1 degenerate / 13 non-manifold edges / 24 non-manifold verts / 14 pieces; left **5 boundary edges**, 6 conflicting edges, 25 non-manifold edges, 17 duplicate faces; kernel rejected. |
| `fettle repair owlbear_cub.stl --deep --json deep_report.json` | **4 rounds, 79.991 s, watertight=false**, exit 1 → `partially_repaired`: open holes **fixed** (0 boundary edges), 23/24 bowtie verts fixed, but **3 non-manifold edges remain (blocking)**, **15 duplicate faces**, **5 inside-out shells**; `kernel_status: NoError (volume 4378.05)`. |

### Answer to the owner's question (preliminary, CLI-verified)

**No — it is not the timeout.** Deep repair used 80 s of the 600 s / 5-round budget and stopped at round 4 on the **no-progress** stop condition (consecutive round signature equal): the repair passes reached a fixed point with 3 non-manifold edges + 15 duplicate faces + 5 inside-out shells still present. Two related issues are real:

1. The **time budget is only checked between rounds** (`crates/repair/src/deep.rs:303`), so a single pathological round is unbounded; and the loop has **no cancel token** (progress callback only).
2. In the app, **Repair and DeepRepair have no Cancel affordance at all** — `BusyKind::cancellable()` and `shows_cancel_unavailable()` (`crates/app/src/lib.rs:604–619`) include neither, so the busy card shows no button and no explanation; the worker's `cancel: AtomicBool` is only checked before the worker starts (`lib.rs:3122`), never during `repair_for_ui`. The UI calls deep repair as `start_async_repair(name, true, 5, 600.0)` (`lib.rs:8771`). Cancel tokens exist only in `simplify.rs` and `pinch.rs`.

---

## Tickets

| Ticket | Owner | What |
|---|---|---|
| **DR-T1** | @researcher | Root-cause memo `docs/phase3-fix7/RESEARCH.md`: characterise the remaining defects on the deep-repaired owlbear_cub (3 non-manifold edges, 15 duplicate faces, 5 inside-out shells, 14 disconnected pieces — dump the exact topology), which passes miss them and why; propose bounded, deterministic, general fixes (no special-casing the file); assess the no-progress stop condition; design the cancellation path (token through `repair_with_options` / `deep_repair_with_options` / passes; achievable latency) and the mid-round time-budget semantics. |
| **DR-T2** | @software-engineer | **Repair completeness**: deep repair on owlbear_cub ends **strict watertight, 0 remaining issues, status `repaired`, exit 0** (advisory thin-wall warnings allowed), deterministic and bounded; no regression on the Phase 3.7 matrix (owlbear 1,680,604; high_genus; honest carve-outs stay honest). Synthetic regression tests for each resolved defect class. |
| **DR-T3** | @software-engineer | **Cancellation**: real cancel for Repair and DeepRepair (token + progress through repair passes and the deep loop; mid-round checks); UI `Cancel operation` button during Repair/DeepRepair/Import with working `Cancelled. Scene unchanged.` (scene, digest, undo unchanged; stale worker result ignored); `Cancel unavailable` only where truly uncancellable (kernel monolithic modify ops); honor time budget inside a round. |
| **DR-T4** | @ux-designer | UX contract for the busy card + deep repair flow: cancel affordance clarity (`Cancel operation` vs `Cancel unavailable`), progress copy for deep repair (round + percent, preferred over timers), status after cancel, error/report copy for a still-failing deep repair; spec delta in `docs/phase3/ux.md` and a virtual-desktop review with screenshots (cancel button visible during deep repair, click → cancelled, deep repair — pass / fail states). |
| **DR-T5** | @application-tester | Independent verification (`docs/phase3-fix7/VERIFICATION.md`): owner's file deep repair → strict watertight + 0 remaining; cancel latency + `Cancelled. Scene unchanged.` via UI harness and CLI; phase 3.7 matrix regression; full workspace tests + harness + docs checks. |

## Invariants

- **Honest failure stays honest**: never claim watertight when it isn't; never silently keep a broken mesh; the invalid-input carve-out remains.
- Deterministic (no RNG, stable ordering); bounded (time/round budgets honored; cancel leaves no partial state).
- Engine changes stay in `crates/{repair,kernel,scene,cli,app}` as appropriate (no UI logic in core crates); UI mutations only through commands; `xtask layers` clean.
- The owner's STL is never committed; fixtures for tests are small synthetic meshes plus the scratch copy path.
- All existing tests stay green; harness cases (66) stay green; SPDX headers on new files; docs check 27/27.
- `docs/phase3-fix7/` holds PLAN / TEAM_LOG / RESEARCH / VERIFICATION / reviews / STATUS.

## Definition of done

1. `fettle repair <owlbear_cub> --deep` → exit 0, `deep.watertight: true`, `issues_remaining: 0`, status `repaired`, within the 600 s budget.
2. Cancelling a running Repair/DeepRepair in the app: button visible and clear, click → cancel within the agreed latency (≤ 1 s), `Cancelled. Scene unchanged.`, scene/digest/undo unchanged; UX review PASS; tester verifies.
3. No regression: `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`, `check-license-headers.py`, `cargo xtask layers`, `check_docs.py` 27/27, `ui_harness` 66 cases green, phase 3.7 matrix unchanged.
4. Tester: zero open P0/P1 on the final tree; `docs/phase3-fix7/STATUS.md` written by coordinator; docs updated (user guide / CHANGELOG) by technical-writer.

## Rounds

- **R1** — researcher memo + engineer implementation (T2 + T3) + tester baseline/plan + ux spec, in parallel.
- **R2** — independent verification + UX review; fix round for findings.
- **R3** — close-out docs + STATUS + final gate.

## Owned paths

| Who | Paths |
|---|---|
| @software-engineer | `crates/repair/**`, `crates/app/**`, `crates/cli/**`, `crates/scene/**` (tests with the code) — not `tools/verify/**`, not `docs/**` |
| @application-tester | `tools/verify/**`, `docs/phase3-fix7/VERIFICATION.md` |
| @ux-designer | `docs/phase3/ux.md`, `docs/phase3-fix7/UX_*.md`, `docs/phase3-fix7/shots/**` |
| @researcher | `docs/phase3-fix7/RESEARCH.md` |
| @technical-writer | `docs/user-guide.md`, `CHANGELOG.md`, `docs/phase3-fix7/CLOSEOUT.md` (final round) |
| @coordinator | `docs/phase3-fix7/{PLAN,TEAM_LOG,STATUS}.md`, commits |
