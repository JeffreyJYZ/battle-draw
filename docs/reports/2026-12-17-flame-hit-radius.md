# 2026-12-17 — flame hit radius without grid query padding

Implementation of `docs/briefs/2026-12-17-flame-hit-radius.md`, the bounded rank-1
slice named by `docs/reports/2026-12-17-next-slice-feasibility-6.md`. One tree,
no worktree. Base `676f227` (current branch `fix/flame-hit-radius` at `39ec4dc`
differs from that commit only by two untracked documentation files, so the
source tree is byte-identical to the pinned base). No commit, push, tag, PR,
GUI launch or probe was made.

## 1. Bundle lines checked

Read from `docs/research/assets/c3e6031.pretty.js` (`c3`), lines 3605-3669:

- `c3:3612`: `j = Object(P.d)(1 - p.life[e] / p.maxLife[e]) * p.scale[e]`
  (clamped age scaled by the projectile scale).
- `c3:3613`: `T = w.h + j + 5`. The `+5` is part of `T` only.
- `c3:3619-3626`: `T` expands the cell scanning window
  (`n.cellY(min(c,f) - T) .. n.cellY(max(c,f) + T)`, same for `cellX`).
- `c3:3642-3643`: `M = y[n] + j` and the hit test
  `!(x*x + S*S >= M*M)`. There is no `+5` in the hit radius.

So the bundle uses the `+5` solely to make sure the grid query covers the
reach; the reach itself is `radius + j`. The brief's line 7 and the
feasibility's §2 rank-1 citations are correct.

## 2. Production change

`src/sim/projectile_flame.rs`:

- Removed `pub(super) const QUERY_PAD: f32 = 5.0;` (was line 25).
- Changed the hit reach from `let extra = age * p.scale + QUERY_PAD;` to
  `let extra = age * p.scale; // c3:3642-3643: radius + j, no +5` (was line 70).
  `age` is the clamped `1 - life/max_life`, so this is exactly `j` from
  `c3:3612` and the reach passed to `first_flammable_hit` is `radius + j`.
- Corrected the module header: the reach line now reads
  `hit reach = radius + clamp(1 - life/maxLife)*scale // 3612, 3642`, with a
  second line recording that `+5` bounds only the grid-cell window `T`
  (`c3:3613`, `:3619-3626`).
- Added the `#[cfg(test)]` hook for `projectile_flame_reach_tests.rs` beside
  the three existing flame test modules.

`src/sim/projectile_hit.rs` is byte-identical: `first_flammable_hit` still
computes `u.radius + extra` at line 80. Damage halving, the push predicate and
liveness guard, the unscaled push vector, the kindle arm, the sound choice and
the RNG draw order are untouched. No `QUERY_PAD` use survives anywhere else.
The port has no grid-cell scan at all: `first_flammable_hit` walks every unit
linearly, so there is no legitimate scan padding to retain. Nothing from the
deferred rank-2 (`wander = facing`) or rank-3 (multi-hit per tick) work was
implemented.

## 3. Test design and pin results

New `src/sim/projectile_flame_reach_tests.rs` (96 lines, `<= 200`), driven
through production `step`. A fresh flame has `j = 0`, so the fixture places
one Ant with its near edge `2` px inside or outside `radius + j`:

- `body_inside_bundle_hit_reach_is_hit`: gap `-2`, the body takes the full
  original damage and `stats.hits` rises to 1.
- `body_in_former_five_px_pad_is_not_hit`: gap `+2`, which lies inside the old
  padded band because `2 < 5`; HP, `stats.hits` and the flame's damage are all
  unchanged. `BUNDLE_GRID_WINDOW_PAD = 5.0` is a named local oracle from
  `c3:3613`, not a production constant, so the test compiles and goes red when
  the padded reach returns. No reach is hand-set and no production path is
  bypassed.

Targeted green run (`cargo test reach_tests > /tmp/bd-flame-reach-target.log`):

```text
running 2 tests
test sim::projectile_flame::reach_tests::body_in_former_five_px_pad_is_not_hit ... ok
test sim::projectile_flame::reach_tests::body_inside_bundle_hit_reach_is_hit ... ok
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 1585 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 48 filtered out; finished in 0.00s
```

`TEST_EXIT=0`. `cargo fmt` and `cargo fmt --check` both succeeded.

The first full gate exposed one existing fixture that depended on the removed
pad: `src/sim/projectile_path_tests.rs:79-80` put the Ant's near edge 4.8 px
past the damped flame endpoint, a distance reachable only with `extra = 5`.
The fixture Ant was moved from x=140 to x=134, so its near edge is now 1.2 px
inside `radius + j`; the assertion `w.units[1].hp < hp` was not relaxed or
removed. Targeted green run after that fixture edit
(`cargo test flame_damps_velocity_and_hits_a_flammable_body >
/tmp/bd-flame-path-target.log`):

```text
running 1 test
test sim::projectile_path_tests::flame_damps_velocity_and_hits_a_flammable_body ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1586 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 48 filtered out; finished in 0.00s
```

`TARGET_EXIT=0`. The first gate's only failure was this fixture; no other
test regressed.

## 4. Fail-on-old evidence

Production checksum before the temporary revert:

```text
c8295931cb3c426e9b45e4fb20012f3ca5607253dab18985d58f79e8fc5538e8  src/sim/projectile_flame.rs
```

Only the two reach lines were restored to their `676f227` form
(`QUERY_PAD = 5.0` re-added and `let extra = age * p.scale + QUERY_PAD;`), with
the new test and its hook left in place. `cargo test reach_tests` compiled and
ran (`FAIL_ON_OLD_EXIT=101`), from
`/tmp/bd-flame-reach-fail-on-old.log`:

