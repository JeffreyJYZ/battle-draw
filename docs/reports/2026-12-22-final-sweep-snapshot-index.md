# Final sweep: snapshot/world index mismatch for hit flash and squash

Date 2026-12-22. Branch `fix/final-sweep-snapshot-index`, one tree, no worktree. Fixes finding 3
of `docs/reports/2026-12-22-final-defect-sweep-main.md`.

## Production summary

`Snapshot::rebuild` publishes every non-prop unit and skips props (the AntHill is a prop, pushed
into `World::units` by `hill::spawn_hill`). The presentation arrays (`Effects::flash`,
`was_hp`, `squash`) are written by world index from `w.units[i]`, but the field read them by
snapshot row `i`, so once a hill sat ahead of the units every later body's flash and squash
landed on its neighbour and the intended unit never flashed.

The fix keeps the two index spaces apart:

- `Snapshot` gains `unit_world: Vec<usize>`, index-parallel to `units`, filled in
  `rebuild` with each row's `World::units` index. `Snapshot::world_index(i)` reads it, and
  falls back to `i` for a hand-built snapshot with no map (which, having no props, is exact).
- `battle::field` resolves `wi = snap.world_index(i)` once per row and reads
  `e.flash_of(wi)` and `e.squash_of(wi)`. `snap.motion.get(i)` stays by row, since the motion
  rows are already parallel to `units`.

No struct field was added to `SnapUnit`/`SnapHill`/`SnapMotion`: they are built by exhaustive
literals elsewhere, and `Snapshot` is always built with `..Snapshot::default()`, which is the
established route for new parallel rows (`src/sim/snapshot_motion.rs:1-8`).

## Changed files

- `src/sim/snapshot.rs`: the `unit_world` field and `world_index` accessor.
- `src/sim/snapshot_rebuild.rs`: clear and push the map alongside `units`.
- `src/battle/field.rs`: read flash and squash through the world index.
- `src/battle/effects/mod.rs`: register the new test module.
- `src/battle/effects/world_index_tests.rs` (new): the tests below.

## Tests

`src/battle/effects/world_index_tests.rs`:

- `the_snapshot_drops_the_hill_but_keeps_the_world_index`: a world with a hill then a Slime
  publishes one unit row, one hill, and `unit_world == [1]`.
- `the_drawn_body_flashes_from_its_world_slot_not_its_row`: renders a row whose world unit is 1
  through `field::shape`; setting `flash[1]` brightens the drawn fills, setting `flash[0]` (the
  hill's slot) leaves them byte-identical to the unflashed frame.
- `the_drawn_body_squashes_from_its_world_slot_not_its_row`: the same for `squash`, measured on
  the drawn ink box (wider and flatter at `1.22` from slot 1, unchanged from slot 0).
- `a_prop_free_snapshot_maps_every_row_to_itself`: a prop-free world maps `[0, 1]`, and a
  snapshot with no map falls back to the row.

The flash and squash tests drive the production path: `Snapshot::rebuild`, `Effects::update`'s
own writes are represented by the same `flash`/`squash` slots the emitters fill, and
`field::shape` does the lookup. They are not a re-implementation of the mapping.

## Fail-on-old

Production read reverted to the old row index (`let wi = i;` in `src/battle/field.rs`), all else
unchanged, then restored from a byte-identical copy.

sha256 of `src/battle/field.rs`, before revert and after restore (identical):

```
069852e38b65964af8180a0f6ccfa830e5859b69f2ffd2f9e06c7c9aa40ec9f5
```

Red output (`cargo test --lib world_index`):

```
test battle::effects::world_index_tests::the_snapshot_drops_the_hill_but_keeps_the_world_index ... ok
test battle::effects::world_index_tests::a_prop_free_snapshot_maps_every_row_to_itself ... ok
test battle::effects::world_index_tests::the_drawn_body_squashes_from_its_world_slot_not_its_row ... FAILED
test battle::effects::world_index_tests::the_drawn_body_flashes_from_its_world_slot_not_its_row ... FAILED

---- battle::effects::world_index_tests::the_drawn_body_squashes_from_its_world_slot_not_its_row stdout ----

thread 'battle::effects::world_index_tests::the_drawn_body_squashes_from_its_world_slot_not_its_row' panicked at src/battle/effects/world_index_tests.rs:89:5:
the landing did not widen the drawn body

---- battle::effects::world_index_tests::the_drawn_body_flashes_from_its_world_slot_not_its_row stdout ----

thread 'battle::effects::world_index_tests::the_drawn_body_flashes_from_its_world_slot_not_its_row' panicked at src/battle/effects/world_index_tests.rs:68:5:
assertion `left != right` failed: the hit unit's flash never reached the drawn body

test result: FAILED. 2 passed; 2 failed; 0 ignored; 0 measured; 1860 filtered out
```

The two map-only tests stay green on old code, as they assert the published map rather than
its use; the two drawn-path tests are the ones that catch the bug.

## Golden / determinism

`sim::determinism_tests::golden_trajectory_is_the_same_on_every_platform` passed. The change
touches only the render-facing `Snapshot`, not sim state, so the digest is unchanged and was not
re-recorded.

## Targeted runs (raw, after restore)

- `cargo test --lib world_index`: 4 passed.
- `cargo test --lib snapshot`: 15 passed.
- `cargo test --lib field`: 73 passed, 2 ignored (bench).
- `cargo test --lib view`: 25 passed.
- `cargo test --lib golden_trajectory`: 1 passed.
- `cargo fmt --check`: clean.

## Line counts (`wc -l`)

```
184 src/sim/snapshot.rs
198 src/sim/snapshot_rebuild.rs
199 src/battle/field.rs
161 src/battle/effects/mod.rs
127 src/battle/effects/world_index_tests.rs
```

All changed and new files are within 200 lines.

## Notes on the sweep report

Finding 3 matches the current source: the prop skip, the world-index writes in
`spawn::hits`/`squash::update`, and the row-index reads in `field.rs` all reproduce. One
precision point, not an error: `field.rs:146` (`motion.get(i)`) is a snapshot-side array already
parallel to `units`, so it is correctly by row and is not part of the mismatch; only
`flash_of(i)` and `squash_of(i)` were wrong. No factual error found in finding 3.

## Left to the coordinator

The full gate (`scripts/gate.sh`) was not run, per the brief; CI/coordinator should run it.
No commit or push was made.
