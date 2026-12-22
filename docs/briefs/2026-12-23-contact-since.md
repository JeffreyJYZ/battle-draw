# Port contactSince and bundle group-contact reactions

Implement the recorded `contactSince`/group-contact reaction gap on branch `fix/contact-since`, cut from current main content after the heard-march PR (one tree, no worktree). Verify exact bundle lines yourself with `read` ranges on `docs/research/assets/c3e6031.pretty.js`; flag factual errors in prior reports/brief.

## Bundle behavior to verify and port

- `reportContact` (`:2850-2862`): verify the `contactAge > 2 && (contactSince = time)` write (`:2851`), nearest-point fresh-age guard, `contactX/Y` and age reset; inspect cohort array init around `:2810-2830` to verify `contactSince` (the earlier report's `:2822` may be `contactAge`, not `contactSince`).
- `contactSince` readers:
  - movement helper `m` (`:11849-11878`) and its projection helper `v` (`:11880-11892`) / `y` (`:11893-11902`): uses `contactAge < memory`, `hasIntel`, `time - contactSince >= reactTime`, `time - intelSince >= reactTime`, target-distance/velocity fallback, sets `goalX/Y` and `Advance` toward contact/intel point clamped to group lane. Find every bundle call site of this exported helper and map each to production `ai.rs`/`step_move.rs`/`state.rs` paths.
  - holds-ground Alert reaction (`:12918-12936`): if `group >= 0`, `contactAge < contactMemory`, `time - contactSince >= reactTime`, set state `Alert` and face the stored contact point, then return; production `state`/`ai`/`step_move` currently uses generic target-based Alert; verify exact match/gap and port bounded exact behavior.
- Verify bundle constants/semantics `contactMemory` (per-def or group level) and `reactTime`; find production equivalents or add bounded fields/def data if absent (do not invent; verify defaults/extracted data).
- If any consumer requires broad AI rewrite that would change unrelated units, implement the bounded exact pieces first (Cohort `contact_since`/`intel_since` timestamp updates, readers matching production paths) with tests, and report the rest with exact evidence; prefer full exact port where clean and golden-tested.

## Production wiring

- Add `contact_since` (and `intel_since` if needed by the verified consumers) to `Cohort`/world state; update `formation_sync::report_contact` to take time (use `w.time` or exact clock) and set the timestamp under the bundle condition; update intel timestamp at its writer if ported; preserve existing contact/charge/wheel behavior.
- Implement the contact/intel movement and holds-ground Alert consumers in the appropriate production modules (`ai.rs`, `step.rs`, `step_move.rs`, `state.rs`, new <=200 module if needed) with exact bundle rates/conditions/priority relative to existing state machine and gates.
- Update PARITY/remaining-gap docs accurately.

## Constraints and proof

- Keep every changed/new file <=200 lines where possible (existing over-cap files minimal edits); no unrelated mod reorder; do not touch HUD report, `crops/`, Cargo/vendor, existing reports/briefs, unrelated visual/cavalry/editor files.
- Deterministic tests in <=200 modules driving production: contact_since sets only when age >2, stays otherwise; movement helper advances toward contact/intel only after reaction time and memory age, falls back to velocity when stale/no intel; holds-ground unit Alerts/faces contact point under exact conditions; controls for non-holds/non-drilled/unaffected units; golden result.
- Execute fail-on-old sequentially per behavior with byte-identical restore sha256 before/after and exact red output.
- Foreground targeted tests (`formation`, `flock`, `ai`, `state`, `step_move`, `battle`, `determinism`) raw output (never pipe a test run through any filter), `cargo fmt --check`, `cargo clippy --all-targets` zero warnings. Do NOT run full gate/scripts/gate.sh; no background shells/commits/pushes. Golden may move only if sim behavior truly changes; run determinism, re-record only dated/measured need, never relax assertions.
- New report `docs/reports/2026-12-23-contact-since.md` with bundle lines, production changes/skips with exact evidence, tests, fail-on-old sha256/red output, golden result, exact `wc -l`, changed files, remaining blockers, full gate left coordinator. Do not edit existing reports/briefs.

## Working rules

- Foreground shell only; never background shell; no sleeps/polls/loops.
- Use `rg` not `grep`, `fd` not `find`, `read` or `sd` not `sed`, no `python3`, never `rg -rn`, no shell `read`.
- Never pipe a test run through any filter; print raw or redirect to a file and read it.
- Do not prefix shell commands with cd into the session repository root; the shell already starts there.
- No commits, pushes, GUI/probes. Do not edit existing reports or briefs.
- DO NOT WASTE TURNS: batch independent calls, chain dependent steps, never yield between them. Finish in one turn after tests and report; no extra verification loops.
