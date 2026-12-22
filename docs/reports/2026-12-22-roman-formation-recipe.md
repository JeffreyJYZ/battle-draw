# Roman formation implementation recipe (read-only plan)

Target base `273a562`. Write only this file; no code/test changes.

## 1. Bundle citations to port

- Def data: Roman `drilled: true`, `brushSpacing: 18.98`, `flock.formation: 3`, `formationByState: [1, 1, 0.6, 1, 0, 0]` (`c3:5545-5562`).
- Nonzero formation also: Soldier `1.2`, `formationByState [1,1,0.35,1,0,0]` (`c3:12375-12389`); Cavalry `0.8`, `formationByState [1,1,0,1,0,0]` (`c3:15634-15650`). All other defs have `formation: 0`, so adding the term is a no-op for them.
- Layout `vt(t,g,e)` (`c3:3966-4049`): centroid, optional PCA orientation, `files` columns, grid step `c = 1.06 * brushSpacing`, slot assignment and centering. `laidOut[g]=n`.
- Trigger release: `drilled[g]=1; vt(this,g,true)` (`c3:6892-6893`).
- Re-layout: `size < laidOut && tick % 12 == g % 12` (`c3:5915`).
- Charge-end re-layout: `vt(t,g,false)` (`c3:5912`).
- Home stamp: `homeX/homeY = spawn pos` (`c3:6927-6928`).
- Cohort centroid/off: `cx,cy = mean pos` (`c3:2911`); `offX=(sumUnitX - sumHomeX)/n`, `offY=(sumUnitY - sumHomeY)/n` (`c3:2915-2916`).
- Force: `:16943-16963`.

## 2. Data structures

`src/sim/unit.rs` (Unit, manually constructed in `spawn_unit.rs`):
- `home_x: f32`, `home_y: f32` (default spawn pos)
- `slot_x: f32`, `slot_y: f32` (default 0.0)

`src/sim/world.rs` `Cohort`:
- `front: f32` (default 0)
- `files: u32` (default 0; 0 means un-laid-out)
- `laid_out: u32` (default 0)
- `cx: f32`, `cy: f32` (default 0)
- `off_x: f32`, `off_y: f32` (default 0)

`src/sim/spawn_unit.rs:push_unit`: set `home_x/home_y = pos.x/pos.y`, slots 0.

`src/sim/battle_setup.rs`: after enrolling cohort, for drilled cohort call layout once (equivalent release). For all cohorts, initialize cx/cy/off from current members.

## 3. Layout algorithm (port `vt`)

Input: cohort `g`, members (alive units with `u.cohort == g`), `e` (true initial, false re-layout). Output sets `files`, `front`, `slot_x/y` per member, `laid_out`.

Steps from `:3972-4049`:
1. `r = members.len()`; `laid_out = r`; if r==0 return.
2. `c = 1.06 * brushSpacing` (def of cohort type; use `UNIT_DEFS[cohort_type].brush_spacing`).
3. centroid `l = mean x`, `h = mean y`.
4. If `e` (initial): PCA over members:
   - sums `t=sum (x-l)^2`, `e2=sum (y-h)^2`, `d=sum (x-l)(y-h)`, `f=sum cos heading`, `m=sum sin heading`.
   - `v = 0.5*atan2(2d, t-e2)`; `y=cos(v)`, `w=sin(v)`.
   - bounding box in rotated coords: min/max of `a = (x-l)*y+(y-h)*w`, `b = -(x-l)*w+(y-h)*y`.
   - `M = (maxA-minA)+c`, `_ = (maxB-minB)+c`.
   - if `M >= 1.4*_`: `front = v + PI/2` (adjusted by `abs(angle_diff(a, meanHeading)) <= PI/2` else +PI); `files = max(1, min(r, round((maxA-minA)/brushSpacing)+1))`.
   - else `front = atan2(m,f)` (mean heading); `files = ceil(sqrt(r))`.
5. `d = max(1, min(files, r))`; `f_rows = ceil(r/d)`.
6. `m=cos(front)`, `v=sin(front)`.
7. For each member: rotated coords `rotX = (x-l)*m + (y-h)*v`, `rotY = -(x-l)*v + (y-h)*m`.
8. Sort members by `rotX` descending, then within each column by `rotY` ascending (outer loop `t` in 0..f_rows, slice `t*d..(t+1)*d`, sort by rotY).
9. Assign:
   - `slot_x = ((f_rows-1)/2 - col)*c`
   - `slot_y = (row - (slice_len-1)/2)*c`
   - accumulate sums.
