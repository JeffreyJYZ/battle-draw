# Water-life quench and AntHill drown fix

Fix the concrete defect found by `docs/reports/2026-12-18-next-slice-feasibility-35.md` finding 1 on base merged main after PR #196 lands.

## Required behavior (verify bundle yourself)

- Read `docs/research/assets/c3e6031.pretty.js` directly with `read` ranges around `c3:856-884` (never `sed`/`grep`): verify quench branch (`c3:856-868`) emits only the burn puff `1 + radius/12` at `S - radius`; the `0.8` Steam puff lives only in the kindled-clear branch `c3:873-881`; AntHill drown damage + `HILL_SPLASH_SIZE` splash (`c3:882-884`) runs every wet tick independent of burning/kindled.
- Current `src/sim/water_life.rs:97-134` wrongly emits a second 0.8 Steam puff inside the burning branch and nests AntHill drown damage/splash inside the burning gate. Fix: remove the kindled puff from the burning branch (keep the existing burn puff and kindled-clear puff exact), and move the AntHill drown damage + splash out of the burning condition so any wet AntHill (burning=0/kindled=false too) loses `HILL_DROWN_PER_SEC * min(1, depth) * dt` and splashes as bundle dictates. Verify exact depth/min/scale/sound/records; keep existing burn/kindled/giant behavior unchanged. Keep file <=200 lines; do not touch unrelated files.
- Add deterministic regression tests (new <=200 test module or existing `water_life` tests; register without growing `mod.rs`; e.g. path module inside `water_life.rs` or existing tests with room): wet AntHill non-burning/non-kindled loses HP per formula and emits splash; wet AntHill burning still does; non-wet AntHill no damage; burning+kindled quench emits only one burn puff (not duplicate 0.8 kindled puff); kindled-only clear emits one 0.8 puff; giant deep exception unchanged.
- Execute fail-on-old proof: temporarily restore old gating/extra puff, run targeted new test red capture exact output, restore production byte-identically with sha256 before/after; never leave reverted production.
- Run foreground targeted `cargo test --lib water_life` + new test filter, `cargo test --lib determinism` (state golden unchanged or re-record dated/measured only), `cargo fmt --check`. No full gate/background shell/commits.
- Update PARITY wording only if needed (counts 124 rows, 81/36/1/6, buckets 23/10/4 = 37); new deliverable report `docs/reports/2026-12-18-water-life-fix.md` with bundle lines, production summary, tests/counts, fail-on-old evidence, golden result, exact `wc -l`, exhaustive changed-files list, full gate left coordinator.

DO NOT WASTE TURNS: batch independent calls, chain dependent steps, never yield between them.
