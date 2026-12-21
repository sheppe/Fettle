# Phase 3.6 — TEAM LOG

## Kickoff — 2026-12-21

- Owner: simplify on the 1.6M+ tri owlbear locks up the app — no feedback, had to kill it; "whether it was processing in the background in a single thread or genuinely locked up" — unacceptable either way.
- Coordinator recon: Simplify dialog → `run_command(Command::Simplify)` synchronously on the UI thread (`lib.rs:5349/5362` → `exec_simplify`); whole app blocks (no repaints/input/busy text). Async worker pattern exists (BusyKind Boolean/Import/Repair/DeepRepair + generation guard + D5 busy text) — Simplify never routed through it. Hollow/Cut/Emboss/Lithophane share the synchronous path.
- Ruling D9 (owner): no long op on the UI thread or without feedback; async + busy text for Simplify and audited slow ops (>50k tris threshold); cancel wired if kernel-supported else honestly disabled; audit table for all dialog ops.
- Charter/STATUS written; team dispatched (engineer audit+fix, UX copy, tester verification).
