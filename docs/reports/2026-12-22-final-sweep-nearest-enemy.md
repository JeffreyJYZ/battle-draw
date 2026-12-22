# Final sweep: `nearest_enemy` prop filtering

Date 2026-12-22. Branch `fix/final-sweep-nearest-enemy`, one shared tree, no worktree.
Fix for finding 6 of `docs/reports/2026-12-22-final-defect-sweep-main.md`.
No commit or push. Full gate left to the coordinator.

## Bundle evidence: the hill is a legal target

The two paths of `src/sim/combat.rs:15` disagreed: the no-grid loop skipped
`v.is_prop()` (`:21`), the grid loop checked only `alive` and `team` (`:57`).
The bundle settles which is right.

- `AntHill` is `prop: true`, `faction: h.c.Ants` (`c3e6031.pretty.js:15042-15046`).
- `spawnUnit` gives a body its team as faction when the definition's faction is not
  `Props`/`Strays` (`:6920`; the predicate reads `r.c[t].faction` at `:14220-14222`).
  The hill is therefore an ordinary `Ants`-faction body carrying its colony's team.
- The enemy mask excludes only the `Props` and `Strays` factions:
  `d[t] = ... c & ~(1 << t) & ~l & ~h` with `l = 1 << Props`, `h = 1 << Strays`
  (`:10595-10599`). It does not exclude the hill's faction.
- Generic target acquisition queries that mask and passes the nearest body on
  with no prop test: `N = e.findNearest(u, S, M, R, _, -1, L)` (`:6061`), then
  `Ft` selects `N` or a weighted candidate (`:4225-4316`). Neither filters
  `prop`.
- The strength/odds sum `zt` likewise walks the mask with no prop check
  (`:4356-4385`).

The prop-skipping predicates elsewhere are ability-specific, not acquisition:
the Necromancer's evade scan (`:18663`), frog prey (`:19901`), a throw/grab
validity (`:17689`), plague and ice grip. Hills are also deliberately handled
as damageable bodies: an arrow puncture damages the hill (`:3864-3877`), the
trample special-cases it (`:21496`, `:21710`), and the kill report excludes it
from the giant-slayer check (`:9177`).

Conclusion: hills are targetable. The no-grid prop filter was the wrong path,
so it is removed rather than the grid path being narrowed.

## Production change

`src/sim/combat.rs`:

- `:25` no longer skips `v.is_prop()` in the no-grid loop.
- `:16-18` documents the rule and its bundle citations.

Nothing else changed. The grid path was already correct.

## Tests

All tests call the production `nearest_enemy`; `both_paths` runs it on one world
first without a grid, then calls `World::rebuild_grid` and runs it again
(`src/sim/combat.rs:95-101`).

- `an_enemy_hill_is_the_same_nearest_enemy_with_and_without_the_grid`: an enemy
  hill at 30 px beats a real enemy at 60 px, and both paths return the hill.
- `a_hill_of_the_own_team_is_never_an_enemy`: a same-team hill is skipped and
  both paths return the real enemy.
- `a_farther_hill_does_not_beat_a_nearer_enemy`: order control, both paths
  return the nearer real unit.
- The existing `nearest` test is unchanged.

`wc -l src/sim/combat.rs` = `137`.

## Fail-on-old, sequential

1. Original file, before any edit: `88` lines,
   sha256 `c0f27ec24f0951b0ee7d98a6f3f80ff58e8fe343c91587013cf2c08aebe30fc7`.
   It was copied to a temp backup with the same hash.
2. With the old filter still in place and only the new tests added,
   `cargo test --lib sim::combat::tests` exited `101`:

   ```
   thread 'sim::combat::tests::an_enemy_hill_is_the_same_nearest_enemy_with_and_without_the_grid' panicked at src/sim/combat.rs:116:9:
   assertion `left == right` failed
     left: (Some(2), Some(1))
    right: (Some(1), Some(1))
   ...
   test result: FAILED. 3 passed; 1 failed; 0 ignored; 0 measured; 1863 filtered out
   ```

   `left` is the no-grid answer (the real unit) and `right` the grid answer
   (the hill): the defect reproduced exactly.
3. The original was restored from the backup and re-hashed: both files
   `c0f27ec24f0951b0ee7d98a6f3f80ff58e8fe343c91587013cf2c08aebe30fc7`,
   `88` lines, byte-identical.
4. The fix was then applied and the same filter ran green: exit `0`,
   `4 passed; 0 failed`.

## Targeted runs (raw logs, no filter piped into a test run)

- `cargo test --lib sim::combat` - 4 passed.
- `cargo test --lib sim::ai` - 24 passed.
- `cargo test --lib sim::battle` - 159 passed, 3 ignored.
- `cargo test --lib sim::determinism` - 1 passed.
- `cargo fmt --check` - exit 0.

The determinism test passes, so the golden trajectory is unchanged and no
re-record was needed.

## Changed files

- `src/sim/combat.rs` - the one-line filter removal, the doc note, and the tests.
- `docs/reports/2026-12-22-final-sweep-nearest-enemy.md` - this report.

Pre-existing and untouched: `docs/reports/2026-12-14-hud-pass.md` (modified),
`crops/` (untracked), and the sweep report and brief (untracked).

## Report accuracy

No factual error found in finding 6: the cited lines (`:21`, `:57`), the hill
being a live unit with a team, and the "not settled" caveat all match the tree.
The one imprecision worth recording is that the bundle's exclusion is by
*faction* (`Props`), not by the `prop` flag, which is why the `Ants`-faction hill
stays targetable.

## Left to the coordinator

- Full gate / `scripts/gate.sh` was not run, per the brief.
