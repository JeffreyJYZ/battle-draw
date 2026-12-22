# Unit animation Slice A: stride size and limp channels (current main)

Implement the walk-channel animation slice from `docs/reports/2026-12-22-unit-animation-channel-recipe.md` and `docs/reports/2026-12-22-unit-animation-fidelity-audit.md` on branch `fix/anim-walk`, cut from current main (includes Roman formation, drag-jitter, Rune upgrade and Cavalry fixes). One tree, no worktree. User reports characters look wrong compared with the real game; stride currently snaps binary 0/1 and limp is missing. Do not touch HUD report, `crops/`, Cargo/vendor, existing reports/briefs.

## Verify exact bundle and production first

- Read bundle `docs/research/assets/c3e6031.pretty.js` with `read` line ranges (`c3:22213` shader `beanFeet`/`footStep`/`held` weapon bob; sim motion writers around `:26178-26300`) to verify exact `v_walk.x/y/z` semantics: where sim computes stride size (`walk.y`) and limp (`walk.z`) for each state/speed/injury, exact formulas/constants/conditions, and exactly how `beanFeet`/weapon use them. Do not guess or invent a formula; if limp source is absent from sim/bundle for all reachable states, say so explicitly and keep `limp=0` with evidence (still wire field if bundle formula requires it? report).
- Inspect production `src/sim/anim.rs`, `sim/unit.rs`, `sim/step_move.rs`, `sim/snapshot_motion.rs`, `sim/snapshot_rebuild.rs`, `src/battle/field.rs`, `src/visuals/{motion,walk,legs,draw,frame}.rs`. Find exact existing movement/speed/state fields needed to compute stride size; port bundle calculation if production lacks it. Flag factual errors in animation reports (they called `stride_size` new but didn't verify sim source; recipe is tentative).

## Required production change

- Publish `stride_size` (v_walk.y) and `limp` (v_walk.z) in `SnapMotion` from sim (or exact production equivalent), default values consistent with rest. Map into `Motion` and replace binary `stride` heuristic in `battle/field.rs` with the published clamp(0,1) stride size. Apply `limp` in `limb_shift`/foot positions exactly as bundle (`0.16*(1-limp)` lift, `-0.2*limp` x offset, verify signs/terms) and ensure weapon bob uses min(stride,1) as already.
- Keep every changed/new source/test file <=200 lines; split helper/test modules if needed; avoid unrelated module-list reorder (do not push an existing file over 200 lines); do not touch animation Slice B/C, Rune/Cargo/vendor, existing reports/briefs, HUD report, crops.
- Golden digest will change due to new published fields and/or sim formula change; run foreground `cargo test --lib determinism`, re-record only with dated attribution/measured need; never relax assertions. If sim state change alters battle tests, fix real expectations and report.

## Proof

- New deterministic tests (<=200 file): stride_size ramps with speed/state (not binary), rest=0/run=1 as bundle; foot positions/limb_shift differ with stride_size and limp values; snapshot publishes fields; controls unchanged. Execute fail-on-old: temporarily restore binary heuristic/old behavior or zero fields, targeted test red exact output, restore production byte-identically sha256 before/after. Report evidence.
- Foreground targeted tests (`anim`, `walk`, `legs`, `field`, `snapshot`, `determinism`) + `cargo fmt --check`; no full gate/background/commits/pushes.
- New report `docs/reports/2026-12-22-unit-animation-walk-fix-main.md` with bundle lines, production summary, tests, fail-on-old, golden digest result, exact `wc -l`, changed files, full gate left coordinator. Update `PARITY.md` wording only if needed (keep counts accurate).

## Working rules

- Foreground shell only; never background shell; no sleeps/polls/loops.
- Use `rg` not `grep`, `fd` not `find`, `read` or `sd` not `sed`, no `python3`.
- Never pipe a test run through head/tail/rg/any filter; print test output raw or redirect to a file and read it.
- No commits, pushes, GUI/probes. Do not edit existing reports or briefs.
- DO NOT WASTE TURNS: batch independent calls, chain dependent steps, never yield between them. Finish in one turn after tests and report; no extra verification loops.
