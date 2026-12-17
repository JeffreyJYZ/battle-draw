# 2026-12-17 — arrow deep-water landing Splash and puff

Implementation of `docs/briefs/2026-12-17-arrow-water-splash.md`, the bounded
rank-1 slice recommended by `docs/reports/2026-12-17-next-slice-feasibility-7.md`.
One tree, no worktree, no commits, pushes, tags or PRs. No full gate: that is the
coordinator's step.

## 0. Factual checks and errors

1. **Brief error, line 13:** it says the branch is `fix/arrow-water-splash` at
   `91f50df`. The branch is correct, but HEAD is `58ae1b9` (`docs: seventh
   residual slice feasibility`), a docs-only commit on top of `91f50df`.
   `git diff --stat 91f50df..HEAD` lists only the feasibility brief and report.
   `git show 91f50df:src/sim/projectile_arrow.rs | shasum` and
   `shasum src/sim/projectile_arrow.rs` both printed
   `e453b208b9001a0a59ab30e6679cb492609d26b6` before any edit, so production
   sources are byte-identical at the pinned commit and at HEAD. Fail-on-old
   therefore reverts the old landing branch in this tree rather than checking
   out `91f50df`.
2. Bundle citations check out. `c3:3907` is the `water.cells > 0 &&
   depthAt(n,o) >= K.d` gate; `c3:3908` emits `r ? X.d.Splash : X.d.ArrowHit`
   at `r ? 0.6 : 0.5`; `c3:3910` adds one
   `puffs.add(n, o, -Math.PI / 2, 0.6, t.time, m.a.Splash)`.
   `c3:3822-3834` is the arrow's age-to-final-point path. The report's quoted
   0.6/0.5, `-PI/2` and puff size are exact.
3. Source facts check out: `World::depth_at` (`src/sim/world_lattices.rs:59-65`)
   reads the union water field, returning 0 where the grid has no cell, so the
   port's `>= DEEP_LEVEL` gate subsumes the bundle's `water.cells > 0` check;
   `DEEP_LEVEL` is 0.75 (`src/sim/terrain_mask.rs:34`). `water_fx::splash_puff`
   (`src/sim/water_fx.rs:50-53`) records one `DustKind::Splash` request and
   splats the ripple through `splash`. `Events::emit_source` (`src/audio/events.rs:92`)
   takes magnitude as its second argument, matching the bundle's sound size.
4. No other factual error found in the brief or feasibility-7 report.

## 1. Production change

`src/sim/projectile_arrow.rs`, the final `else` branch of `ft` (`:99-123`):

- Gates on `w.depth_at(at) >= super::terrain_mask::DEEP_LEVEL`.
- Deep water: emits `Sfx::Splash` at magnitude `0.6` through the same
  `w.sounds.emit_source` call, then records one size-`0.6` Splash puff at
  `-PI/2` with `water_fx::splash_puff`, which also splats the water ripple.
- Dry ground: keeps `Sfx::ArrowHit` at `0.5`, unchanged byte-for-byte in
  behaviour, and records no puff.
- Named constants `DEEP_SPLASH_SIZE` and `DRY_LANDING_SIZE` hold the two
  magnitudes. No RNG draw, no new state, no field or ordering change. The
  stuck-arrow decal (`c3:3911`), 50 % mine arm (`c3:3912`) and oil ignition
  (`c3:3913`) stay deferred.

The body-hit and prop/Barrel branches, the perch/blind arms and projectile
removal are untouched.

## 2. Tests and targeted results

New `src/sim/projectile_arrow_landing_tests.rs` (118 lines), hooked from
`projectile_arrow.rs` beside its own logic. It drives the production `step`
with a zero-velocity arrow whose life is already spent, no units and no props,
over one deep Water terrain. Local oracle constants `0.6`/`0.5` are used, not
the production constants, so a size change fails the test.

- `a_deep_water_landing_splashes_with_a_puff_and_ripple`: one Splash event at
  size `0.6`, one `DustKind::Splash` request at the landing point with size
  `0.6` and angle `-PI/2`, and a positive ripple peak after one water step.
- `a_dry_landing_keeps_arrow_hit_and_raises_no_puff`: one `ArrowHit` at `0.5`
  and no puff.

`cargo fmt` exit 0. Targeted runs (unpiped into files, then read):