10. Center: divide sums by r; subtract from each slot.

Store `front`, `files`, `laid_out`, and `cx,cy=centroid`.

## 4. Cohort centroid/off update

In `sync_cohorts` (or a new `update_cohorts` called each tick before force), for each cohort with members:
- `cx = mean unit x`, `cy = mean unit y`.
- `off_x = mean unit x - mean home x`, `off_y = mean unit y - mean home y`.

## 5. Formation force (in `flock.rs::steer`)

After computing separation/alignment/cohesion, if `w.units[i].cohort >= 0` and not charging:
- `t = f.formation * f.formation_weight(state)`; if `t <= 0` skip.
- Drilled def:
  - `e = (cohort.cx + cos(cohort.front)*slot_x - sin(cohort.front)*slot_y - pos.x) * t`
  - `n = (cohort.cy + sin(cohort.front)*slot_x + cos(cohort.front)*slot_y - pos.y) * t`
- Non-drilled:
  - `e = (home_x + cohort.off_x - pos.x) * t`
  - `n = (home_y + cohort.off_y - pos.y) * t`
- Clamp vector length to `walkSpeed` (unit's step speed) as in bundle `:16959-16960`.
- Add to goal.

Charging check: use `w.cohorts[cohort].charging` (already exists). If charging, skip (t forced 0).

Call site: `step_move.rs:56` already calls `ai::steer`; ensure `ai::steer` gets cohort data (it has `w`).

## 6. Tick invalidation triggers

- On cohort release (battle start / unit death dropping cohort): set `drilled` flag and call layout with `e=true`.
- Each tick in `sync_cohorts`: if `cohort.size < cohort.laid_out` and `tick % 12 == cohort_index % 12`, re-run layout with `e=false`.
- On charge end (charging false transition): call layout with `e=false`.

For production, implement a helper `World::layout_cohort(g, initial: bool)` and call from:
- `battle_setup.rs` after enroll (initial true for drilled cohorts; for all cohorts compute centroid/off).
- `sync_cohorts` after size recount (re-layout condition).
- `charge` path when charging drops (or in sync_cohorts charging drop branch).

## 7. Non-Roman behavior preservation

- Only Roman/Soldier/Cavalry have nonzero formation. All others zero -> no change.
- Drilled only Roman; Soldier/Cavalry non-drilled use home+off (gentle centroid pull), low weights.
- Formation force zero while charging prevents interrupting charge.
- Keep existing flock separation/alignment/cohesion exactly; formation is additive goal adjustment before motion::apply.

## 8. Serde/golden implications

- Unit and Cohort are not serde-deserialized from external data? Unit constructed manually; Cohort default. No data file changes needed.
- Golden trajectory digest will change due to new forces; update expected digest in tests only after verifying.
- Snapshot motion does not include slot/home; no change needed unless adding fields to snapshot. Skip.

## 9. Deterministic test/fail-on-old plan

- Unit test `layout_cohort` determinism: given fixed positions, slot grid has n slots, centered (sum slot_x=0, sum slot_y=0), front in expected range.
- Headless formation snapshot test at tick 120 for a Roman cohort drawn as a horizontal stroke: assert variance of perpendicular positions < threshold and at least 2 distinct columns.
- Fail-on-old: revert formation force only; snapshot positions differ (higher variance).
- For Soldier/Cavalry, assert nonzero formation term changes positions vs baseline but no crash.

## 10. File ownership and estimate

- `src/sim/unit.rs`: +2 fields (4 LOC)
- `src/sim/spawn_unit.rs`: init home (2 LOC)
- `src/sim/world.rs` Cohort: +6 fields (6 LOC) + layout method (~150 LOC) maybe new file `src/sim/formation.rs`
- `src/sim/flock.rs`: formation term (~30 LOC)
- `src/sim/battle_setup.rs`: layout call (~5 LOC)
- `src/sim/sync_cohorts`: re-layout trigger (~10 LOC)
- `src/sim/charge.rs` or sync: charge-end layout (~5 LOC)
- New tests: ~60 LOC
- Total ~270 LOC; split into `formation.rs` (<200 lines) for layout, keep flock changes small.

## 11. Notes

- `contact_age` and marching/wheeling are bundle features but not needed for force; can defer.
- Verify offX formula variables before coding by reading `c3:2871-2922` fully; done: `sumX=sum unit x`, `sumHX=sum home x`.