# Remaining unit visual/animation bundle gaps: verify and implement bounded parity

Address the remaining recorded visual/animation approximations on branch `fix/visual-gaps`, cut from current main content after the Cavalry Engage exactness PR (one tree, no worktree). Read `docs/reports/2026-12-22-unit-animation-*.md`, `2026-12-22-visual-overlays-fix.md`, and the bundle shader/sim with `read` line ranges on `docs/research/assets/c3e6031.pretty.js` (shader `:22213`, pose writer `:26006-26296`, v_pose packing `:26287-26296`, etc.). Verify every claim yourself; do not trust stale reports.

## Items to verify and implement if bounded (exact bundle parity)

1. **Per-call `squint` constant**: bundle `beanFace` uses `squint` (default 0, Cavalry rider 0.15, masked Ninja 0.3 per prior report; verify all callers). Production `mood_marks::face_part` currently uses 0 for every brush. If exact per-brush values are available and the layer/draw path can select by brush without hacks, implement exact `squint` and add tests (default beans unchanged; the two affected shapes match formula). If not representable, prove why with file:line.
2. **Beast `moodMarks` `at` offsets**: bundle calls `moodMarks(acc, g, at, ...)` with per-brush head offsets (prior report: Boar `(0.3,0.62)`, Rat `(0.85,0.25)`, Ape `(1.0, mix(0.25,1.15,lying))`, Dragon `(1.6,-0.2)`, Ant `(0.2,0.62)`, Giant `(0.44,-0.8)`, Cavalry `(0.9,0.5)`; verify exact bundle values/lying source). Production draws all mood marks at bean offset zero. If bounded with existing brush id/frame info, implement exact offsets and tests for affected families plus neutral bean unchanged; otherwise prove exact blocker.
3. **Mage staff two-turn problem**: bundle Mage staff branch rotation about `HAND+(0.25,0)` at absolute angle with no weapon lean; production `Part`/draw currently applies lean about `HAND` and could not compose two turns per layer. Inspect exact shader branch and current frame/draw code; if implementing a second turn per layer or exact Mage staff transform is bounded and clean (new <=200 module/helper allowed), implement and test Mage staff attack/aim pose against rest and another weapon control; otherwise report exact blocker with source/bundle evidence.
4. **`daze` channel (`v_pose.z`)**: verify the bundle sim source/consumers of daze (does any reachable game state ever make it nonzero? which writer/patch/hit state sets it?) and whether production has an equivalent state. If reachable and bounded, implement channel + snap/draw (`moodMarks` daze stars + eye spin?) exactly; if the bundle never sets it or production lacks the underlying state and porting is unbounded, document exact bundle evidence and keep record in PARITY instead of inventing.
5. **Brow tilt (`eye.brow`)**: verify `beanFace` brow branch and extracted geometry tags. Prior report says beanFace humanoids have no brow layer; beast `eye.brow` layers exist but are separate face code. Prove with bundle/geometry/source; if a bounded correct mapping exists for actual brow layers, implement exact formula; otherwise record plainly.
6. **Pupil aim claim**: verify whether Slice C already implemented `beanFace` eye/pupil aim sizing and shift (`src/visuals/mood_marks.rs`, `layer_rules.rs`, tests); if stale report claim, note verified behavior; if a concrete missing piece remains and is bounded, implement it.

## Constraints and proof

- Keep every changed/new file <=200 lines where possible (existing over-cap files minimal edits); no unrelated mod reorder; do not touch HUD report, `crops/`, Cargo/vendor, existing reports/briefs, or formation/cavalry/editor files.
- New deterministic tests in <=200 modules driving production draw/layer/shape functions for every implemented visual behavior; neutral/control unchanged; execute fail-on-old sequentially with byte-identical restore sha256 before/after for each behavior change (capture exact red output).
- Foreground targeted tests (`visuals::tests::layers`, `mood_marks`, `mood_face`, `battle::field`, `draw`, `layers`, `motion`, `determinism`, attack pose as relevant) raw output (never pipe a test run through any filter), `cargo fmt --check`, `cargo clippy --all-targets` zero warnings. Do NOT run full gate/scripts/gate.sh; no background shells/commits/pushes. Draw-only changes should keep golden unchanged; if sim changes truly needed, run determinism and re-record only dated/measured, never relax assertions.
- Update PARITY section 9 or relevant section only where divergences are resolved/narrowed or proven; keep counts accurate.
- New report `docs/reports/2026-12-23-visual-gaps.md` with for each of items 1-6: bundle lines, production status/change, tests, fail-on-old sha256/red output, exact `wc -l`, changed files, explicit remaining divergences, full gate left coordinator. Do not edit existing reports/briefs.

## Working rules

- Foreground shell only; never background shell; no sleeps/polls/loops.
- Use `rg` not `grep`, `fd` not `find`, `read` or `sd` not `sed`, no `python3`.
- Never pipe a test run through any filter; print raw or redirect to a file and read it.
- Do not prefix shell commands with cd into the session repository root; the shell already starts there.
- No commits, pushes, GUI/probes. Do not edit existing reports or briefs.
- DO NOT WASTE TURNS: batch independent calls, chain dependent steps, never yield between them. Finish in one turn after tests and report; no extra verification loops.
