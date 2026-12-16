# 2026-12-16 — fix the rows 23–30 mismatches: motion, split, modes, toss, clock, held clamp

## Why

The read-only audit of PARITY rows 23–30 (`docs/reports/2026-12-16-movement-clock-audit.md`) confirmed the
claimed items in rows 23, 24, 25 and 27 and found unrecorded mismatches in rows 26, 28, 29 and 30 plus
smaller gaps in rows 23, 24, 25 and 27. Implement the bundle's behaviour, in priority order:

1. **Row 28, motion** (`sim/motion.rs`, `sim/defs.rs`/defs table/stats, `sim/step_move.rs` as needed):
   - **Remove the `1/sqrt(mass)` divisor from holonomic acceleration** (`motion.rs:85-86`): bundle `tt`
     (`c3:17097-17141`) and `et` (`:17142-17173`) contain no mass term; mass only affects toss
     (`1/sqrt(max(1,mass))`, `:11327`) and hurled impact (`min(3,sqrt(mass))`, `:11399`).
   - Implement `tt`'s full hop clamp shape and turn law (`:17097-17141`): goal clamped to maxSpeed; dv;
     `v=(stun>0?min(accel,K):accel)*dt`; when goal is slower than reference speed `o` and current speed > 1,
     along-velocity dv is clamped at `v*o` forward / `-v*c` backward and across component at `v*c`, else whole
     dv clamped `v*o`; heading turns `turnRate*dt` toward face, else goal/velocity. Read the bundle lines for
     `K`, `o`, `c` definitions before coding; transcribe them.
   - Implement `et` vehicle steer (`:17142-17173`): turn rate `turnRate / (1 + speed/turnSpeedFalloff)`, target
     speed `min(goal,maxSpeed)*cos²(angle error)`, accel `min(S, accel*he*dt)` / decel `max(S, -decel*de*dt)`
     with the oil/ice grip factors (`c3:17005-17017`), lateral decay `max(0, 1 - 8*dt*(de<he ? de/he : 1))`.
     Add `turnSpeedFalloff` per def with the bundle values (Cavalry 70, Boar 56.25, Cheetah 110, infinite for
     holonomic defs) and map the terrain grip factors from the state this sim has; report any grip input the
     sim lacks with lines.
   - Fail-on-old: Giant one 1/60 tick toward 200 px/s gives 3.667 px/s (was 1.06); Boar at 150 px/s, goal 90°
     off, one tick heading change `6/(1+150/56.25)/60 = 0.0273` rad (was 0.1).
2. **Row 30, modes** (`app.rs`, `sim/battle_watch.rs`, `sim/battle.rs`, `ui/pills.rs` / tests as needed):
   - Bundle `setTeams(t)` clears the sim when `t`, sets `kills.enabled = t`, calls `setHolding(t)`
     (`c3:10410-10414`); `watchRound` resolves a winner only when `teams && !holding` (`:10446`).
   - Make kills enabled only in team mode (`app.rs:111` sets it unconditionally today), and gate `check_win`
     / `done` on team mode too (`battle_watch.rs:32-59`, `battle.rs:159`) so a normal round never declares a
     winner or shows the result card, matching the reference. Mirror the clear/hold batch in
     `sync_team_mode` where the app has state to clear/re-hold; report anything inert with lines.
   - Fail-on-old: normal battle (`team_battle = false`), `started = true`, one side wiped after the grace,
     tick -> `done == false` and no winner; kills disabled in normal, enabled in teams. Update tests/e2e pins
     only with dated attribution; if a scene relied on a normal round ending, report and retune only if its
     own doc still holds.
3. **Row 29, split basis** (`app_geometry.rs`, `app.rs`):
   - Bundle `teamAt(x) = x < width/2 ? left : right` (`c3:6884-6886`), called with the **stroke's start x**
     at paint time (`:9579-9582`) and with the stamp x at spawn when no team was passed (`:6916-6918`); stamps
     clamp x into `[radius, width - radius]` (`:6925-6926`). Ours sends whole strokes by centroid
     (`app_geometry.rs:15`). Assign each stroke by its start x (first point); check whether the stamp-level
     rule affects anything beyond stroke assignment in this data model and implement what the bundle does.
   - Fail-on-old: `split_at_midline` on one stroke whose points are `(0, 300)` and `(1280, 300)` puts it left
     (bundle `teamAt(0) == left`); today centroid 640 sends it right. Rewrite old centroid tests with dated
     attribution.
