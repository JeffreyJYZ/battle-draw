# Cavalry Engage exactness: stop-at-contact steering and melee RNG/recoil

Fix the remaining recorded Cavalry Engage approximations on branch `fix/cavalry-engage-exact`, cut from current main content after the Roman marching PR (one tree, no worktree). Verify exact bundle lines yourself with `read` ranges on `docs/research/assets/c3e6031.pretty.js`: Cavalry brain `15664-15769` (especially wet Engage `15729-15743`, hold/subState `15701-15720`), melee helper `X` `15888-15900`, movement helper `h.c` and vehicle/steering behavior. Flag factual errors in prior reports/brief.

## Required fixes (bounded exact parity)

1. **Wet Engage stop-at-contact steering**: currently `src/sim/step_move.rs` walks a wet Cavalry toward its target every tick even when within melee reach. Bundle wet Engage at `:15733-15742`: if `d > radius[i] + radius[n] + 8` it walks at `walkSpeed`; else it does **not** call the movement helper (goal stays 0) and only runs `cooldown <= 0 && X(...)`. Stop steering/closing once `d <= radii + 8` (match exact no-goal/brake behavior; avoid pushing into the target while still letting melee land), keeping dry Charge/Advance/Flee and non-Cavalry paths unchanged. Test both position/velocity at contact and successful melee blow.
2. **Melee cooldown and recoil RNG**: `cavalry::melee` currently sets a fixed `attack_cooldown_s.unwrap_or(1.0)`. Bundle `X` `:15896-15899` sets `cooldown = 1 * rng.range(0.8, 1.25)`, then `rng.next() < 0.5` sets `subState = 2` and `timer = time + 1 * rng.range(0.8, 1.25)`, in that exact order (plus `attack = 1`). Port exact RNG draws/order/values for Cavalry X, and port the `subState == 2` behavior/movement (bundle hold branch `:15706-15711`, away-from-target goal at `runSpeed` or verify exact goal/steering; `charge_goal` currently approximates this) if bounded and verified; otherwise report exact blocker with evidence. Keep stun/hold/cooldown gates and melee/trample dispatch exact.
3. Update PARITY section 9 wording to match what is now ported and what remains; do not leave stale approximation claims.

## Constraints and proof

- Files: `src/sim/cavalry.rs`, `src/sim/step_move.rs`, `src/sim/step.rs` only if required, cavalry test modules; keep every changed/new file <=200 lines where possible (step_move is pre-existing over-cap, minimal edits), no unrelated reorder; do not touch HUD report, crops, Cargo/vendor, existing reports/briefs, formation/animation/editor files.
- New deterministic tests in <=200 module: wet Engage does not move closer/steer inside `r+r+8` while cooldown runs and still deals the single blow; cooldown is in `[0.8, 1.25]` and consumes exact RNG sequence; the 50% recoil sets `sub_state=2` with timer in `[0.8,1.25]` relative to time and its movement behavior matches bundle; dry Charge/Boar controls unchanged. Tests drive production functions.
- Execute fail-on-old sequentially per behavior with byte-identical restore sha256 before/after; capture exact red output.
- Foreground targeted tests (`cavalry`, `trample`, `attack`, `state`, `step_move`, `determinism`) raw output (never pipe a test run through any filter), `cargo fmt --check`, `cargo clippy --all-targets` zero warnings. Do NOT run full gate/scripts/gate.sh; no background shells/commits/pushes. Golden may move only if sim behavior truly changes; run determinism, re-record only dated/measured need, never relax assertions.
- New report `docs/reports/2026-12-23-cavalry-engage-exact.md` with bundle lines, production changes/skips, tests, fail-on-old sha256/red output, golden result, exact `wc -l`, changed files, full gate left coordinator. Do not edit existing reports/briefs.

## Working rules

- Foreground shell only; never background shell; no sleeps/polls/loops.
- Use `rg` not `grep`, `fd` not `find`, `read` or `sd` not `sed`, no `python3`.
- Never pipe a test run through any filter; print raw or redirect to a file and read it.
- Do not prefix shell commands with cd into the session repository root; the shell already starts there.
- No commits, pushes, GUI/probes. Do not edit existing reports or briefs.
- DO NOT WASTE TURNS: batch independent calls, chain dependent steps, never yield between them. Finish in one turn after tests and report; no extra verification loops.
