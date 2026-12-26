# Phase 3.8-fix (phase3-fix8) — Repair dead end: residue after normal repair, hidden deep offer, error path

> **Owner report (2026-12-26):** "The deep repair buttons are gone from the UI, and the normal repair on this file fails in like 2 seconds." — `dragon head 1.stl`. "we have to fix it"
> **Owner file:** `/run/media/sheppe/Sheppe Storage/3D Objects/dragon head 1.stl` — 25,001,934 B, **500,037 triangles**, sha256 `16f71859270dcfb87d82ef3e49bfe604fd0b1e639f0263f55801a115f2fcb253`. Scratch copy (all agents): `/home/sheppe/.hermes/cache/scratch/fettle-dragon/dragon_head_1.stl` — never commit, never write to the source path; re-copy from source if the scratch copy is pruned.
> **Protocol:** `/goal-coding-team` — coordinator scopes/briefs/verifies; researcher diagnoses; software-engineer implements; application-tester verifies independently; ux-designer owns the UI contract; technical-writer owns docs.
> **Baseline pin:** `362807b` (code unchanged since `c0cdb1f`, Dec 24). Release binaries rebuilt (`cargo build --release -p fettle-cli -p fettle-app`) and current.

---

## Coordinator reproduction (release CLI at `362807b`)

| Run | Result |
|---|---|
| `fettle repair dragon_head_1.stl --json` | **exit 1, wall 2.09 s.** Output: *Found 5 open holes (blocking)* → fixed 7 holes (13 tris); *Found 3 duplicate faces (warning)* → removed 3; *Found 7 non-manifold edges (blocking)* → resolved 7 (removed 7 fins, filled 7 holes); *Found 5 non-manifold vertices (blocking)* → separated 7 bowtie vertices; **`Warning: Kernel rejected repaired mesh: mesh is not closed and manifold`**; `Result: Partially repaired — 4 found, 4 fixed, 0 remaining (issues). Mesh is NOT watertight.` JSON: `result.status=partially_repaired`, `issues_found=4, issues_fixed=4, issues_remaining=0`, `watertight=false`, `kernel_valid=false`, `kernel_status="mesh is not closed and manifold; mesh is edge-watertight but kernel-invalid"`, `post.boundary_edges=0, non_manifold_edges=0, non_manifold_vertices=0, duplicate_faces=0`, **`post.inconsistent_edges=6`**, `post.inverted_shells=0`, `post.watertight=true` (non-strict diagnostic flag) vs `result.watertight=false` (strict). |
| `fettle repair dragon_head_1.stl --deep --json` | **exit 0, wall 5.51 s**, `deep={rounds: 2, watertight: true, elapsed_s: 3.465}`, `status=repaired`, `issues_remaining=0`, `kernel_status="NoError (volume 352046.595020)"`, `post.inconsistent_edges=0`; 1 thin-wall warning (19 areas, thinnest 0.01 mm). |

### Why the owner sees "fails in 2 s" and no deep button (grounded in code)

1. **The normal repair leaves winding damage it does not repair or count.** Pre-repair `inconsistent_edges=0`; after the repair passes `post.inconsistent_edges=6` and the kernel rejects the mesh → `strict_post` false → `status=partially_repaired` (`crates/repair/src/lib.rs` ~1468–1490), **but** there is no issue entry for the new inconsistency (the `flipped_normals` issue is only created when **pre** has inconsistent/inverted faces, `lib.rs:941`), so `issues_remaining=0`, `issues_found=4, fixed=4`. Deep repair fixes it on round 2 because the next round starts with `pre.inconsistent_edges=6 > 0` and runs the orientation pass (`lib.rs:602, 941`).
2. **The deep offer is hidden when `remaining == 0`.** `report_dialog()` sets `deep_offer: meta.remaining > 0` (`crates/app/src/lib.rs:2601`); the dialog only renders `Try deep repair (slower)` under `if d.deep_offer` (`lib.rs:8875`). On this file `remaining=0` → **no button**, even though the result says *partially repaired … not watertight*.
3. **A repair `Err` dead-ends.** Sync `act_repair` (`lib.rs:2558`) and the async worker `Err(raw)` branch (`lib.rs:3342–3355`) only call `set_status(msg, true)` — no report dialog and no deep offer.
4. **UI path:** 500,037 tris > 50,000 → `act_repair` uses the async worker (`start_async_repair`), which opens the report dialog when `meta.found > 0`.