4. **Row 26, held clamp** (`sim/battle.rs` / `step_move.rs` / battle tick):
   - While held (`!started`), bundle's per-tick loop clamps each body to its team half: left x capped at
     `width/2 - radius`, right x floored at `width/2 + radius` (`c3:17044-17049`). Ours returns before any
     tick work (`battle.rs:53-56`), leaving units anywhere. Apply the clamp while held (team mode) and test:
     a held team battle with a left-assigned unit at x = 700 clamps to <= 640 - radius after a held tick.
5. **Row 24, landing damping** (`sim/toss.rs:94-113`):
   - Bundle landing multiplies horizontal velocity by `0.35` (`c3:11358-11359`); ours zeroes only z/vz.
     Apply `vel.x *= 0.35; vel.y *= 0.35` at landing. Fail-on-old: toss a Soldier with vx 200, vz 180, step
     to landing, assert `vel.x <= 70.0` (today 200).
6. **Row 27, clock accumulator order** (`sim/clock.rs`, `run.rs` as needed):
   - Bundle clamps per-frame dt to 0.25 before adding, the loop runs `for (; acc >= B.a && e < 4;)`, and
     `acc > z && (acc = z)` happens after the loop (`c3:8721-8732`). Ours caps `acc + frame_dt` once before
     the loop (`clock.rs:28`). Match the bundle order and add a test where a long frame with a partly-filled
     accumulator carries the bundle's remainder into the next frame. Fix the row's stale `h.a` citation.
7. **Row 25, mine gate** (`sim/blasts.rs:26,60`): bundle mine guard checks `z[n] > 0` only (`c3:1679`), ours
     `!airborne()` also excludes `z == 0 && vz > 0`. Match the bundle's `z > 0` guard and add the test (body
     at z=0, vz=100 on a mine triggers on the next tick; today no).
8. **Row 23, evade hop extras** (`sim/necromancer_seek.rs`, `necromancer.rs`, `necromancer_consts.rs`):
   - Bundle `D` query pad is `o + 46` (`c3:18658`, `r.h = 46`), so evade scan reaches 346 px and landing
     clearance 166 px; ours searches exactly `o`. Add the 46 px pad with the bundle constant and test (enemy
     150 px from the only legal landing rejects the hop).
   - Remove the `water_fx::blast` calls copied from the Mage's flee blink (`necromancer_seek.rs:69-72`);
     `P` (`c3:18611-18630`) raises no blast. Keep puffs and Teleport.

**Pinned behaviour:** these change trajectories broadly (motion, split, modes, toss, clock, mines, alarm).
Re-record any affected determinism digests, e2e outcomes, scene results, robustness seeds and fixtures only
with a dated attribution comment naming the change (2026-12-16 motion / split / mode gate / toss / clock /
mine / evade pad), never relax an assertion. Report every pin re-recorded and any scene whose outcome
changes; do not fudge a scene whose doc no longer holds. Update `PARITY.md` rows 23–30 in both tables with
the audit-confirmed text and the fixed state; if all now match, counts remain 124 rows · match 93 / differs
24 / missing 1 / invented 6 · buckets 14/7/4 = 25; if anything remains divergent or deferred, record it with
lines and update counts honestly. Script-check the counts.

## Proof

- Per item: fail-on-old demonstration (revert, show failure, restore) and production tests.
- Re-record list with attribution comments quoted; scene outcomes checked.
- `cargo fmt` then `cargo fmt --check`; one gate through `scripts/gate.sh`, unpiped, to
  `/tmp/bd-motion-mode-fixes-gate.log`; report `GATE_EXIT` and every `test result:` line.
- Counts script-check on `PARITY.md`.

## Rules

- Files you own: `src/sim/motion.rs`, `src/sim/toss.rs`, `src/sim/clock.rs`, `src/sim/battle.rs`,
  `src/sim/battle_watch.rs`, `src/sim/blasts.rs`, `src/sim/necromancer*.rs`, `src/sim/step_move.rs`,
  `src/sim/defs.rs`, `src/sim/defs_table.rs`, `assets/data/unit-stats.json`, `src/app.rs`,
  `src/app_geometry.rs`, `src/run.rs`, `src/ui/pills.rs` only if the toggle path needs it, their test
  modules, pinned tests requiring attributed re-records, and `PARITY.md` rows 23–30. Do **not** touch
  `src/audio/**`, `src/battle/terrain*`, `src/visuals/**`, `tools/geom/**`, `src/editor/**`.
- 200-line cap with tests counted. No commits, no pushes. `rg` not `grep`, `fd` not `find`, `read` not
  `sed -n`, no python3. Never pipe a test run through `tail`; never wait on a background shell with `sleep`.

## Report

`docs/reports/2026-12-16-motion-mode-fixes.md`: each fix with before/after numbers, fail-on-old proofs,
re-recorded pins with attribution, scene outcomes, deferred parts with lines, row edits and scripted counts.
