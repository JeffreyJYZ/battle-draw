# Unit animation Slice C: mood marks and face transforms (current main content)

Implement the mood/face overlay slice from `docs/reports/2026-12-22-unit-animation-channel-recipe.md` (Slice C) and `docs/reports/2026-12-22-unit-animation-fidelity-audit.md` on branch `fix/anim-face`, cut from the slice B branch/main which already contains Slice A (stride/limp), Slice B (attack/aim), Roman formation, drag-jitter, Rune upgrade and Cavalry fixes. One tree, no worktree. User says characters look wrong compared to the real game. Do not touch HUD report, `crops/`, Cargo/vendor, existing reports/briefs.

## Verify exact bundle and production first

- Read bundle `docs/research/assets/c3e6031.pretty.js` via `read` line ranges (`c3:22213` shader `moodMarks`, `beanFace` brows/squint/pupil pinprick/fear/scared, daze; sim channels around `:26178-26300`). Confirm exact formulas/colors/timing/coordinates/layering, which fields exist in `SnapMotion`/`Motion` (`mood`, `angry`, `scared`? `time`), and whether `mood` sign convention matches bundle (frightened >0, angry <0). Inspect production `src/visuals/{draw,motion,motion_part,frame,layer_rules,walk}.rs`, `battle/field.rs`, `snapshot_motion.rs`, `snapshot_rebuild.rs`, geometry tags `eye.brow`/`eye.pupil`/`eye`, and the Slice A/B changes already landed. Flag factual errors in recipe/reports.
- Determine exact minimal implementation: draw moodMarks overlay (sweat drop, anger mark, dazed stars only if daze state exists; report if daze sim-absent) after body in `draw.rs` using existing `Motion.time`; brows tilt/segment and pupil pinprick only where exact geometry/tag supports it; do not invent missing fields. If a channel is unpublished/dazed absent, report plainly rather than inventing.

## Required production change

- New <=200 module for mood marks/overlay or helpers; wire into draw/field with exact bundle math. Keep all other visuals unchanged; do not touch Slice A stride/limp behavior or Slice B attack/aim transforms beyond strictly needed shared fields; keep every changed/new file <=200 lines; no unrelated mod reorder; do not touch Cargo/vendor, existing reports/briefs, HUD report, crops.
- Draw-only changes should not move sim determinism; run foreground `cargo test --lib determinism`; state unchanged or re-record only dated/measured if snapshot fields added; fix real tests honestly. No full gate/background/commits/pushes.

## Proof

- Deterministic tests in <=200 module: mood>0.5 draws sweat mark geometry vs neutral identical unit; mood<-0.5 draws anger mark; daze stars only if channel exists; brow/pupil geometry matches bundle formulas for angry/scared/aim; neutral controls unchanged. Execute fail-on-old: temporarily disable overlay/transform, run targeted test red exact output, restore production byte-identically sha256 before/after. Report exact evidence.
- Foreground targeted tests (`draw`, `layers`, `field`, `motion`, `determinism`) + `cargo fmt --check`.
- New report `docs/reports/2026-12-22-unit-animation-face-fix-main.md` with bundle lines, production summary, tests, fail-on-old, golden result, exact `wc -l`, changed files, factual errors flagged, full gate left coordinator. PARITY wording only if needed (keep counts accurate).

## Working rules

- Foreground shell only; never background shell; no sleeps/polls/loops.
- Use `rg` not `grep`, `fd` not `find`, `read` or `sd` not `sed`, no `python3`.
- Never pipe a test run through head/tail/rg/any filter; print test output raw or redirect to a file and read it.
- Do not prefix shell commands with cd into the session repository root; the shell already starts there.
- No commits, pushes, GUI/probes. Do not edit existing reports or briefs.
- DO NOT WASTE TURNS: batch independent calls, chain dependent steps, never yield between them. Finish in one turn after tests and report; no extra verification loops.
