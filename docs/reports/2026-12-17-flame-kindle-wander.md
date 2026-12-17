# 2026-12-17 — flame kindle re-aims burn wander

Implementation of `docs/briefs/2026-12-17-flame-kindle-wander.md`, the bounded
rank-2 slice named by `docs/reports/2026-12-17-next-slice-feasibility-6.md`.
One tree, no worktree. Base `ad3fd55` (current branch `fix/flame-kindle-wander`
at `ad3fd55`; `git status --short` showed only the untracked brief before this
report). No commit, push, tag, PR, GUI launch or probe was made.

## 1. Bundle lines checked and the brief's factual error

Read from `docs/research/assets/c3e6031.pretty.js` (`c3`), lines 11057-11083.
The relevant arm is inside `I`'s first-ignite branch:

- `c3:11071`: `u.burn[e] <= 0` gates the once-per-ignite work.
- `c3:11072-11079`: `stats.ignitions++` and the `Ignite` sound emit.
- `c3:11080`: `o.prop || (u.wander[e] = u.heading[e])`.
- `c3:11081-11082`: the jitter timer `r = n * rng.range(P, 1)` with `P = 0.5`,
  then `u.burn[e] < r && (u.burn[e] = r)`.

**Factual error in the brief (lines 7 and 9).** The brief calls this "kindle
sets `wander = facing` for prop bodies" and "first ignition sets prop `wander`
to `facing`". That is the opposite of the bundle. `o.prop || (assignment)` is
JavaScript short-circuit `||`: when `o.prop` is truthy the right side never
runs, so a prop **keeps** its wander; only a non-prop body has
`wander = heading` applied. The feasibility-6 report is correct: §1
(`:53-59`) says "non-prop bodies" and §2 rank 2 (`:83-95`) gives the gate as
`!w.units[i].kind.is_prop()` with the hill unchanged because it is a prop. I
implemented the verified non-prop rule and flagged the brief error rather than
coding the literal brief wording.

The port's `facing` is the bundle's `heading` (recorded in PARITY row 28: the
port keeps no separate `face`/`heading` pair), and `UnitKind::is_prop()`
(`unit_kind.rs:30-32`) is the port's `o.prop`, true only for `AntHill`.

## 2. Production change

`src/sim/fire.rs`, inside `kindle`'s `if was <= 0.0` branch (the port's
`u.burn[e] <= 0`), after the ignition counter and sound emit:

```rust
if !w.units[i].kind.is_prop() {
    w.units[i].wander = w.units[i].facing;
}
```

with a comment citing `c3:11080` and `unit_kind.rs:30`, and a matching line in
the module header. The `was <= 0.0` check is taken before the timer is applied
(`was` at `:124`, timer at `:125-127`), so it is exactly the bundle's
`u.burn[e] <= 0` gate. No new RNG draw was added: the `rng.range(KINDLE_MIN,
1)` at `fire.rs:123` stays in place and in order. Kindle chance and duration
(`2.5 * flammability`, `6.4 s` alight arm), damage halving, push predicate,
guard and vector, hit reach, and already-burning behaviour are untouched.
Rank-3 per-tick multi-hit and the full `alight`/arrow-kindled path remain
deferred. A new `#[cfg(test)]` hook loads `fire_kindle_wander_tests.rs` beside
`fire_tests.rs`.

## 3. Test design and pin results

New `src/sim/fire_kindle_wander_tests.rs` (112 lines, `<= 200`), five tests
driven through production `kindle` and `step_move::flee_goal`:

- `first_ignition_reaims_wander_to_facing_for_a_non_prop`: a flammable Ant is
  turned after `mk_unit` (wander 0, facing 1.4) so spawn equality cannot mask a
  no-op; asserts `wander == facing` and that the jitter timer still obeys
  `seconds * range(0.5, 1)`.
- `already_burning_body_keeps_its_wander`: re-kinds an alight body after it
  turns again; asserts wander is unchanged and `ignitions` stays 1.
- `prop_first_ignition_leaves_wander_untouched`: a hill (the only prop) with a
  wander sentinel different from facing keeps its wander and still ignites.
- `reaim_adds_no_rng_draw`: two same-seed worlds that differ only in facing
  produce identical burning timers, guarding the one-draw contract.
- `kindle_reaims_burn_wander_in_flee_goal`: control body has facing turned but
  wander left at spawn; subject has the same turn plus a first ignition. With
  no threat, target or water and `dt = 0`, the control's burn goal is x-dominant
  and the subject's is y-dominant. On old production the subject's wander stays
  0 and its goal matches the control, so this test isolates the consumer effect.

Targeted green run (`cargo test kindle_wander >
/tmp/bd-flame-kindle-wander-target.log`), `TARGET_EXIT=0`:

```text
running 5 tests
test sim::fire::kindle_wander_tests::prop_first_ignition_leaves_wander_untouched ... ok
test sim::fire::kindle_wander_tests::first_ignition_reaims_wander_to_facing_for_a_non_prop ... ok
test sim::fire::kindle_wander_tests::kindle_reaims_burn_wander_in_flee_goal ... ok
test sim::fire::kindle_wander_tests::already_burning_body_keeps_its_wander ... ok
test sim::fire::kindle_wander_tests::reaim_adds_no_rng_draw ... ok

test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 1587 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 48 filtered out; finished in 0.00s
```

## 4. Fail-on-old evidence

Production checksum before the temporary revert:

