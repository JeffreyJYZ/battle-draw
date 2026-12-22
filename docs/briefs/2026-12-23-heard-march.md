# Port heard-march audio beds and Roman footstep skip

Implement the heard-march gap on branch `fix/heard-march`, cut from current `origin/main` after the daze-wobble PR (one tree, no worktree). Verify exact bundle lines yourself with `read` ranges on `docs/research/assets/c3e6031.pretty.js`: sound names `:7341`/`:7348` (`amb-march`, `amb-march-crowd`), thresholds/count `:8613-8640`, Roman footstep skip `:8415-8424`, and the `bed(...)` helper/looping semantics (search around `:8200-8400`). Flag factual errors in prior reports/brief.

## Bundle behavior to verify and port

- Count `A` of alive Roman units whose cohort (`group >= 0`) is `marching == 1` and `charging == 0` (`:8613-8627`).
- `marchHeard = A >= 4 && amb-march buffer exists` (`:8628-8639`); `amb-march` bed active at `A >= 4`, `amb-march-crowd` at `A >= 11`, both silent when some mute flag `t` applies (verify `t` semantics). Verify bed fade/gain behavior in bundle helper and map to production audio's held-bed machinery (`src/audio/mixer/bed.rs`, `src/audio/synth.rs`, `src/audio/presets.rs`, `src/audio/voices.rs` or `sim/voices.rs`).
- While `marchHeard`, a Roman (`type === Roman`), in a marching cohort and not charging skips its footstep request (`:8417-8424`). Verify where production `src/sim/step_sound.rs` emits footsteps and port exact condition. Confirm whether `marchHeard` should be exposed on World or sim/voices for audio and step_sound; avoid unnecessary sim state that changes determinism.
- Since original audio assets are unavailable, synthesize looping beds for the two names following the existing repo audio synthesis/bed policy (like the flame loop); document as the same audio-synthesis divergence as other voices. Ensure exact thresholds, count, footstep skip and bed on/off semantics.

## Required work

1. Add the two ambience voices/presets/loops (or reuse existing ambience synth if bounded) and bed slots for global looped beds separate from owner-held flame beds if needed; exact fade-in/out/loop semantics per bundle helper and production bed conventions. Keep mixer slot cap/behavior verified.
2. Compute Roman marching count from World; implement `march_heard`/bed requests in production audio update path; step_sound skips the Roman footstep under exact conditions; tests prove count thresholds 3/4/10/11, charging exclusion, marching false, non-Roman ignored, and footstep skip on/off.
3. Update PARITY/remaining-gap records that list heard-march as unported, and docs comments.

## Constraints and proof

- Keep every changed/new file <=200 lines where possible (existing over-cap files minimal edits; add new <=200 modules if needed); no unrelated mod reorder; do not touch HUD report, `crops/`, Cargo/vendor, existing reports/briefs, unrelated formation/cavalry/editor/visual files.
- Deterministic tests in <=200 modules driving production for count/step_sound/bed requests; audio mixer test for loops starting/stopping at thresholds and rendering non-silent; fail-on-old sequentially for each behavior change with byte-identical restore sha256 before/after and exact red output.
- Foreground targeted tests (`step_sound`, `voices`, `audio`, `roman_march`, `formation`, `battle`, `determinism` as relevant) raw output (never pipe a test run through any filter), `cargo fmt --check`, `cargo clippy --all-targets` zero warnings. Do NOT run full gate/scripts/gate.sh; no background shells/commits/pushes. Golden may move only if sim behavior truly changes; run determinism, re-record only dated/measured need, never relax assertions.
- New report `docs/reports/2026-12-23-heard-march.md` with bundle lines, production changes/skips with exact evidence, tests, fail-on-old sha256/red output, golden result, exact `wc -l`, changed files, remaining blockers, full gate left coordinator. Do not edit existing reports/briefs.

## Working rules

- Foreground shell only; never background shell; no sleeps/polls/loops.
- Use `rg` not `grep`, `fd` not `find`, `read` or `sd` not `sed`, no `python3`, never `rg -rn`, no shell `read`.
- Never pipe a test run through any filter; print raw or redirect to a file and read it.
- Do not prefix shell commands with cd into the session repository root; the shell already starts there.
- No commits, pushes, GUI/probes. Do not edit existing reports or briefs.
- DO NOT WASTE TURNS: batch independent calls, chain dependent steps, never yield between them. Finish in one turn after tests and report; no extra verification loops.
