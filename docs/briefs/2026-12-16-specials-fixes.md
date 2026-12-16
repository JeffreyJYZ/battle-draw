# 2026-12-16 — fix the rows 58–63 special-mechanic mismatches

## Why

The read-only audit of PARITY rows 58–63 (`docs/reports/2026-12-16-specials-watch-audit.md`) found
unrecorded mismatches in rows 58 (Grenadier death-drop), 59 (Zombie bite), 60 (Slime split) and 63 (outcome
band ratio); rows 61 and 62 are match with incomplete citations. Implement the bundle's rules and correct the
record honestly.

1. **Row 58, Grenadier death-drop** (`specials.rs`, `specials_blast.rs`, `explosion.rs`,
   `projectile_expire.rs`, `battle.rs`, defs/unit-stats as needed):
   - Death gate: require `ammo > 0 && attack <= 0.5` as well as the 25% roll (`c3:5094-5095`).
   - Damage jitter: projectile damage `125 + 12*rng.signed()` (`c3:5107`), not fixed 125.
   - Infected deaths: the bundle calls `onDeath` before the infection raise (`c3:6606-6639`), so an infected
     Grenadier still drops; ours `continue`s at `battle.rs:172-175`. Reorder so the drop runs on infected
     deaths too.
   - Dodge warning: `B.A` (`c3:11206-11227`) schedules dodge state at the predicted landing point for
     bodies whose reactTime is shorter than the fuse. Read the bundle for the consumer of the dodge fields
     and implement the warning and its movement effect if bounded; if the full dodge behaviour is too large
     or depends on state this sim lacks, implement the scheduling and report exactly what is missing with
     lines.
   - Blast toss: add the blast config's toss fields (`tossUp 480`, `tossSpeed 190`, `tossFrom 0.35`,
     `hatChance 0.6`; `c3:11103-11163`) and in the explosion applier toss a living victim when
     `falloff * shieldMult >= tossFrom` instead of always knocking back. Hat knock-off only if a hat state
     exists here; the audit says no hat state exists, so report that arm as deferred with lines.
   - Update row 58 citations/text from the audit.
2. **Row 59, Zombie bite** (`attack.rs`, `specials_apply.rs`, `specials.rs`, defs/unit-stats, stats):
   - Scale the infect chance by the bite's returned shield/water multiplier: `0.8 * c` (`c3:15318-15320`);
     attack.rs currently discards the multiplier.
   - Parse an `infectable` field from the bundle's declarations (non-infectable include Dragon, Piranha,
     Snake, Necromancer, Zombie, and risen bodies; scan all `infectable:!1` declarations in `c3` and the
     risen case) and gate `L` on it (`c3:11044`).
   - Skip infection when the attacker is a skeleton (`c3:11047`).
   - Increment `stats.infections` on successful infection (`c3:11055`).
   - Per-kind risen type remains row 22's accepted divergence; update row 59 text/citations.
3. **Row 60, Slime split** (`specials_split.rs`, `battle.rs`, unit fields, defs):
   - Trigger: any nonlethal damage once `time >= wander` (no half-HP gate), skipping `hp <= 0`,
     `subState >= 3`, `time < wander`, `look.undead` (`c3:18982-18990`); seed `wander` from spawn heading as
     `c3:6930` does.
   - Cooldown/timer: set `wander = time + 0.25`, `timer = time + 0.25 + 0.2*rng`, `flash = 1` on both
     bodies (`c3:19014,19019`).
   - Max HP: `base def maxHp * 0.5^h` from the definition (`c3:19012`), not the already-halved current
     max_hp (generation 3 must be 1/8 base, not 1/64).
   - Spawn offset and impulse: child at parent + perpendicular (`-sin(heading), cos(heading)`) times
     `e = radius*sqrt(1/2)`, parent/child velocities along that perpendicular with opposite signs
     (`c3:18990-18999,19015-19016`), copy target/targetGen; read the bundle for the exact impulse constant.
   - Update row 60 text/citations.
4. **Row 63, outcome bands** (`battle_watch.rs`, `battle_setup.rs`, `world.rs`, tests):
   - Denominator must count every unit the side ever fielded, including split children, raised corpses
     and colony births (`c3:9888-9909`), not the setup snapshot, so `survivor_ratio` cannot exceed 1 from
     mid-round births. Update the ratio and its consumers (band + strength stat) and add the audit's
     failing test.
   - Update row 63 text/citations.
5. **Rows 61 and 62** are match; update their citations/text from the audit where incomplete (row 61 cites
   split files; row 62 the mode-gate lines). Row 62 must stay consistent with row 30.

**Pinned behaviour:** these change sim trajectories, damage, infection, splits and result bands. Re-record
affected determinism digests, e2e outcomes, scene results, fixtures and seeds only with a dated attribution
naming the change (2026-12-16 Grenadier/Zombie/Slime/band fix), never relax an assertion; report every pin
re-recorded and any scene whose outcome changes (broken scenes are reported, not fudged). Update PARITY rows
58–63 in both tables; if a row remains divergent because an arm is deferred (e.g. blast hat with no state, or
dodge movement), keep `differs`, move it into section 3 with its bucket label, and update counts/buckets
with a script check; if all fixed, they stay `match`/unchanged counts (124 rows, 93/24/1/6, buckets 14/7/4).

## Proof

- Per item: fail-on-old demonstration (revert, show failure, restore) and production tests.
- Re-record list with attribution comments quoted; scene outcomes checked.
- `cargo fmt` then `cargo fmt --check`; one gate through `scripts/gate.sh`, unpiped, to
  `/tmp/bd-specials-fixes-gate.log`; report `GATE_EXIT` and every `test result:` line.
- Counts script-check on `PARITY.md`.

## Rules

- Files you own: `src/sim/specials.rs`, `specials_blast.rs`, `specials_apply.rs`, `specials_split.rs`,
  `explosion.rs`, `projectile_expire.rs`, `attack.rs`, `battle.rs`, `battle_watch.rs`, `battle_setup.rs`,
  `world.rs`, `defs.rs`, `defs_table.rs`, `unit.rs` / `unit_impl.rs` / `step_move.rs` only as needed for
  dodge/wander fields, `stats_counters.rs`, `assets/data/unit-stats.json`, their test modules, pinned tests
  requiring attributed re-records, and `PARITY.md` rows 58–63. Do **not** touch `src/ui/**`, `src/audio/**`,
  `src/battle/terrain*`, `src/visuals/**`, `tools/geom/**`, `src/editor/**`.
- 200-line cap with tests counted. No commits, no pushes. `rg` not `grep`, `fd` not `find`, `read` not
  `sed -n`, no python3. Never pipe a test run through `tail`; never wait on a background shell with `sleep`.

## Report

`docs/reports/2026-12-16-specials-fixes.md`: each fix with before/after, fail-on-old proofs, deferred arms
with lines, re-recorded pins with attribution, scene outcomes, row edits and scripted counts.