```text
8a412cc3b05aadaa14cc6b5c6852eaaf4b9ebc72c38f29ece7f8a3ec7b686424  src/sim/fire.rs
```

Only the six-line `if !is_prop` block was removed from `fire.rs`; the header
line, the test hook and all five tests stayed in place. `cargo test
kindle_wander` compiled and ran (`FAIL_ON_OLD_EXIT=101`), from
`/tmp/bd-flame-kindle-wander-fail-old.log`:

```text
running 5 tests
test sim::fire::kindle_wander_tests::reaim_adds_no_rng_draw ... ok
test sim::fire::kindle_wander_tests::already_burning_body_keeps_its_wander ... ok
test sim::fire::kindle_wander_tests::prop_first_ignition_leaves_wander_untouched ... ok
test sim::fire::kindle_wander_tests::kindle_reaims_burn_wander_in_flee_goal ... FAILED
test sim::fire::kindle_wander_tests::first_ignition_reaims_wander_to_facing_for_a_non_prop ... FAILED

---- sim::fire::kindle_wander_tests::kindle_reaims_burn_wander_in_flee_goal stdout ----
thread '...' (56060223) panicked at src/sim/fire_kindle_wander_tests.rs:107:5:
assertion failed: (w.units[subject].wander - 1.4).abs() < 1e-6

---- sim::fire::kindle_wander_tests::first_ignition_reaims_wander_to_facing_for_a_non_prop stdout ----
thread '...' (56060222) panicked at src/sim/fire_kindle_wander_tests.rs:32:5:
wander 0

test result: FAILED. 3 passed; 2 failed; 0 ignored; 0 measured; 1587 filtered out; finished in 0.00s
error: test failed, to rerun pass `--lib`
```

The two red tests are exactly the wander re-aim and its `flee_goal` consumer;
the prop, already-burning and RNG-draw controls stay green on old. Production
was then restored to the fixed form and the checksum re-read:

```text
8a412cc3b05aadaa14cc6b5c6852eaaf4b9ebc72c38f29ece7f8a3ec7b686424  src/sim/fire.rs
```

Checksums match exactly; no reverted production was left behind, and
`cargo fmt --check` passes on the restored tree.

## 5. PARITY wording and scripted counts

`PARITY.md` row 4 (section 2) and its bucket entry (section 3) each gained a
`2026-12-17-flame-kindle-wander.md` sentence: a body's first ignition re-aims
burn wander at its current heading for non-prop bodies (`c3:11080`), so a body
that turns after spawn flees along its current heading while a prop keeps its
wander, and `fire::kindle` keeps its jitter draw and other arms unchanged. No
status moved: row 4 stays `differs` / accepted divergence, `Open: none` is
unchanged, and no bucket label changed.

Awk over the final file (section 2 table rows for statuses, section 3 rows for
buckets, header and separator lines excluded, bucket text before any `:`
suffix; bucket label is the singular `deliberate addition`):

```text
rows=124 match=81 differs=36 missing=1 invented=6
divergence=23 byrule=10 addition=4 total=37
```

This matches the required 124 rows, 81/36/1/6 and buckets 23/10/4 = 37.

## 6. Performance notes

The fix is one field assignment on a body's first ignition, gated by
`is_prop()`; it does not run on later kindles or for props. It adds no RNG
draw, allocation, state field, asset or per-tick cost: the `flee_goal` consumer
already reads `wander` while a body burns. The five new tests are
`#[cfg(test)]`-only and compile out of the release build.

## 7. Line caps and changed files

```text
158 src/sim/fire.rs
112 src/sim/fire_kindle_wander_tests.rs
247 PARITY.md
```

Both changed/new source and test files are under the 200-line cap. Changed
files:

- `src/sim/fire.rs` (production fix, header comment, test hook)
- `src/sim/fire_kindle_wander_tests.rs` (new test module)
- `PARITY.md` (row 4 in section 2, row-4 bucket entry in section 3)
- `docs/reports/2026-12-17-flame-kindle-wander.md` (this report)

## 8. Factual errors and caveats found

1. **Error in the brief, lines 7 and 9:** "prop bodies" / "sets prop `wander`"
   is backwards. `c3:11080` short-circuits on `o.prop`, so a prop keeps its
   wander and a non-prop gets `wander = heading`. The feasibility-6 report is
   correct; I followed it and implemented the non-prop rule.
2. Brief line 14's base `ad3fd55` and branch `fix/flame-kindle-wander`, and line
   28's counts and buckets, all check out against the files.
3. The feasibility's rank-2 test note says driving `flee_goal` is optional; the
   brief requires the consumer effect, so I made it a required test. That is a
   scope tightening, not a factual error.
4. No other factual error was found in the brief or feasibility-6.

## 9. Gate

`cargo fmt` and `cargo fmt --check` were run before the gate and both passed.

Background gate (`scripts/gate.sh > /tmp/bd-flame-kindle-wander-gate.log 2>&1;
echo GATE_EXIT=$?`, `GATE_EXIT=0`) ran `cargo fmt --check`, `cargo clippy`,
`cargo test` and `cargo build --release` unpiped. All three `test result:`
lines:

```text
test result: ok. 1575 passed; 0 failed; 17 ignored; 0 measured; 0 filtered out; finished in 127.38s
test result: ok. 48 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 33.05s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

The release build finished in 19.10 s. Clippy's 10 lib and 1 bin warnings are
pre-existing (unused imports and mutable bindings in unrelated test and source
files); a search of the log for `fire.rs` and `fire_kindle_wander` finds no
warning from either changed or new file.
