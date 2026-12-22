# Final sweep: Roman formation wheel/intel front, contact reset and deterministic trig

Fix findings 1 and 5 of `docs/reports/2026-12-22-final-defect-sweep-main.md` on branch `fix/final-sweep-formation`, cut from `fix/final-sweep-cavalry` or current main content (one tree, no worktree). Verify exact bundle behavior yourself with `read` ranges on `docs/research/assets/c3e6031.pretty.js`: drilled-formation update `:5916-5953`, contact reporting `:2850-2862`, layout `:3966-4049`, and existing production `src/sim/formation.rs`, `formation_sync.rs`, `formation_tests.rs`, `formation_contact_tests.rs`, `world.rs` Cohort state, `fmath.rs`. Flag factual errors in the sweep/form reports.

## Required fixes

1. **Formation front wheel and intel/contact object (finding 1)**:
   - Port bundle `:5916-5953`: `objX/objY` is contact point while `contactAge < 5`, else intel centroid when `hasIntel`, else absent; front angle turns toward object at `0.4 * dt` while in contact and `0.9 * dt` otherwise through `wheeling` hysteresis; `marching` set from front/object angle and distance; include pressure accumulators/fields required by those lines if production Cohort lacks them (use new module e.g. `src/sim/formation_wheel.rs` <=200 if it keeps files under cap; existing files over 200 cap must stay minimal-growth or shrink by moving code).
   - Add `contact_x/contact_y`, `obj_x/obj_y`, `wheeling`, `marching` and needed pressure smooths to `Cohort` in `world.rs` (minimal edit; preserve existing fields/semantics).
   - Port `:5916-5953` into `sync_cohort_formations` so a Roman cohort's slot grid/front actually wheels toward contact/intel after initial layout, and bundle's wheel-in-place behavior works.
   - Fix `contact_age` reset: currently `formation_sync.rs` resets whenever any member holds a live target; bundle resets from actual `reportContact` (`:2850-2862`). Feed `contact_x/contact_y` from the existing contact ring and reset `contact_age` only on real contact; a charging cohort with a target at range must still release when no contact, so formation force cannot lock off for the rest of an engagement.
2. **Deterministic trig (finding 5)**: replace `f32::cos/sin/atan2` in `layout_cohort` (`formation.rs:47-48, 50-51, 69, 72-74, 106-107`) with the sim's `Det`/libm methods (`src/sim/fmath.rs`), preserving values/behavior (same math, deterministic bits). No std trig left in formation layout/update math.

## Constraints and proof

- Keep every changed/new source/test file <=200 lines where possible; do not reorder unrelated modules; do not touch HUD report, `crops/`, Cargo/vendor, existing reports/briefs, cavalry/animation/editor/snapshot files unless strictly required (report why).
- Tests (new/updated <=200 modules): front wheels toward contact point then toward intel over time with exact rate/hysteresis/marching behavior from bundle; contact_age resets only on real contact and charging releases without contact; layout outputs match known PCA/front behavior after Det conversion; control cohort unaffected; golden/determinism test.
- Execute fail-on-old sequentially with byte-identical restore sha256 before/after for each behavior fix; capture exact red test output.
- Foreground targeted tests (`formation`, `flock`, `charge`, `battle`, `determinism`) raw output (never pipe test run through any filter), `cargo fmt --check`. Do NOT run full gate/scripts/gate.sh; no background shells/commits/pushes. Golden may move only if sim behavior truly changes; re-record only dated/measured need, never relax assertions.
- New report `docs/reports/2026-12-22-final-sweep-formation.md` with bundle lines, production changes, tests, fail-on-old sha256/red output, golden result, exact `wc -l`, changed files, full gate left coordinator. Do not edit existing reports/briefs.

## Working rules

- Foreground shell only; never background shell; no sleeps/polls/loops.
- Use `rg` not `grep`, `fd` not `find`, `read` or `sd` not `sed`, no `python3`.
- Never pipe a test run through any filter; print raw or redirect to a file and read it.
- Do not prefix shell commands with cd into the session repository root; the shell already starts there.
- No commits, pushes, GUI/probes. Do not edit existing reports or briefs.
- DO NOT WASTE TURNS: batch independent calls, chain dependent steps, never yield between them. Finish in one turn after tests and report; no extra verification loops.