**The 6 inconsistent edges are introduced by the repair passes themselves** (deep round 2 fixes them) — root cause of which pass (bowtie split inward offset? hole-fill patch winding? non-manifold fin removal?) is **DR8-T1**.

---

## Tickets

| Ticket | Owner | What |
|---|---|---|
| **DR8-T1** | @researcher | Root-cause memo `docs/phase3-fix8/RESEARCH.md`: which pass(es) introduce the 6 inconsistent edges on dragon_head_1.stl and why (mechanism + code lines); why deep round 2 repairs them; what the general fix is (orientation repair after topology-changing passes; invariants a fill/split patch must satisfy: patch edge winding opposite to the boundary edge it pairs with, neighbour-consistent orientation); how `inconsistent_edges`/`inverted_shells`/kernel rejection must enter issue accounting per D9/D-F8-3 (new `flipped_normals` remaining entry vs new category — keep vocabulary table); the correct `deep_offer` predicate inputs available in `RepairMeta` (`crates/scene/src/engine.rs:87`, `lib.rs` `report_dialog`, `engine.rs:320–340` status recompute — note it can override `partially_repaired` to `repaired` when `remaining==0`); error-path dialog shape consistent with house style; list of all places that need the predicate. Cite file:line. |
| **DR8-T2** | @software-engineer | **Repair integrity**: `fettle repair dragon_head_1.stl --json` (no `--deep`) → **exit 0, `status=repaired`, `watertight=true`, `kernel_valid=true` (`NoError`), `issues_remaining=0`**, output watertight; no file special-casing. General: after any pass that changes topology, restore winding consistency (re-orient) before reporting, and if inconsistency persists count it as a **blocking remaining issue** — never `issues_remaining: 0` with `watertight: false` (D-F8-3). No regression on the owner owlbear file (`~/.hermes/attachments/Owlbear_Cub_01_32mm.stl` → copy to scratch first; never write there) or corpus. Unit tests would fail if the change regressed (incl. a synthetic case that triggers the introduced-inconsistency path). |
| **DR8-T3** | @software-engineer | **Deep offer + error path (UI)**: (a) `deep_offer` true whenever the outcome is not clean — `remaining > 0` **or** `!after_watertight` **or** `status ∉ {clean, checked, repaired, flagged}` **or** kernel rejected (`kernel_valid=false`/kernel warning) — on both sync (≤50k) and async (>50k) paths (D-F8-1); keep `Try deep repair (slower)` disabled-while-busy (D-DR-1). (b) A repair `Err` on either path opens the repair report dialog for that object with the plain error sentence as item line, `Result: Could not repair — {sentence}`, deep offer enabled (D-F8-2); red status line may also stay. Add/extend `RepairMeta` (or `RepairReportDlg`) as needed. Widget/unit tests for every state. |
| **DR8-T4** | @application-tester | Independent verification `docs/phase3-fix8/VERIFICATION.md` + `tools/verify/results/phase3-fix8/**`: baseline evidence at `362807b` (CLI + in-app repro on `:20`), verification harness cases for the 4 dialog states (clean no-offer / partial or could-not with offer / error with dialog+offer), the dragon-head async flow (normal repair → verdict; deep offer if still needed → deep → repaired), sync path coverage; **fix the 3 fixture-absent harness cases left skipped in phase3-fix7 (F-8) so the whole harness is runnable and green** (D-F8-5); corpus sweep over `corpus/real` (201 STLs) `fettle repair --json` before/after status histogram with no regressions; gate scripts PASS. Evidence committed under `tools/verify/results/phase3-fix8/`. |
| **DR8-T5** | @ux-designer | UX delta + reviews: baseline capture of the broken flow on `:20` (drag/open `dragon_head_1.stl` → Repair → report shows *Partially repaired …* and no deep button); UX contract `docs/phase3-fix8/UX_DELTA.md` for the report dialog states + error state (copy, layout, offer rules, disabled-while-busy, D-DR-1 card-above-dialog rule intact); after the fix, real-pointer review with screenshots under `docs/phase3-fix8/shots/`; PASS with 0 open P0/P1. |
| **DR8-T6** | @technical-writer | Close-out docs after the code is frozen: `docs/user-guide.md` (when the deep offer appears, repair-error recovery, honest result wording), `docs/phase3/ux.md` §16/17 if the contract changed, `CHANGELOG.md` `[Unreleased]`, `docs/phase3-fix8/CLOSEOUT.md`; `check_docs.py` 27/27. |

## Rulings (coordinator)

