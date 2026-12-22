# Wire contact/intel reaction movement helper m/y into production per-brush brains

Implement the remaining contactSince movement gap on branch `fix/contact-reaction-wiring`, cut from current main content after the contact-since PR (one tree, no worktree). Bundle `docs/research/assets/c3e6031.pretty.js`; read exact ranges and verify all claims. The previous lane ported `cohort_intel::reaction_goal` (bundle `m`, `:11849-11878`) and `lane_point` (`v`, `:11880-11892`) plus `y` (`:11893-11902`) but did not wire them because `m` has 15 call sites in 13 per-def brains while production has one central movement path. Fix that by wiring exact per-brush behavior without changing units whose bundle brain never calls `m`.

## Required work

1. Map every `m` call site and module id listed in `docs/reports/2026-12-23-contact-since.md` to its unit brush/def (read bundle def/brain blocks and module exports) and inspect surrounding state/condition in each brain: when `m(t,i,speed,memory)` is called, what `contactMemory` value, which branch/state, what happens on true vs false (does brain then Idle / other movement / centroid?).
2. Wire `cohort_intel::reaction_goal` (and `y` where its two module-1149 call sites use it) into production movement/state logic at the exact equivalent branches for those brushes. A bounded way is a per-kind/def dispatch inside `step_move`/`ai`/a new <=200 module, preserving current fallback for non-calling units; do not apply `m` globally to units whose brains never call it. Verify important distinctions: `contactAge < memory`, `time - contact_since >= reactTime`, intel fallback, velocity fallback requires state Advance and speed >= 0.3*speed, 24 px deadband, 0.85 lane projection, and false branch behavior.
3. Verify detection priority with existing target-acquire/cohort intel/state machine; keep hold-alert and contact wheel behavior intact. If a specific per-def brain call site is genuinely unbounded because production lacks that whole brain state machine, implement all bounded per-brush sites exactly, prove the remaining with exact source/bundle evidence, and preserve existing behavior there with tests; prefer full coverage where clean.
4. Update PARITY/reports accurately.

## Constraints and proof

- Keep every changed/new file <=200 lines where possible (existing over-cap files minimal edits; split logic into a new <=200 module if needed); no unrelated mod reorder; do not touch HUD report, `crops/`, Cargo/vendor, existing reports/briefs, unrelated visual/cavalry/editor files.
- Deterministic tests in <=200 modules driving production for each wired brush family/call site (contact goal after reaction, intel fallback, velocity fallback, deadband, non-calling brush unchanged, hold-alert controls); verify behavior with and without grid/cohort where relevant.
- Execute fail-on-old sequentially per behavior with byte-identical restore sha256 before/after and exact red output.
- Foreground targeted tests (`cohort`, `formation`, `hold_alert`, `ai`, `state`, `step_move`, `battle`, `determinism`) raw output (never pipe a test run through any filter), `cargo fmt --check`, `cargo clippy --all-targets` zero warnings. Do NOT run full gate/scripts/gate.sh; no background shells/commits/pushes. Golden may move if sim behavior truly changes; run determinism, re-record only dated/measured attribution/need, never relax assertions.
- New report `docs/reports/2026-12-23-contact-reaction-wiring.md` with call-site map and bundle evidence, production changes/skips, tests, fail-on-old sha256/red output, golden result, exact `wc -l`, changed files, remaining blockers, full gate left coordinator. Do not edit existing reports/briefs.

## Working rules

- Foreground shell only; never background shell; no sleeps/polls/loops.
- Use `rg` not `grep`, `fd` not `find`, `read` or `sd` not `sed`, no `python3`, never `rg -rn`, no shell `read`.
- Never pipe a test run through any filter; print raw or redirect to a file and read it.
- Do not prefix shell commands with cd into the session repository root; the shell already starts there.
- No commits, pushes, GUI/probes. Do not edit existing reports or briefs.
- DO NOT WASTE TURNS: batch independent calls, chain dependent steps, never yield between them. Finish in one turn after tests and report; no extra verification loops.
