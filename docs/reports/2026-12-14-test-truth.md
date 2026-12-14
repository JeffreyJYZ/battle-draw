# 2026-12-14 — tests that cannot fail

Audit of `src/**` test modules, read-only, no cargo run. 1410 `#[test]` functions counted.

## Findings (ranked by load-bearing behaviour)

1. `src/ui/stats_tests.rs:84-101` — `the_stats_block_draws_the_frame_instance_count`
   Mechanism: `drawn` is read from `state.editor.debug_stats.drawn()` and the assertion is
   `lines[2].contains(&format!("draw {drawn}"))`, so the expected string is built from the
   same value the production path reads. Deleting `lines()`'s draw formatting would fail it,
   but a `drawn()` that always returns one fixed number would still pass.
   Rewrite: render one frame in the test, take `n = rt.instances.len()`, and assert
   `lines[2].contains(&format!("draw {n}"))` against that independent count.

2. `src/ui/stats_tests.rs:64-71` — `the_frame_metre_smooths_with_the_reference_weight`
   Mechanism: `assert!((st.fps() - 1e3 / st.frame_ms()).abs() < 1e-3)` checks `fps()` against
   its own definition, so the assertion cannot catch a wrong `fps()`.
   Rewrite: assert `st.fps()` against `1e3 / 16.7` at rest (or against a value computed before
   calling `sample_frame`), so the formula is checked against an independent number.

3. `src/sim/stats_lines_tests.rs:23-31` — `the_counters_start_at_zero`
   Mechanism: asserts `StatsCounters` default fields are zero. That is the derived `Default`,
   not a production behaviour; it cannot fail unless `Default` itself is broken.
   Rewrite: drive one shot through the sim (`damage::apply` / a real tick) and assert the
   matching counter moved, so the increment path is exercised.

## Rejected candidates (and why)

- `src/sim/determinism_tests.rs:90` golden trajectory — deliberate cross-platform pin with a
  recorded digest, attribution and re-record instructions. Not a finding.
- `src/sim/records_tests.rs` — records flow through `KillLog`/`damage::apply`; production path
  would have to break for them to fail.
- `src/battle/hud/counts_tests.rs` — `counts()` vs a hand-built `Snapshot`, independent
  expected vectors.
- `src/sim/fmath_tests.rs` — hardcoded musl bit patterns; a swapped shim would fail them.
- `src/sim/snapshot_tests.rs` — rebuild assertions check real published rows.
- `src/ui/stats_tests.rs:24-35` (line count / prefixes) — structural shape of `lines()`, not
  a tautology; would fail if `lines()` dropped a row.
- `src/demo_stats_tests.rs` — compares an independently rendered instance count to the printed
  figure and requires it to differ from the closed-block frame.
- `src/editor/editor_counts_tests.rs` — editor counts vs spawned counts across two independent
  code paths.
- `src/editor/terrain_preview_tests.rs` — `stroke_sprites` vs `spawn_terrain`, two functions.

## Closing judgement

Of ~1410 tests, three are suspect in the stats/readout area and the rest I read exercise a
production path that would have to be deleted or broken for the test to fail. The suite is
substantially real, but the stats block's own tests are the one place where a number is
checked against itself.

## Coordinator's check

The audit's closing line overstates its first finding, and its own rejected list contains the counter-example:
`src/demo_stats_tests.rs:37` renders the capture frame, reads `rt.instances.len()`, parses the printed figure out
of the draw line, compares them, and requires the figure to differ from the closed-block frame. That is the
independent check of the number's provenance, so `stats_tests.rs:84` is a formatting companion to a real test
rather than "a number checked against itself" in isolation.

Findings 2 and 3 stand as weak tests, but they are trivial rather than load-bearing: `fps()` against its own
definition and a derived `Default` of zeros can never fail, and both are one independent expected value away from
being real.

One artefact: the lane's report arrived with raw generation tokens after its final line (`<|end|>…` fragments);
trimmed before this file was committed.
