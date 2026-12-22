# Mage cast/idle sub-state and orb flare: verify and implement bounded parity

Address the remaining Mage blockers recorded in `docs/reports/2026-12-23-mage-staff.md` on branch `fix/mage-cast-orb`, cut from current main after the stampAt PR (one tree, no worktree). Bundle source `docs/research/assets/c3e6031.pretty.js`; verify exact lines yourself with `read` ranges; flag factual errors in prior reports/brief.

## Bundle behavior to verify

- Mage AI/cast sub-state: bundle cases around `:14079-14096` (idle flourish `subState = j`, timer `0.9*rng.range(0.6,1.4)`), `:19140`, `:19481-19488` (`W`: `subState = n+1`, `timer = time + z[n]`, `lastVictim`, `aimX`, goals cleared; `z = [0.35, 0.55, 0.6]`), cast completion/firing timing, and `:24092-24093` (`St = clamp01(1 - (timer - now)/0.5)` -> `v_pose.w`). Verify what `n` selects/what action fires at timer expiry, which source (spellReady / attack state) gates casts, and how the Mage's projectile is spawned/aimed; inspect production `src/sim/attack_fire.rs`, `attack.rs`, `step.rs`, `projectile_def.rs`, Mage defs, `stance`/sub_state/timer and tests.
- Orb flare/colour: shader shape-21 branch after shaft/orb geometry (`:22213`), `flare = max(raise, pose.y)` star/extra ink, orb tint from incoming spell/`more.w`; verify exact formulas/colours/timing and whether production has the incoming spell variant/`more.w` equivalent. If bounded, publish needed render channel(s) and draw exact flare/tint; if not representable, prove exact blocker with source/bundle evidence and keep a clear PARITY note.

## Required work (implement bounded exact behavior; report unbounded pieces precisely)

1. Inspect production Mage behavior against the bundle cast/idle state machine. If the cast sub-state (`sub_state`/`timer`/`aimX`/`lastVictim`/release) is bounded and cleanly fits production attack/projectile flow without broad AI refactor or golden breakage, port it exactly with deterministic tests proving `raise` can become nonzero in live simulation and the cast releases at the exact bundle time. If it is genuinely unbounded or would destabilize unrelated systems, stop and document exact evidence/blocker instead of inventing state; do not add dead state.
2. Port the orb flare star/colour exact branch if bounded (new <=200 module allowed); tests at rest, during attack (`pose.y`), with raise, and per spell variant/tint; neutral unchanged. If tint channel unavailable, document exact evidence.
3. Update PARITY and doc comments to match reality.

## Constraints and proof

- Keep every changed/new file <=200 lines where possible (existing over-cap files minimal edits); no unrelated mod reorder; do not touch HUD report, `crops/`, Cargo/vendor, existing reports/briefs, unrelated formation/cavalry/editor files.
- New deterministic tests in <=200 modules driving production for each implemented behavior; fail-on-old sequentially with byte-identical restore sha256 before/after and exact red output.
- Foreground targeted tests (`mage_staff`, `snapshot_raise`, `attack_fire`, `attack`, `projectile`, `visuals::tests::layers`, `battle::field`, `determinism`) raw output (never pipe a test run through any filter), `cargo fmt --check`, `cargo clippy --all-targets` zero warnings. Do NOT run full gate/scripts/gate.sh; no background shells/commits/pushes. Golden may move only if sim behavior truly changes; run determinism, re-record only dated/measured need, never relax assertions.
- New report `docs/reports/2026-12-23-mage-cast-orb.md` with bundle lines, production changes/skips with exact evidence, tests, fail-on-old sha256/red output, golden result, exact `wc -l`, changed files, remaining blockers, full gate left coordinator. Do not edit existing reports/briefs.

## Working rules

- Foreground shell only; never background shell; no sleeps/polls/loops.
- Use `rg` not `grep`, `fd` not `find`, `read` or `sd` not `sed`, no `python3`.
- Never pipe a test run through any filter; print raw or redirect to a file and read it.
- Do not prefix shell commands with cd into the session repository root; the shell already starts there.
- No commits, pushes, GUI/probes. Do not edit existing reports or briefs.
- DO NOT WASTE TURNS: batch independent calls, chain dependent steps, never yield between them. Finish in one turn after tests and report; no extra verification loops.
