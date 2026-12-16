# 2026-12-16 — fix the rows 1–8 mismatches: speeds, projectiles, density, plague, morale blocks

## Why

The read-only audit of PARITY rows 1–8 (`docs/reports/2026-12-16-core-stats-audit.md`) confirmed rows 1, 5
and 8 and found unrecorded mismatches in rows 2, 3, 4, 6 and 7. Implement the bundle's rules, in this
order:

1. **Row 2, base stats** (`assets/data/unit-stats.json`, maybe defs):
   - Cheetah `maxSpeed` 380 (`c3:23108`, `:23129`) — null today falls back to 120; Slime `runSpeed` `62/0.32
     = 193.75` (`c3:18698-18699`, `:18718`) — null today falls back to 100. Fill them; fail-on-old:
     `motion_for(Cheetah).max_speed == 380.0` and `UNIT_DEFS[Slime].run_speed == Some(193.75)`.
2. **Row 3, projectile block** (`projectile_def.rs`, `attack_fire.rs`, unit-stats):
   - Sniper `aimTolerance: 0.08` (`c3:20455`) missing from the JSON; add it so the fire gate holds until
     facing is within tolerance. Fail-on-old: `Sniper.projectile.aim_tolerance == Some(0.08)` and a Sniper
     with facing outside tolerance does not fire.
   - Flame speed is `300 * rng.range(0.85, 1.1)` and life `0.5 * rng.range(0.85, 1.1)` per shot
     (`c3:4844-4869`); ours stores fixed speed 255 and derives life 0.408 s. Implement the bundle's
     per-shot rolls in the production fire path, reading `c3:4844-4869` for the exact RNG order alongside
     `e + 0.22*rng.tri()`. Fail-on-old: a produced flame shot's speed and life are not fixed 255 / 0.408
     and match 300*mult / 0.5*mult.
   - `hat_chance` stays an inert key unless the audit's `c3:11162` read has a real consumer to wire; record
     it as inert with lines.
3. **Row 4, hit resolution** (`projectile_step.rs`, `projectile_hit.rs`, defs/unit-stats, `attack_fire.rs`):
   - Per-unit `density` declared in the bundle (Giant 5, Dragon 6, Cavalry 2, Boar 1.5, Ape 1.5, Cheetah
     1.2, Rat 0.3, Piranha 0.6, Snake 0.6, Slime 0.3, hill/props 99; scan the bundle for every `density:`
     declaration so none is missed) is hardcoded 1.0 (`projectile_step.rs:19,136`). Add `density` per def
     and use it; shield +2 unchanged. Fail-on-old: a pen-1 Soldier round hitting a Giant is consumed (no
     penetration).
   - Flame path `ct` (`c3:3565-3661`): damp velocity by `max(0, 1 - 2.5*dt)` per tick, damage only bodies
     with `flammability > 0`, grow hit radius with age (`:3612`, `:3642`), push an alight target
     (`:3648-3655`). Route flame projectiles to that path instead of the generic sweep. Fail-on-old: a
     flame crossing a zero-flammability Dragon leaves hp unchanged.
   - Arrow path `ft` (`c3:3822-3915`): resolve only when life expires, test bodies within 5 px of the final
     point (`:3835-3854`), plus the bundle's perch redirect / eye-shot blind / stick / push as far as this
     sim has state for; name any arm that has no counterpart (e.g. blind status) with lines. Fail-on-old:
     an arrow crossing a bystander before its aim point leaves the bystander unhurt; a body at the final
     point within 5 px is hit.
4. **Row 6, plague** (`plague.rs`, `plague_cough.rs`, `damage.rs`):
   - Carrier spread `0.15` (`c3:12457`) for declared carriers; non-carriers keep `0.25` past onset and
     `0.125` before (`k` / `k*A`). Fail-on-old: carrier spread rate 0.15, Rat carrier spreads at 0.15.
   - Morale drain only when the victim's block has `can_break` (`c3:12508-12509`). Fail-on-old: drain
     applied to a `STEADY` unit today, must not.
   - Cough calls `I(t, i, 16, 0.25)` (`c3:12520`): add the 16 px, 25% infection burst to the cough path
     with the bundle's RNG order. Fail-on-old: a neighbour within 16 px can be infected by a cough roll.
