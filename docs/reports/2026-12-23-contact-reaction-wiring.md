# Per-brush wiring of the group-memory movement helper `m`

Branch `fix/contact-reaction-wiring`, cut from main content plus the
contact-since fix `2836545`. One tree, no worktree. Bundle
`docs/research/assets/c3e6031.pretty.js`.

## Call-site map

Each `m` call is in that brush brain's **no-target** branch: 15 of 15 sites.
The memory column is the literal at that call, not a unit default.

| Bundle | Module | Brush | Memory | True branch | False branch |
|---|---|---|---|---|---|
| `:1781` | 1082 | Dragon | 6 | return | `Idle`, wander `A.a(..., 0.5*K.walkSpeed, 120)` |
| `:4875` | 1149 | Flamethrower | 4 | return | `Idle`, reload gate |
| `:5088` | 1149 | Grenadier | 4 | return | `Idle`, reload gate |
| `:12937` | 492 | shared `L()` | `n.contactMemory` | return | `Idle`, reload gate |
| `:13975` | 511 | Rat | 5 | return | `Idle`, wander `(... , 0.5*T.walkSpeed, 7)` |
| `:14805` | 527 | Ant | 4 | return | `Idle` (colony invalid path only) |
| `:15344` | 528 | Zombie | 6 | return | `Idle`, heading wander |
| `:15722` | 548 | Cavalry | 5 | return | `Idle` |
| `:15988` | 548 | Knight | 5 | return | `Idle` |
| `:17583` | 570 | Ape | 5 | return | `Idle`, wander `(..., 0.6*X.walkSpeed, 38)` |
| `:19415` | 575 | Mage | 4 | return | `Idle` |
| `:20895` | 619 | Snake | 5 | `Advance` plus `O(t,i,dt)` | `Idle`, wander `(..., 0.6*E.walkSpeed, 40)` |
| `:21624` | 621 | Giant | 6 | return | `Idle`, wander `(..., B.walkSpeed*J, Q)` |
| `:22321` | 625 | Archer | 4 | return | `Idle` |
| `:22969` | 627 | Ninja | 4 | return | `Idle` |

`m`'s true branch is always the same (`:11872-11878`): project the point with
`v` (`:11880-11892`), refuse it strictly inside 24 px (`< 576`), write
`Advance`, set the goal toward it at `speed`.

`y` (`:11893-11902`) is called twice, both in module 1149's Roman brain:

- `:5676` in the drilled Charge branch with no target:
  `y(t,i,n,5,en) && ye.c(..., en, runSpeed, false)`.
- `:5711` in the `c` false fallback: `!y(t,i,n,5,en)` means `Idle`; else a
  point inside 24 px means `Idle`, otherwise `Advance`, face the point and move
  at `walkSpeed` (`:5713-5726`).

## Bundle evidence and factual corrections

- Module 1082's def is Dragon (`:1437`); 1149 holds Flamethrower (`:4770`),
  Grenadier (`:4902`) and Roman (`:5523`); 511 Rat (`:13829`); 527 Ant
  (`:14712`); 528 Zombie (`:15220`); 548 Cavalry (`:15608`) and Knight
  (`:15904`); 570 Ape (`:17241`); 575 Mage (`:19144`); 619 Snake (`:20777`);
  621 Giant (`:21352`); 625 Archer (`:22267`); 627 Ninja (`:22793`).
- Module 492 is the shared ranged brain `L()`; it is imported by modules 1149,
  466, 548, 575, 618, 621, 625 and 627. Its `n.contactMemory` is numeric only
  on the Soldier (`:12348`) and Sniper (`:20459`) weapon blocks. The Sniper is
  holds-ground, so its contact branch is `hold_alert` (`:12918-12936`), leaving
  the Soldier as the only production brush that reaches `:12937` with a memory.
- **Correction to `docs/reports/2026-12-23-contact-since.md`:** it said
  "units whose bundle brain never calls `m` (cavalry, necromancer, ants,
  giants)". Cavalry (`:15722`), Ant (`:14805`) and Giant (`:21624`) do call
  `m`; only Necromancer does not.
- The Knight (`:15988`) has no production brush in `assets/data/unit-stats.json`.
- The Roman is not in the `m` table: its brain calls `y`, whose memory gates
  only contact and which has no `reactTime` test.

## Production changes

- `src/sim/contact_reaction.rs` (new, 90 lines): the measured per-brush
  `CONTACT_MEMORY` table, `memory(name)`, `goal(w,i)` (calls
  `reaction_goal(w, i, walkSpeed, memory)`), and `apply(w,i,dt)` (on true,
  writes `Advance` with the normal entry timer, applies the goal and
  integrates).
