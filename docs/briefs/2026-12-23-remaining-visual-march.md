# Remaining reachable visual and march gaps: bounded fixes or exact verification

Audit and resolve the remaining reachable gaps on branch `fix/remaining-visual-march`, cut from current main after the Mage orb/cast PR (one tree, no worktree). Bundle source `docs/research/assets/c3e6031.pretty.js`; read exact ranges yourself with `read`; verify prior reports before trusting them. Implement bounded exact ports with tests; prove unbounded blockers with exact file:line evidence and keep PARITY truthful. Flag factual errors.

## Items (verify and implement bounded exact pieces; report the rest with evidence)

1. **Daze unit-rotation wobble**: bundle `:26170` adds `0.18 * sin(9 * V + i) * Qt` to `Jt`, written to unit draw angle `Y[he + 2]` (`:26249`); inspect `:26170-26172` (stun velocity tilt, V/time meaning, rotation pivot in shader). Production `Frame`/`Motion` currently have no rotation channel. If adding an exact rotation transform for daze wobble (and bounded companion terms) is clean and testable in `src/visuals/frame.rs`/draw path, implement with geometry tests; otherwise report exact blocker and keep note. Do not destabilize existing shear/squash/mirror transforms.
2. **Beast-specific daze eye branches**: inspect shader daze branch for beasts (Snake `if (v_pose.z > 0.5)` shut line vs spinning rings; any other beast daze specifics). If bounded and representable with existing layer tags/overlay geometry, port exact with tests; otherwise prove exact blocker and record.
3. **Ape lying mood offset**: bundle `at = mix(0.25, 1.15, lying)`, `lying = v_spring.y` (`:22213`). Verify exact spring-y source in bundle and whether production `Motion`/sim has any lying/vertical spring state. If available and bounded, publish/use exact offset with test; otherwise prove absence and record.
4. **Heard-march audio / footstep skip**: bundle `amb-march`/`amb-march-crowd` (`:7341`, `:7348`), `marchHeard` count/thresholds (`:8628-8639`), Roman footstep skip (`:8417-8424`). Inspect production `src/audio/` synthesis/presets and `src/sim/step_sound.rs`; if bounded exact synthesized voices/state can be added without changing sim determinism, implement with tests; if the audio buffers/voices are out of scope, confirm exact evidence and keep record.
5. **`contactSince` group-contact reactions**: bundle `contactSince` (`:2851`) read by movement helper `:11849-11878` (used `:12937`) and holds-ground Alert reaction `:12918-12936`. Inspect production `ai::tick_reaction`, `step_move`/state movement; if a bounded exact port of the contact-point movement/alert reaction exists without broad AI rewrite, implement with tests; otherwise confirm exact blocker/evidence.
6. Sweep PARITY section 7/9 and recent reports for any stale/untrue remaining-gap records after items 1-5 and recent daze/Mage/stampAt fixes; correct with evidence. Do not invent unportable features.

## Constraints and proof

- Keep every changed/new file <=200 lines where possible (existing over-cap files minimal edits); no unrelated mod reorder; do not touch HUD report, `crops/`, Cargo/vendor, existing reports/briefs, unrelated formation/cavalry/editor files.
- New deterministic tests in <=200 modules driving production for implemented behavior; fail-on-old sequentially with byte-identical restore sha256 before/after and exact red output. For pure verification items quote exact source/bundle evidence.
- Foreground targeted tests (`visuals::tests::layers`, `battle::field`, `anim`, `roman_march`, `step_sound`, `ai`, `step_move`, `battle`, `determinism` as relevant) raw output (never pipe a test run through any filter), `cargo fmt --check`, `cargo clippy --all-targets` zero warnings. Do NOT run full gate/scripts/gate.sh; no background shells/commits/pushes. Golden may move only if sim behavior truly changes; run determinism, re-record only dated/measured need, never relax assertions.
- New report `docs/reports/2026-12-23-remaining-visual-march.md` with per-item bundle lines, status/change, tests, fail-on-old sha256/red output, golden result, exact `wc -l`, changed files, remaining blockers, full gate left coordinator. Do not edit existing reports/briefs.

## Working rules

- Foreground shell only; never background shell; no sleeps/polls/loops.
- Use `rg` not `grep`, `fd` not `find`, `read` or `sd` not `sed`, no `python3`; never `rg -rn` (that is replace).
- Never pipe a test run through any filter; print raw or redirect to a file and read it.
- Do not prefix shell commands with cd into the session repository root; the shell already starts there.
- No commits, pushes, GUI/probes. Do not edit existing reports or briefs.
- DO NOT WASTE TURNS: batch independent calls, chain dependent steps, never yield between them. Finish in one turn after tests and report; no extra verification loops.
