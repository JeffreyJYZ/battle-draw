# Port remaining Jt unit rotation terms (look spring, stun tilt, spin, slipTilt, Bt, jolt, cough)

Implement the remaining recorded `Jt` rotation terms on branch `fix/jt-remaining`, cut from current main content after the snake-mood-marks PR (one tree, no worktree). Bundle `docs/research/assets/c3e6031.pretty.js`; read exact ranges yourself: full `Jt` computation `:26154-26204`, look spring `:26006-26028`, slip tilt springs `:26070-26104` and `:26185-26199`, pose record `:26245-26253`, vertex rotation `:22207`, cough/plague helper `:25985` / `:26201-26204`. Flag factual errors in reports/brief.

## Terms to verify and port (bounded exact; record any genuinely unbounded with evidence)

1. **Look spring and facing sign `wt`** (`:26006-26028`): port the per-unit look angle spring (stiffness 260, damping 26, facing/movement target, mirror/sign `wt`, ±1.1 aim clamp where applicable) in the cleanest production location (render-side state store if needed to avoid changing sim golden, or bounded sim `Anim` state if bundle-consistent). Needed for `wt` in gait lean, stun velocity tilt, slipTilt, cough tilt, and `Bt`.
2. **Base gait lean** (`:26154-26158`): `(sin(Kt)*(0.07+0.09*Xt)*Wt + min(0.12,0.05*Wt) + 0.08*Xt)*wt` using verified published walk phase/stride/`Wt` (verify `Wt` meaning, likely stride or state factor) and `wt`.
3. **Stun velocity tilt** (`:26171-26172`): `if (B[i] > 0) Jt += clamp(vx[i]*wt/300, -0.45, 0.45)*wt` with production stun>0 and velocity.
4. **Throw spin** (`:26174`): `Mt > 0 && Jt += spin*(V - thrownAt)`; inspect production toss/thrown state (`src/sim/toss.rs`, `Unit` fields, `Mt` condition) and add exact fields/state bounded if missing.
5. **Slip tilt and `Bt`** (`:26175-26176`, `:26070-26104`): port the renderer springs and Rat/Ant/Piranha look tilt formula (`Bt`) if bounded.
6. **Hit jolt** (`:26178-26199`): port exact hit impulse/spring integration (`joltV/jolt`, `squashV/squashA`, `swayV/sway`, hitDx/hitPow, stiffness/damping constants 260/13, 320/12, 90/6, dt) if production can carry the bounded renderer state; verify `hit_at`/`hitPow`/`hitDx` sources in production (`damage.rs`, `Unit`).
7. **Cough tilt** (`:26201-26204`): port exact condition (`coughAt > 0`, helper `Ie`, curve) using production `cough_at`/time and verify `ut`/plague-source predicate.
8. **AntHill zero** already unreachable in unit path; verify and record if needed.

Design a bounded renderer-side state layer (per-unit springs) only if needed; keep snapshot/sim changes minimal, avoid golden churn where render-only state is possible, and make deterministic tests. Update PARITY/report.

## Constraints and proof

- Keep every changed/new file <=200 lines where possible (existing over-cap files minimal edits); no unrelated mod reorder; do not touch HUD report, `crops/`, Cargo/vendor, existing reports/briefs, unrelated formation/cavalry/editor files.
- Deterministic tests in <=200 modules driving production for each term (spring response/target, formulas at sample values, turn geometry, zero controls); fail-on-old sequentially with byte-identical restore sha256 before/after and exact red output.
- Foreground targeted tests (`visuals::tests::layers`, `daze`, `draw`, `battle::field`, `motion`, `snapshot`, `battle`, `determinism`) raw output (never pipe a test run through any filter), `cargo fmt --check`, `cargo clippy --all-targets` zero warnings. Do NOT run full gate/scripts/gate.sh; no background shells/commits/pushes. Golden may move only if sim state truly changes; run determinism, re-record only dated/measured attribution/need, never relax assertions.
- New report `docs/reports/2026-12-23-jt-remaining.md` with bundle lines, production changes/skips with exact evidence, tests, fail-on-old sha256/red output, golden result, exact `wc -l`, changed files, remaining blockers, full gate left coordinator. Do not edit existing reports/briefs.

## Working rules

- Foreground shell only; never background shell; no sleeps/polls/loops.
- Use `rg` not `grep`, `fd` not `find`, `read` or `sd` not `sed`, no `python3`, never `rg -rn`, no shell `read`.
- Never pipe a test run through any filter; print raw or redirect to a file and read it.
- Do not prefix shell commands with cd into the session repository root; the shell already starts there.
- No commits, pushes, GUI/probes. Do not edit existing reports or briefs.
- DO NOT WASTE TURNS: batch independent calls, chain dependent steps, never yield between them. Finish in one turn after tests and report; no extra verification loops.