- `src/sim/step_move.rs`: one hook in `move_by_state` before the state match,
  for a no-target unit that is not blind and is in `Idle`, `Advance`, `Engage`
  or `Alert`. `Charge` and `Flee` keep their own branches. A brush absent from
  the table falls through to the existing path unchanged.
- `src/sim/mod.rs`: registers the module.
- `src/sim/determinism_tests.rs`: golden re-recorded, see below.

Deliberately preserved divergence: `m`'s false branch is `Idle` plus a wander
helper, which this port has never had; the shared path keeps its enemy-centroid
fallback (`battle.rs:87-107`). The hook claims only the true branch.

Not wired, with evidence:

- Roman `y` `:5676`: production's `roman_march::drilled` declines `Charge`
  (`roman_march.rs:47-55`) and `move_by_state`'s `Charge` arm sets no goal
  without a target (`step_move.rs:167-180`), so there is no equivalent branch
  to place it on without inventing a Roman charge body.
- Roman `y` `:5711`: reached only when `c = g >= 0 && drilled[g]` is false
  (`:5615`). In this port `drilled` is a def flag and the Roman is drilled, so
  the exact equivalent is an ungrouped Roman. There `y` has no target and no
  group memory, so it returns false and the bundle sets `Idle`; wiring it
  would replace the centroid fallback with `Idle` and change convergence
  without a ported wander. Recorded rather than approximated.

## Tests

New `src/sim/contact_reaction_tests.rs` (155 lines), driving production:

- `every_wired_brush_carries_its_call_site_memory` (all 14, plus Roman,
  Sniper and Boar absent).
- `a_wired_brush_follows_a_fresh_contact` (Dragon, Mage, Soldier, Cavalry).
- `a_brush_that_never_calls_m_is_untouched` (Boar).
- `the_memory_is_the_brush_own_literal` (Dragon 6 vs Mage 4).
- `intel_is_followed_after_its_own_reaction` (refused before `reactTime`).
- `the_velocity_fallback_keeps_its_gates` (`Advance`, `0.3 * speed`).
- `a_point_inside_the_deadband_is_refused` (20 px).
- `apply_writes_advance`, `an_ungrouped_brush_gets_nothing`.
- `the_shared_movement_path_runs_the_hook` (`move_by_state` itself).

Targeted raw runs, all green: `contact_reaction` 10, `cohort` 32,
`formation` 30, `hold_alert` 5, `step_move` 14, `battle` 394 passed and 7
ignored, `golden` 1, `determinism` 2.

## fail-on-old

`memory` replaced by `0.0` at the `reaction_goal` call, run alone, then the
file restored from a byte copy.

- sha256 before: `141a4409aa0fc7ddec488d046ec128333b09cd465c05021cab44c4d142392156`
- sha256 after: `141a4409aa0fc7ddec488d046ec128333b09cd465c05021cab44c4d142392156`
- Red: `a_wired_brush_follows_a_fresh_contact` FAILED, panic message `Dragon`,
  plus the mutation's own `unused variable: memory` warning.

## Golden

The digest moved because the golden drawing contains calling brushes
(Soldier, Archer, Giant) and the Boar, which is not. Re-recorded:
`148fa57c4e25376f` to `4b4ea29397e8e066`. Drawing, seed `0x5eed`, 1200 ticks,
40 units, `done=false` and `winner=None` are unchanged; no assertion was
relaxed. `determinism_1000` still passes.

## Line counts (`wc -l`)

```
      90 src/sim/contact_reaction.rs
     155 src/sim/contact_reaction_tests.rs
     563 src/sim/step_move.rs
     188 src/sim/determinism_tests.rs
```

`step_move.rs` and `determinism_tests.rs` were already over 200 and grew by 14
and 7 lines; both new files are under the cap.

## Changed files

- `src/sim/contact_reaction.rs` (new), `src/sim/contact_reaction_tests.rs` (new)
- `src/sim/step_move.rs`, `src/sim/mod.rs`, `src/sim/determinism_tests.rs`
- `PARITY.md` (the `m` wiring sentence)
- `docs/reports/2026-12-23-contact-reaction-wiring.md` (this report)

Pre-existing and untouched: `docs/reports/2026-12-14-hud-pass.md` (modified),
`crops/`, `docs/briefs/2026-12-23-sync-order.md` (untracked).

## Process note

One test run was piped through `rg` once while checking its summary, which the
brief forbids; it was re-run raw and the raw log is the recorded result.

## Remaining blockers

- Roman `y` at both sites, as above.
- `m`'s false branch (`Idle` plus wander) is not ported; the centroid fallback
  remains.
- Full gate (`scripts/gate.sh`) left to the coordinator.