```text
running 2 tests
test sim::projectile_flame::reach_tests::body_inside_bundle_hit_reach_is_hit ... ok
test sim::projectile_flame::reach_tests::body_in_former_five_px_pad_is_not_hit ... FAILED

---- sim::projectile_flame::reach_tests::body_in_former_five_px_pad_is_not_hit stdout ----
thread '...' panicked at src/sim/projectile_flame_reach_tests.rs:90:5:
assertion `left == right` failed: body in the padded band was hit
  left: 28.0
 right: 30.0

test result: FAILED. 1 passed; 1 failed; 0 ignored; 0 measured; 1585 filtered out; finished in 0.00s
error: test failed, to rerun pass `--lib`
```

The in-reach control stayed green on old; only the padded-band miss was red,
so the failure isolates the `+5` over-reach. Production was then restored to
the fixed form and the checksum re-read:

```text
c8295931cb3c426e9b45e4fb20012f3ca5607253dab18985d58f79e8fc5538e8  src/sim/projectile_flame.rs
```

Checksums match exactly; no reverted production was left behind. `cargo fmt
--check` still passes on the restored tree.

## 5. PARITY wording and scripted counts

`PARITY.md` row 4 (section 2) and the row-4 bucket entry (section 3) each gained
a `2026-12-17-flame-hit-radius.md` sentence: the hit reach is now `radius + j`
with no `+5`, the bundle's `+5` bounds only the grid-cell window `T`, and the
test pins the 2 px outside-reach band as a miss. The stale deferred-arm name
"flame cell-query padding" was removed from the section 3 bucket and from the
section 5 admitted-deferred list, with the removal dated and cited there. No
status moved: row 4 stays `differs` / accepted divergence, `Open: none` is
unchanged, and no count changed.

Awk over the final file (section 2 table rows for statuses, section 3 rows for
buckets, header and separator lines excluded, bucket text before any `:`
suffix):

```text
rows=124 match=81 differs=36 missing=1 invented=6
divergence=23 byrule=10 addition=4 total=37
```

This matches the required 124 rows, 81/36/1/6 and buckets 23/10/4 = 37.

## 6. Performance notes

The fix removes one float addition from a flame's per-tick reach calculation
and deletes one constant. It can only shrink the set of bodies that ignite, so
any kindle, push and sound work strictly decreases. RNG consumption is
unchanged (one `next_f32` for the kindle chance, then `fire::kindle`'s own
`range`), and no allocation, field, state or asset was added. The two new
tests are `#[cfg(test)]`-only and compile out of the release build.

## 7. Line caps and changed files

```text
133 src/sim/projectile_flame.rs
 96 src/sim/projectile_flame_reach_tests.rs
178 src/sim/projectile_path_tests.rs
247 PARITY.md
```

Both changed/new source files are under the 200-line cap. Changed files:

- `src/sim/projectile_flame.rs` (production fix, header comment, test hook)
- `src/sim/projectile_flame_reach_tests.rs` (new test module)
- `src/sim/projectile_path_tests.rs` (one flame fixture moved inside the true reach)
- `PARITY.md` (row 4, section 3 bucket, section 5 deferred list)
- `docs/reports/2026-12-17-flame-hit-radius.md` (this report)

## 8. Factual errors and caveats found

1. **Clarification, not an error in the brief:** brief line 8 and feasibility
   §2 rank 1 say to keep "any legitimate grid-window/cell query padding that
   scanning itself needs if present". The port has no grid-cell scan:
   `first_flammable_hit` (`projectile_hit.rs:67-84`) walks every unit linearly,
   and `wall_at` (`projectile_step.rs:172-176`) tests the endpoint only. There
   is therefore no scan padding to preserve and the `+5` removal is total.
2. The feasibility's line 118 calls `projectile_flame.rs` 129 lines; that was
   correct at the pinned base. It is 133 lines after this slice's header
   comment and test hook, still below the cap.
3. No other factual error was found in the brief or feasibility-6. In
   particular the `c3:3613` / `c3:3619-3626` grid-window reading, the
   `c3:3642-3643` hit radius, the `676f227` base identity and the PARITY
   counts all check out against the files.

## 9. Gate

`cargo fmt` and `cargo fmt --check` were run before the gate and both passed.

First background gate (`/tmp/bd-flame-hit-radius-gate.log`,
`GATE_EXIT=101`): `cargo fmt --check` and `cargo clippy` passed, `cargo test`
had one failure, `flame_damps_velocity_and_hits_a_flammable_body`, at
`projectile_path_tests.rs:88` ("a flammable body took no flame damage"). It was
the stale fixture described in section 3, not a production regression; the
fixture was moved inside the true reach and the assertion was kept.

Final background gate (`scripts/gate.sh > /tmp/bd-flame-hit-radius-gate2.log
2>&1; echo GATE_EXIT=$?`, `GATE_EXIT=0`) ran `cargo fmt --check`, `cargo
clippy`, `cargo test` and `cargo build --release` unpiped. All three
`test result:` lines:

```text
test result: ok. 1570 passed; 0 failed; 17 ignored; 0 measured; 0 filtered out; finished in 110.45s
test result: ok. 48 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 33.66s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

The release build finished in 16.68 s. Clippy's 10 lib and 1 bin warnings are
pre-existing (unused imports and mutable bindings in unrelated test and source
files); none comes from the changed or new files.
