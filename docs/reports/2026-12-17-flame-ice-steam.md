# 2026-12-17: flame cracks live ice and raises Steam

Implementation of `docs/briefs/2026-12-17-flame-ice-steam.md`. One tree, no
worktree, branch `fix/flame-ice-steam`. No commit, push, tag, PR, gate, GUI
launch or capture was run in this lane. No existing report, brief, asset or
unrelated source file was touched.

## 1. Bundle behavior and production summary

The flame `ct` path has a live-ice arm the port never called at `0f58b24`:

- `c3:3587-3588`: `t.ice.cells > 0 && t.ice.harm(...)`.
- `c3:3591`: reach is `P.d(1 - life/maxLife) * scale`, that is `age * scale`.
- `c3:3592`: damage is `0.9 * scale * dt`.
- `c3:1350`: the bundle omits `harm`'s fifth argument (`arguments[4]`), so
  `minFactor` defaults to `1`; the port has no default and takes `1.0`.
- `c3:3594`: `t.rng.next() < 3 * dt` gates one puff.
- `c3:3595`: `t.puffs.add(r, c, -Math.PI / 2, 0.8, t.time, m.a.Steam)`, that is
  one size-`0.8` Steam puff at `-PI/2`, no sound.

`src/sim/projectile_flame.rs::step` now computes `age` before the deep-water
arm, keeps its expression byte-identical, and calls `w.ice.harm(from, age *
p.scale, 0.9 * p.scale * dt, 1.0)` before the deep-water block. On a hit and a
passing roll it records one `DustKind::Steam` request through `w.dust.add` at
`from`, `-PI/2`, size `0.8`. The roll is the first sim draw in `step` and
precedes the deep-water roll (`c3:3600`), so RNG order is unchanged for every
landed behavior. Four named constants carry the extracted numbers:
`ICE_HARM_DAMAGE_FACTOR`, `ICE_HARM_STEAM_CHANCE_PER_S`,
`ICE_HARM_STEAM_SIZE`, `ICE_HARM_MIN_FACTOR`.

No other production file changes. All landed flame and arrow behavior stays:
halving once after the hit loop, the push gate and `hp > 0` guard, the unscaled
push vector, `radius + j` reach, kindle arguments and wander, per-tick
multi-hit with one halving, and deep-water steam. No follow-on slice was
implemented.

Render-side reconciliation: `src/battle/effects/terrain.rs:52-56` already emits
a periodic size-`0.8` render `Puff::Steam` for a unit standing on ice, sampled
every 12 ticks (`spawn.rs:10`). The new sim-side dust is the faithful
`c3:3595` trigger. A flame under such a unit can now feed both pools, one sim
request and one render puff. The render helper is deliberately untouched here;
reconciling it is a separate capture-gated wave. This is recorded in `PARITY.md`
row 4 and section 3.

## 2. Tests

New `src/sim/projectile_flame_ice_tests.rs`, hooked in `projectile_flame.rs`
beside the seven existing flame test modules. Fixture: one `Projectile` at an
exact cell centre `(404, 300)`, an ice footprint at the same point rebuilt with
`w.rebuild_water()`, and a dry control with no terrain. The ice-only field keeps
`depth_at` at zero, so no deep-water steam can contaminate the ice roll. Every
expected value is a local oracle, not a production constant.

Three deterministic tests:

1. `live_ice_cracks_and_raises_steam_on_the_roll`: ice hp at the tick start
   point falls below `ICE_HP`, one `DustKind::Steam` of size `0.8` at `-PI/2` is
   written at the start point, no sound is emitted, and the flame loses only the
   ordinary `dt` of life.
2. `ice_cracks_but_stays_silent_when_the_roll_misses`: hp still falls, no puff.
3. `a_dry_flame_leaves_ice_alone_and_stays_silent`: no puff, no sound, ordinary
   life step.

Results (unpiped):

```text
cargo test projectile_flame
running 21 tests
test result: ok. 21 passed; 0 failed; 0 ignored; 0 measured; 1587 filtered out; finished in 0.00s

cargo test projectile_flame::ice_tests
running 3 tests
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 1605 filtered out; finished in 0.00s
```

All 18 pre-existing flame tests stay green with no assertion relaxed. The dry
and deep-water steam tests are unchanged. `cargo fmt` then `cargo fmt --check`
both exited 0.

## 3. Fail-on-old evidence

Old-behavior production was taken verbatim from `git show
0f58b24:src/sim/projectile_flame.rs` and the `#[cfg(test)]` test hook was
appended so the new module still compiles. No other file was reverted. Targeted
run against that state:

```text
running 3 tests
test sim::projectile_flame::ice_tests::a_dry_flame_leaves_ice_alone_and_stays_silent ... ok
test sim::projectile_flame::ice_tests::ice_cracks_but_stays_silent_when_the_roll_misses ... FAILED
test sim::projectile_flame::ice_tests::live_ice_cracks_and_raises_steam_on_the_roll ... FAILED

---- sim::projectile_flame::ice_tests::ice_cracks_but_stays_silent_when_the_roll_misses stdout ----
thread 'sim::projectile_flame::ice_tests::ice_cracks_but_stays_silent_when_the_roll_misses' (57135258) panicked at src/sim/projectile_flame_ice_tests.rs:123:5:
ice hp did not fall

---- sim::projectile_flame::ice_tests::live_ice_cracks_and_raises_steam_on_the_roll stdout ----
thread 'sim::projectile_flame::ice_tests::live_ice_cracks_and_raises_steam_on_the_roll' (57135259) panicked at src/sim/projectile_flame_ice_tests.rs:86:5:
ice hp 1 did not fall

test result: FAILED. 1 passed; 2 failed; 0 ignored; 0 measured; 1605 filtered out; finished in 0.00s
error: test failed, to rerun pass `--lib`
Exit code: 101
```