- **D-F8-1 — Deep offer predicate.** Offer `Try deep repair (slower)` whenever the repair did not reach a clean, watertight, kernel-valid result: `remaining > 0` OR `status ∈ {partially_repaired, could_not_repair}` OR `!after_watertight` OR kernel rejected. Never hide the recovery path behind a counter that disagrees with the status/watertightness.
- **D-F8-2 — Repair failure never dead-ends.** A repair `Err` opens the repair report dialog for that object: item line = the plain error sentence (capitalized, house style), `Result: Could not repair — {sentence}`, deep offer enabled (deep may still fail honestly). Both sync and async paths. No invented numbers: if before/after metrics are unavailable, omit those lines rather than show zeros.
- **D-F8-3 — Honest accounting.** If post-repair diagnostics still show `inconsistent_edges > 0` or `inverted_shells > 0`, the report counts it as a remaining **blocking** issue (existing `flipped_normals` vocabulary preferred; a new category is allowed only with the vocabulary table + JSON code), and `issues_found = fixed + partial + unfixed + flagged` holds. Never `issues_remaining: 0` with `watertight: false`.
- **D-F8-4 — General fix, no file special-casing.** Fix the pipeline mechanics; owner files are never committed; tests use synthetic meshes; the dragon-head copy is scratch-only verification input. Corpus files stay as shipped.
- **D-F8-5 — No skipped harness cases.** The 3 phase3-fix7 cases that could not run (scratch-pruned fixtures) must be made runnable from in-repo fixtures/generators and green. Report runnable/skipped counts as numbers; zero skipped.
- **D-F8-6 — Verification on fresh input.** Evidence must include at least one input not used while developing the fix (dragon head counts for the round; the corpus sweep covers the rest) and every branch of the changed gating (clean / partial / could-not / error).

## Invariants

- Honest failure stays honest: never claim watertight when it isn't; never silently keep a broken mesh; invalid input carve-out unchanged.
- Deterministic (no RNG, stable ordering); bounded; no partial state on cancel.
- Core crates carry no UI deps (`cargo xtask layers`); UI mutations only via commands.
- All existing tests stay green; SPDX headers on new files; docs check 27/27.
- `docs/phase3-fix8/` holds PLAN / TEAM_LOG / RESEARCH / VERIFICATION / reviews / STATUS.

## Definition of done

1. `fettle repair dragon_head_1.stl` → exit 0, `repaired`, `watertight=true`, `kernel_valid=true`, `issues_remaining=0` (thin-wall warning allowed), comparable speed (target ≤ 6 s).
2. Any remaining partial/unrepaired/error outcome in the app shows the report dialog with a working `Try deep repair (slower)` (per D-F8-1/2), on both sync and async paths; error path verified.
3. No report ever shows `0 remaining` with a non-watertight/kernel-rejected mesh.
4. No regressions: `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`, `check-license-headers.py`, `cargo xtask layers`, `check_docs.py` 27/27, phase3-fix8 gate PASS, harness fully runnable/green (0 skipped), corpus sweep no status regressions.
5. Tester zero open P0/P1; UX PASS; docs updated; `docs/phase3-fix8/STATUS.md` written; owner report answered.

## Rounds

- **R1** — researcher memo (T1) + engineer implementation (T2+T3) + tester baseline/plan/harness (T4) + ux baseline/spec (T5), in parallel.
- **R2** — independent verification + UX review; fix round for findings.
- **R3** — close-out docs + STATUS + final gate.

## Owned paths

| Who | Paths |
|---|---|
| @software-engineer | `crates/repair/**`, `crates/scene/**`, `crates/app/**`, `crates/cli/**` (tests with the code) — not `tools/verify/**`, not `docs/**` |
| @application-tester | `tools/verify/**`, `docs/phase3-fix8/VERIFICATION.md`, `docs/phase3-fix8/results/**` (if used) |
| @ux-designer | `docs/phase3/ux.md`, `docs/phase3-fix8/UX_*.md`, `docs/phase3-fix8/shots/**` |
| @researcher | `docs/phase3-fix8/RESEARCH.md` |
| @technical-writer | `docs/user-guide.md`, `docs/phase3/ux.md` (§ wording, final round), `CHANGELOG.md`, `docs/phase3-fix8/CLOSEOUT.md` |
| @coordinator | `docs/phase3-fix8/{PLAN,TEAM_LOG,STATUS}.md`, `docs/phase3-fix8/briefs/**`, commits |