5. **Row 7, morale blocks** (`morale_table.rs`, maybe tick/morale):
   - Give Flamethrower, Grenadier, Sniper, Archer, Mage and Necromancer the shared Soldier block
     (`canBreak`, breakAt 0.22, rallyAt 0.55, minFleeTime 2.5, deathFear 1, panicFear 0.5; `m466:68-84`,
     `:4799`, `:4930`, `:20501`, `:22295`, `:19174`, `:18349`). Fail-on-old: `for_unit("Sniper").can_break`
     true, `for_unit("Flamethrower").break_at == 0.22`.
   - Giant: same block spread with baseline 1, oddsWeight 0.1, hitShock 0, breakAt 0.08 and the
     `holdsNerve` guard (`c3:21396-21402`, `:23349-23352`); read the bundle for the guard semantics before
     wiring it. Fail-on-old: `for_unit("Giant").break_at == 0.08`.
   - Non-breaking tables: Boar, Alligator, Snake and Ant values from `c3:22470-22495`, `:2096-2120`,
     `:20777-20801`, `:14712-14740` (audit lists the weights; read lines for exact values), so display and
     the Ant's death-fear splat match.
   - Note row 9's 0.3 fear scale cross-reference in row 7.
6. **Stale citations** in rows 1, 2, 3, 4, 5, 6, 7, 8: replace with the audit's corrected lines where the
   row text is updated (row 1 palette `c3:9726-9789`; row 2 def-line list; row 5 add `:5525-5530`; row 8
   real reads `step.rs:102`, `world.rs:76-82,133-157`, `battle.rs:187-188`).

**Pinned behaviour:** these change movement speeds, projectile hits, plague spread and morale breaks
broadly. Re-record affected determinism digests, e2e outcomes, scene results, fixtures and robustness seeds
only with a dated attribution comment naming the change (2026-12-16 stats/projectile/density/plague/morale
fix), never relax an assertion; report every pin re-recorded and any scene whose outcome changes (a broken
scene is reported, not fudged). Update `PARITY.md` rows 1–8 in both tables with the audit-confirmed text
and the fixed state; after fixing, if all match the counts stay 124 rows · match 93 / differs 24 / missing 1
/ invented 6 · buckets 14/7/4 (row statuses were already match); if anything remains divergent or deferred
(mark it with lines) update `differs`, the bucket table and counts honestly and script-check them.

## Proof

- Per item: fail-on-old demonstration (revert, show failure, restore) and production tests.
- Re-record list with attribution comments quoted; scene outcomes checked.
- `cargo fmt` then `cargo fmt --check`; one gate through `scripts/gate.sh`, unpiped, to
  `/tmp/bd-core-stats-fixes-gate.log`; report `GATE_EXIT` and every `test result:` line.
- Counts script-check on `PARITY.md`.

## Rules

- Files you own: `assets/data/unit-stats.json`, `src/sim/defs.rs`, `src/sim/defs_table.rs`,
  `src/sim/projectile_def.rs`, `src/sim/projectile_step.rs`, `src/sim/projectile_hit.rs`,
  `src/sim/attack_fire.rs`, `src/sim/plague.rs`, `src/sim/plague_cough.rs`, `src/sim/morale.rs`,
  `src/sim/morale_table.rs`, `src/sim/motion.rs` / `step_move.rs` only if the stat fields need loading,
  their test modules, pinned tests requiring attributed re-records, and `PARITY.md` rows 1–8. Do **not**
  touch `src/audio/**`, `src/ui/**`, `src/battle/terrain*`, `src/visuals/**`, `tools/geom/**`,
  `src/editor/**`.
- 200-line cap with tests counted. No commits, no pushes. `rg` not `grep`, `fd` not `find`, `read` not
  `sed -n`, no python3. Never pipe a test run through `tail`; never wait on a background shell with `sleep`.

## Report

`docs/reports/2026-12-16-core-stats-fixes.md`: each fix with before/after numbers, fail-on-old proofs,
re-recorded pins with attribution, scene outcomes, deferred parts with lines, row edits and scripted counts.
