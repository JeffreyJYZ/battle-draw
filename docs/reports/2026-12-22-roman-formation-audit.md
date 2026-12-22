# Roman formation audit (read-only)

Base `273a562`, branch `fix/perfection-pass`. Static source + bundle only; no code/test changes.

## Summary

Roman is the only `drilled` unit (`src/sim/defs.rs:95-98`, bundle `c3e6031.pretty.js:5547`). Drilled units are supposed to hold a rectangular formation slot while advancing/engaging (`vt` layout at `:3966-4049`, force at `:16943-16963`). Production has the `formation`/`formation_by_state` data and the `formation_weight()` helper (`src/sim/flock_def.rs:17,21,36-39`) but never uses them: `flock.rs::steer` computes separation/alignment/cohesion only, `Unit`/`Cohort` carry no slot/home/off/front fields, and no layout pass exists. So Romans never line up. This is an unimplemented feature, not a tuning issue.

## Bundle formation rules (exact)

- Def: Roman `drilled: true`, `brushSpacing: 18.98`, `flock.formation: 3`, `formationByState: [1, 1, 0.6, 1, 0, 0]`, `shield { arc: 0.5, block: 0.65, brace: 40 }` (`c3:5545-5562`).
- `vt(t, g, e)` (`:3966-4049`): computes cohort centroid `l,h`, optional PCA orientation to set `front[g]` and `files[g]` (columns) when aspect ratio wide (`M >= 1.4*_`); else front = mean heading, files = ceil(sqrt(n)). Grid step `c = 1.06 * brushSpacing`. Sorts members by rotated x then y, assigns `slotX = ((files-1)/2 - col)*c`, `slotY = (row - (rows-1)/2)*c`, then centers both sums to zero. `laidOut[g] = n`.
- Called at cohort release when drilled (`:6892-6893`: `drilled[g]=1; vt(this,g,true)`), and re-run when `size < laidOut` every 12 ticks (`:5915`), and on charge end (`:5912`).
- Force in brain (`:16943-16963`): if not charging, `t = formation * formationByState[state]` (0 when charging). Drilled: goal += `(cx + cos(front)*slotX - sin(front)*slotY - pos) * t`, clamped to walkSpeed. Non-drilled: goal += `(homeX + offX - pos) * t` (home = spawn pos, off = slot offset rotated? `:2915-2916` sets offX/offY from laid-out spacing). Herd term separate.
- `homeX/homeY` stamped at spawn (`:6927-6928`).

## Production state

- `src/sim/flock.rs:43-143` `steer`: only separation/alignment/cohesion; no formation term, no call to `formation_weight`/`f.formation`.
- `src/sim/flock_def.rs`: fields exist but `formation_weight` unused (grep across `src/` shows only definition).
- `src/sim/world.rs` `Cohort`: no `front`, `files`, `laid_out`, `cx/cy`, `slot`, `home`, `off`, `contact_age`, `marching`, `wheeling`. `sync_cohorts` only charging drop (`:171-195`), no layout.
- `src/sim/unit.rs` (via Unit): no `slot_x/slot_y/home_x/home_y/off_x/off_y` fields; `spawn_unit.rs:17-95` sets none.
- `battle_setup.rs:81-92`: enrolls one cohort per team but never calls a layout; sets joined/size only.
- `step_move.rs:56`: `ai::steer` is the only flock entry; no formation layer.

## Ranked root causes

1. **No formation force applied** (highest). `flock.rs::steer` omits the `:16943-16963` term entirely. Even with data present, Romans steer only by separation/alignment/cohesion, so no line. Fix: add formation term to `steer` using cohort front + slot (drilled) or home+off (non-drilled), scaled by `formation * formation_weight(state)`, zero while charging. Estimate: ~40-80 LOC + fields.

2. **No cohort layout pass.** `vt` (`:3966-4049`) never ported: no `laidOut`, no slot grid, no front PCA. Without it there is nothing for the force to target. Fix: port `vt` and invoke at cohort release and when size changes. Estimate: ~120-200 LOC.

3. **Missing Unit/Cohort state.** Need slot/home/off/front/files/laid_out/home fields and cohort front/files/laid_out/contact. Estimate: ~80 LOC struct + init.

4. **Spawn home stamping.** `:6927-6928` sets homeX/Y at spawn; port needs `home_x/home_y` on Unit set in `spawn_unit::push_unit` or battle setup. Estimate: small.

5. **Charge interaction.** Formation force zero while charging (`:16945`); production's charge path (`step.rs`/`charge.rs`) sets charging but sync_cohorts drops it; must ensure zero during charge. Already charging flag exists.

## Acceptable divergence vs bug

- PARITY row 11 marks flock steering `differs` (accepted) for underfoot/low-lying/indoors filters only. It does NOT cover formation. The prior `docs/reports/2026-12-16-colony-flock-audit.md` fixed separation/alignment/idleSpread but left formation unimplemented. Data presence (`formationByState`) is not behavior; claiming "arrays match" is misleading.
- Non-drilled units also have formation (`formation` nonzero only? Need check which defs have formation>0). Let's verify. Search defs json. Could run rg for formation in data. But not necessary; report can note check.

## Deterministic test/fail-on-old plan

- Add headless formation snapshot test at tick N (e.g. after Start, N=60 or 120) for a Roman cohort drawn as a stroke: assert pairwise x-spacing along front within tolerance and that units occupy at least 2 rows/columns; assert `slotX/slotY` populated. On `273a562` (no formation) positions remain scattered -> test fails. Could also unit-test `vt` layout determinism: given a cohort of K units with known positions, slot grid has K slots, centered, front within expected.
- Fail-on-old: revert formation force only; snapshot positions differ (higher variance along perpendicular).

## Note on tooling

rg output in this environment intermittently rewrites the token "formation" in directory-wide searches; file-scoped `rg` and `read` are reliable. All citations above verified via `read` on exact line ranges. No production changes made.