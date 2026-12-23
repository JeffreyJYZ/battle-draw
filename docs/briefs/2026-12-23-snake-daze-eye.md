# Port Snake daze eye branch

Implement the reachable Snake daze eye behavior on branch `fix/snake-daze-eye`, cut from current main content after sync-order followups (one tree, no worktree). Verify exact bundle lines yourself with `read` ranges on `docs/research/assets/c3e6031.pretty.js`: Snake shader eye branch around `:22213` (`v_pose.z > 0.5` shut line, `dazed = v_pose.w` spinning rings branch), `SNAKE_EYE_AT`/`SNAKE_EYE`/`SNAKE_HEAD_*` constants, pose `St`/signature defaults (`:24056` and the per-brush branches) and `SnapMotion`/`Motion` daze channel. Flag factual errors in prior reports/brief.

## Bundle facts to verify

- `float dazed = v_pose.w;` is the signature channel. Verify whether any Snake branch ever sets `St`/`v_pose.w` nonzero (`:24056` init and per-brush branches); if St stays 0 for Snake, the `dazed > 0.2` ring branch is unreachable in the bundle and only the daze > 0.5 shut-line branch is reachable. Do not invent a ring branch unless bundle proves reachable.
- Shut line exact geometry/color/width: `if (v_pose.z > 0.5) paint(hd, sdSegment(e, vec2(-0.22,0.02), vec2(0.22,0.02)) - 0.05, INK, aq)` where `e = pu - SNAKE_EYE_AT`; derive exact coordinates in production drawn snake layer space from geometry constants/extracted data (`assets/data/unit-geometry.json` Snake layers `eye.disc`, `eye.pupil`, `eye.glint`; shader head frame `pu`/`SNAKE_EYE_AT`). Verify mapping with extracted eye layer centres (reported disc x -1.280 vs SNAKE_EYE_AT x 0.22) rather than guessing.

## Required work

- When `Motion.daze > 0.5` for Snake, suppress/replace its normal eye layers (`eye.disc`, `eye.pupil`, `eye.glint` or equivalent) and draw the exact closed ink segment at the verified coordinates/thickness/colour matching the bundle, keeping rest/calm/other brushes byte-identical. Add bounded hook in `layer_rules`/`draw`/new <=200 module as appropriate.
- Add tests in <=200 module driving production draw/shapes: dazed Snake draws shut segment and no open eye disc/pupil/glint; calm/≤0.5 unchanged byte-identical; other brushes unchanged; exact expected endpoints/ink width/color from bundle; controls.
- Execute fail-on-old sequentially with byte-identical restore sha256 before/after and exact red output.
- Update PARITY/remaining-gap records accurately.

## Constraints and proof

- Keep every changed/new file <=200 lines where possible (existing over-cap files minimal edits); no unrelated mod reorder; do not touch HUD report, `crops/`, Cargo/vendor, existing reports/briefs, unrelated formation/cavalry/editor files.
- Foreground targeted tests (`visuals::tests::layers`, `daze`, `draw`, `battle::field`, `determinism`) raw output (never pipe a test run through any filter), `cargo fmt --check`, `cargo clippy --all-targets` zero warnings. Do NOT run full gate/scripts/gate.sh; no background shells/commits/pushes. Golden unchanged expected; verify determinism, never relax assertions.
- New report `docs/reports/2026-12-23-snake-daze-eye.md` with bundle lines, production changes/skips with exact evidence, tests, fail-on-old sha256/red output, golden result, exact `wc -l`, changed files, remaining blockers, full gate left coordinator. Do not edit existing reports/briefs.

## Working rules

- Foreground shell only; never background shell; no sleeps/polls/loops.
- Use `rg` not `grep`, `fd` not `find`, `read` or `sd` not `sed`, no `python3`, never `rg -rn`, no shell `read`.
- Never pipe a test run through any filter; print raw or redirect to a file and read it.
- Do not prefix shell commands with cd into the session repository root; the shell already starts there.
- No commits, pushes, GUI/probes. Do not edit existing reports or briefs.
- DO NOT WASTE TURNS: batch independent calls, chain dependent steps, never yield between them. Finish in one turn after tests and report; no extra verification loops.