Checksums (`shasum -a 256`):

```text
963934df180d136a18657286f6f8253179755d7816e6b978b5f33d35e9edbf9d  0f58b24 original production
ab03be2378e8ff95ca1b32339fd8635ba8777d36ac983d9ab0269e68197c80c8  patched production before fail-on-old
e6146dced9a59299ac3de42f5aa279388e466b7bab01364a833d5df73624ee62  temporary old-behavior file (old source plus test hook)
ab03be2378e8ff95ca1b32339fd8635ba8777d36ac983d9ab0269e68197c80c8  restored production after fail-on-old
```

Production was restored byte-identically and the post-restore targeted run was
green (3 passed). `cargo fmt --check` was clean after restore. No temporary
file was left in the repo.

## 4. PARITY wording and scripted counts

`PARITY.md` row 4 (section 2) now cites `projectile_flame.rs:1-191` and the new
`projectile_flame_ice_tests.rs`, and records the landed harm, `minFactor`, roll,
puff, RNG order and test coverage. Section 3 row 4 records the same landed
behavior and keeps the row `differs` (accepted divergence) because the
render-side periodic ice steam helper still approximates the same visual and
was not altered. No status, bucket or deferred-arm name moved; `Open: none`
stays.

Script check after the edits (awk over `PARITY.md`, section 2 table rows and
section 3 bucket text before any colon):

```text
rows=124 match=81 differs=36 missing=1 invented=6
accepted divergence=23 accepted by the rule=10 deliberate addition=4 section3=37
```

## 5. Performance notes

One additional `IceField::harm` call per flame tick. The port implementation
early-returns when `cells == 0` or `damage <= 0`, but otherwise walks the whole
lattice, so on an 800x600 map with the 8 px tile that is about 7500 cell visits
per tick. The flame lives about 0.4 s from spawn, so the added work is bounded
and short-lived. One RNG draw is spent only when `harm` hits, and one dust slot
is written only when the roll passes. No allocation, new state field, asset or
sound source is introduced. `age` moved earlier without changing its arithmetic.
The new test module is `#[cfg(test)]`-only and compiles out of the release
build.

## 6. Factual errors, drift and deviations found

1. Brief line 14 says the checkout was at `0f58b24`. At lane start the branch
   was `fix/flame-ice-steam` at `7239b2be` (the feasibility-8 report commit),
   whose parent is `0f58b24`. The production source matched `0f58b24` exactly
   (checksum above), so the fix and fail-on-old base are the intended commit.
   This is branch drift, not a behavior error in the brief.
2. Feasibility-8 section 2 rank 1 proposes a "Water + Ice terrain" fixture.
   Water is not needed: `c3:3587` gates only on `t.ice.cells > 0`. Adding water
   would also let the deep-water arm fire once an ice cell cracks, because
   `depth_at` reads water where the sheet is broken, which would mix two Steam
   sources into one fixture. An ice-only field at an exact cell centre was used
   instead. This is a fixture refinement, not a factual error.
3. Feasibility-8 section 3 estimates "about 8 changed production lines" and a
   "~70-line test module". Actual: 191 lines of production including comments
   and the test hook, and 142 lines of tests with the full `Projectile` fixture.
   Both stay under the 200-line cap; the estimates were low.
4. Feasibility-8 section 3 asks for an unpiped `scripts/gate.sh` log. Brief line
   23 forbids the full gate and assigns it to the coordinator. The gate was not
   run here; only targeted tests and fail-on-old were run.
5. No other factual error was found. The brief's core claim (missing
   `IceField::harm` call), the bundle line numbers, the reach and damage
   arguments, the `minFactor` default, the roll rate, the puff size and angle,
   and the RNG ordering note all check out against `c3e6031.pretty.js` and the
   source at `0f58b24`.

## 7. Line caps

```text
191 src/sim/projectile_flame.rs
142 src/sim/projectile_flame_ice_tests.rs
```

Both are at or below 200 lines. `PARITY.md` and this report are documents and
are not subject to the source-file cap.

## 8. Gate hand-off

This lane did not run `scripts/gate.sh` or `cargo test` across the whole tree; it
stopped at targeted tests, `cargo fmt`, `cargo fmt --check`, the fail-on-old proof
and scripted PARITY counts. The coordinator ran `scripts/gate.sh` in the main
session after the lane stopped: `FLAME_ICE_STEAM_GATE_EXIT=0`, `FMT_OK`. All three
`test result:` lines from `/tmp/bd-flame-ice-steam-gate.log`:

- `test result: ok. 1591 passed; 0 failed; 17 ignored; 0 measured; 0 filtered out; finished in 246.39s`
- `test result: ok. 48 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 45.09s`
- `test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s`

Files changed: `src/sim/projectile_flame.rs`, `src/sim/projectile_flame_ice_tests.rs`
(new), `PARITY.md`, this report.
