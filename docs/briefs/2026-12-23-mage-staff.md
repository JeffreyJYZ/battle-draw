# Exact Mage staff pose: raise channel and pivot/two-turn transform

Implement the remaining Mage staff gap on branch `fix/mage-staff`, cut from current main content after the daze PR (one tree, no worktree). Read `docs/reports/2026-12-23-visual-gaps.md` item 3 and verify exact bundle lines yourself with `read` ranges on `docs/research/assets/c3e6031.pretty.js`: shader shape 21 weapon branch (`:22213`), all `v_pose.w`/signature/raise writers in the sim (`:26006-26296` and `u.stance`/attack paths), and the extracted Mage staff geometry note in `assets/data/unit-geometry.json`. Flag factual errors in prior reports/brief.

## Bundle behavior to verify and port

- Bundle Mage staff branch is reported as `rot(g - HAND - vec2(0.25, 0.0), -1.45 + 0.4 * raise - pose.y * 0.3)` with `raise = pose.w` and no `held.x` lean. Verify exact formula, branch condition (shape 21 / Mage only), whether extracted geometry is at rest already rotated `-1.45` about `HAND + (0.25, 0)` (so the live delta may be `0.4*raise - 0.3*attack`, not reapplying `-1.45`), and exact `raise`/signature channel source and range in the bundle.
- Publish the exact raise/signature channel for Mage in `SnapMotion`/`Motion` if it is not already available (verify whether existing production field `giant_windup` generalizes or a new generic `raise`/signature field is needed; do not invent value; if the sim already computes stance/raise derive it exactly). Keep defaults 0 so all other units and neutral Mage rest render unchanged.
- Implement exact Mage staff transform in production `visuals` (`motion_part.rs`, `layer_rules.rs`, `frame.rs`, `draw.rs` or a new <=200 module): handle the shader's pivot `HAND + (0.25, 0)` and two-part transform (if current `Part` only supports one turn, add the bounded capability or special-case Mage staff cleanly without breaking other weapons/hats/limbs). Suppress the wrong `weapon_lean` about `HAND` for this branch as bundle does.
- Update PARITY/visual-gaps records that list Mage staff as blocked; doc comments accurate.

## Constraints and proof

- Keep every changed/new file <=200 lines where possible (existing over-cap files minimal edits); no unrelated mod reorder; do not touch HUD report, `crops/`, Cargo/vendor, existing reports/briefs, unrelated formation/cavalry/editor files.
- Deterministic tests in <=200 modules driving production: Mage staff at rest unchanged; raise and attack values rotate about `HAND + (0.25,0)` by exact bundle angle/sign at sample values; other weapons (rifle/katana/lance/spear/bow) unchanged controls; snapshot publishes exact raise; neutral controls unchanged.
- Execute fail-on-old sequentially for each behavior change with byte-identical restore sha256 before/after and exact red output.
- Foreground targeted tests (`visuals::tests::layers`, `layers`, `motion`, `attack_pose`, `battle::field`, `snapshot`, `determinism`) raw output (never pipe a test run through any filter), `cargo fmt --check`, `cargo clippy --all-targets` zero warnings. Do NOT run full gate/scripts/gate.sh; no background shells/commits/pushes. Golden unchanged expected (render-only); verify determinism, never relax assertions.
- New report `docs/reports/2026-12-23-mage-staff.md` with bundle lines, production changes, tests, fail-on-old sha256/red output, golden result, exact `wc -l`, changed files, remaining blockers (if any) with evidence, full gate left coordinator. Do not edit existing reports/briefs.

## Working rules

- Foreground shell only; never background shell; no sleeps/polls/loops.
- Use `rg` not `grep`, `fd` not `find`, `read` or `sd` not `sed`, no `python3`.
- Never pipe a test run through any filter; print raw or redirect to a file and read it.
- Do not prefix shell commands with cd into the session repository root; the shell already starts there.
- No commits, pushes, GUI/probes. Do not edit existing reports or briefs.
- DO NOT WASTE TURNS: batch independent calls, chain dependent steps, never yield between them. Finish in one turn after tests and report; no extra verification loops.