- `cargo test landing_tests`: exit 0,
  `test result: ok. 12 passed; 0 failed; 0 ignored; 0 measured; 1585 filtered out`.
  Both new tests are in that filter and pass.
- `cargo test projectile_arrow`: exit 0,
  `test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 1595 filtered out`.
- `cargo test projectile_path_tests`: exit 0,
  `test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 1591 filtered out`.
  The two existing arrow path tests stay green with no assertion relaxed.

The test profile emitted seven pre-existing unused-import/unused-variable
warnings in unrelated modules; none is in either changed file.

## 3. Fail-on-old proof

Fixed `src/sim/projectile_arrow.rs` was saved to a private scratch dir and
hashed before any swap:

```text
b4b821bb064c32cc3889c4af968fac63403c81c7  projectile_arrow.rs (fixed, before)
```

Only the final `else` branch was reverted to the `91f50df` behaviour (emit
`ArrowHit` at `0.5`, no puff, no depth gate); the new constants and test hook
were kept so the new test compiled against old logic. `cargo test
a_deep_water_landing_splashes_with_a_puff_and_ripple > .../fail-on-old.log 2>&1;
echo OLD_TEST_EXIT=$?` gave `OLD_TEST_EXIT=101`:

```text
test sim::projectile_arrow::landing_tests::a_deep_water_landing_splashes_with_a_puff_and_ripple ... FAILED
... panicked at src/sim/projectile_arrow_landing_tests.rs:69:5:
assertion `left == right` failed: deep landing did not splash
  left: Some("ArrowHit")
 right: Some("Splash")
test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 1596 filtered out; finished in 0.00s
```

The old build also warned that both new constants were unused, which confirms
the landing branch was the only reverted code. Production was then restored
from the saved fixed copy. `shasum -c <fixed-hash>` printed `OK` and the
in-tree hash printed the same `b4b821bb064c32cc3889c4af968fac63403c81c7`, so
no old logic remains.

A post-restore `cargo test projectile_arrow` (exit 0) confirmed both tests
green again:

```text
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 1595 filtered out
```

## 4. PARITY wording and scripted counts

Only row 4 (section 2 and its section 3 bucket) was edited. Its "Ours"
citation now includes `projectile_arrow.rs:1-135`, `water_fx.rs:40-53` and
`projectile_arrow_landing_tests.rs`; both row 4 entries record the landed
deep-water Splash/puff with `c3:3907-3910`, and the deferred list now names
the 50 % mine arm (`c3:3912`) alongside the existing stuck-arrow decal and oil
arms. Row 58 is untouched: the mine arm it would record is deferred by this
brief, and no rank-2 behaviour landed. Row 4 stays `differs` / accepted
divergence; **Open: none** is unchanged.

Awk over the final `PARITY.md`, section 2 table rows by status and section 3
rows by bucket text before any `:` suffix, header and separator lines excluded:

```text
rows=124 match=81 differs=36 missing=1 invented=6
buckets=37 divergence=23 byrule=10 addition=4
```

The first count attempt printed `buckets=38` because a lone `|` separator line
in section 3 was counted as a row; the corrected script requires at least five
pipe-split fields. The required counts are unchanged.

## 5. Performance notes

The landing branch adds one `depth_at` grid lookup and, only on a deep-water
landing, one fixed-size sound event and one `Dust::add` plus one ripple splat.
Dry landings and body/prop hits take the same path as before. No allocation,
no RNG draw, no new field and no per-frame work: the cost is one expired
projectile, not a frame.

## 6. Gate

The full gate (`scripts/gate.sh`) ran in the main session after the lane stopped:
`ARROW_SPLASH_GATE_EXIT=0` with `cargo fmt --check` clean. All three `test result:`
lines from `/tmp/bd-arrow-water-splash-gate.log`:

- `test result: ok. 1580 passed; 0 failed; 17 ignored; 0 measured; 0 filtered out; finished in 93.36s`
- `test result: ok. 48 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 35.55s`
- `test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s`

## 7. Changed files

- `src/sim/projectile_arrow.rs` — 135 lines (<=200).
- `src/sim/projectile_arrow_landing_tests.rs` — new, 118 lines (<=200).
- `PARITY.md` — row 4 wording in sections 2 and 3 only.
- `docs/reports/2026-12-17-arrow-water-splash.md` — this report.

No existing report or brief was touched.
