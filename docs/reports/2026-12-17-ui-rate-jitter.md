# 2026-12-18: Ui sound rate jitter

Implementation of `docs/briefs/2026-12-17-ui-rate-jitter.md`, rank 3 of
`docs/reports/2026-12-17-next-slice-feasibility-18.md`. One tree, no worktree,
no commit, push, tag or PR, no GUI launch or capture. HEAD at dispatch
`de7825e` on `fix/arrow-hit-gain` (the Splash slice tip, on the merged #175 base).

## 0. Factual checks and errors found

1. Bundle `c3:8121-8136` verifies exactly: `ui()` defaults `t` to `"ui"` and
   plays `{ id: t, gain: 1, rate: 1 + 0.12 * (2 * Math.random() - 1), delay: 0 }`.
   The rate expression is `c3:8130`; over draw 0..1 the rate spans 0.88..1.12.
   `c3:8160` is a separate `Math.random()`, the fourth argument of `L` in the
   ring reader.
2. **Error in feasibility-18 line 102**: it cites `src/audio/route.rs:216` for
   `Ui => self.plays(Preset::Ui)`. At this HEAD the arm is `route.rs:220`; the
   landed ArrowHit gain fold and small-Splash brush silence added four lines
   after that report was written. The production claim itself verifies, only
   the line number is stale. The brief's instruction to re-verify caught it.
3. Feasibility-18 lines 107-110 are accurate, not an error: the bundle draws
   inside `ui()` (`c3:8130`) while the port folds the event's own draw
   (`events.rs:32-35` for ring events, `mixer/play.rs:25-28` for a direct
   `Mixer::play`). Dispatch accepts that approximate provenance; PARITY records
   it. `audio/catalog.rs:105` (`Sfx::UiClick => Event::Ui`) and `src/app.rs:74`
   (`self.audio.play(Sfx::UiClick)`) verify as stated.
4. Brief line 13 verifies: branch `fix/arrow-hit-gain`, HEAD `de7825e`, with
   the ArrowHit and Splash slices committed before this one.
5. One bounded test-shape deviation: feasibility-18 line 106 suggests one
   assertion in `tests/route.rs`, but that file is 188 lines, so the
   deterministic cases live in a new 66-line `tests/ui_rate.rs` wired from
   `tests.rs` (193 lines). No existing assertion was relaxed or removed.

## 1. Production change

`src/audio/route.rs:220`, one line, no growth in the file:

```rust
Ui => self.plays_with(Preset::Ui, 1.0, 1.0 + 0.12 * (2.0 * random - 1.0)), // c3:8121-8136
```

`plays_with` (`route.rs:151-153`) builds one `Layer::of_event(Ui, Preset::Ui)`
with `gain` and `rate` folded at construction. Preset `Ui`, `Key::Event(Ui)`,
gain 1, delay 0 and audibility are unchanged; only the layer's rate moves from
a fixed 1 to the bundle's jitter formula. Every other arm, the `Who` paths, the
landed ArrowHit and Splash slices, all emitters and all sim paths are untouched.

## 2. Tests

New `src/audio/tests/ui_rate.rs`, wired at `src/audio/tests.rs:192-193`:

- `ui_folds_the_bundle_rate_jitter`: draws 0, 0.25, 0.5, 0.75, 1 give rates
  0.88, 0.94, 1.0, 1.06, 1.12 within 1e-6, and gain 1, delay 0, preset `Ui`,
  one audible layer on every draw.
- `ui_rate_follows_a_fixed_seed`: `Events::seeded(9)` reproduces its draw for
  `Sfx::UiClick`, seed 10 differs, and all 64 seeds 0..63 land inside 0.88..1.12.
- `other_direct_arms_keep_their_fixed_rate`: `Win`, `Place`, `Slip`, `Shot` and
  `Bow` keep rate 1 at draw 0.37.

All foreground, no piped test output:

```
cargo test --lib audio::tests::ui_rate
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 1667 filtered out; finished in 0.00s

cargo test --lib audio::tests
test result: ok. 51 passed; 0 failed; 0 ignored; 0 measured; 1619 filtered out; finished in 0.62s

cargo test --lib audio::route
test result: ok. 13 passed; 0 failed; 0 ignored; 0 measured; 1657 filtered out; finished in 0.01s

cargo fmt && cargo fmt --check
clean, no diff output
```

Seven pre-existing `unused_imports` / `unused_mut` / `unused_variables`
warnings in `battle/chrome_controls_tests.rs`, `dev/e2e_hover_tests.rs`,
`visuals/tests/arm_layer.rs` and `battle/terrain_ice_stroke_tests.rs` are
unrelated to this slice and were not changed.

## 3. Fail-on-old evidence

Checksum of `src/audio/route.rs` with the fix in place:

```
b48c74103274c2063e0c5781d8a99a5708342d4c5b78444cd34399c93de5b9dd  src/audio/route.rs
```

Line 220 was temporarily restored to the Splash-slice head behaviour
`Ui => self.plays(Preset::Ui),`, `cargo test --lib audio::tests::ui_rate` was
run in the foreground, then line 220 was restored. Exact failing output:

```
running 3 tests
test audio::tests::ui_rate::other_direct_arms_keep_their_fixed_rate ... ok
test audio::tests::ui_rate::ui_folds_the_bundle_rate_jitter ... FAILED
test audio::tests::ui_rate::ui_rate_follows_a_fixed_seed ... FAILED

---- audio::tests::ui_rate::ui_folds_the_bundle_rate_jitter stdout ----

thread panicked at src/audio/tests/ui_rate.rs:33:9:
random=0: rate 1

---- audio::tests::ui_rate::ui_rate_follows_a_fixed_seed stdout ----

thread panicked at src/audio/tests/ui_rate.rs:47:5:
assertion `left != right` failed: two seeds drew the same rate
  left: 1.0
 right: 1.0

test result: FAILED. 1 passed; 2 failed; 0 ignored; 0 measured; 1667 filtered out; finished in 0.00s
```

Only the two new jitter cases go red; the unaffected-arm control stays green.
After restore the checksum is byte-identical:

```
b48c74103274c2063e0c5781d8a99a5708342d4c5b78444cd34399c93de5b9dd  src/audio/route.rs
```

and the post-restore green run is the first log in section 2. No reverted
production was left in the tree.

## 4. PARITY wording and scripted counts

`PARITY.md` gains a dated section-1 paragraph, row 80 in section 2 records the
`Ui` fold and the approximate provenance, row 80's citation moves from
`route.rs:138-207` to `route.rs:140-238`, and row 80's section-3 bucket wording
adds the `Ui` law. No status, count or bucket moves. Script check over the two
tables (temporary `bun` script in the approved temp dir, deleted the same turn):

```
rows=124 statuses={"match":81,"differs":36,"invented":6,"missing":1}
bucketTotal=37 buckets={"accepted divergence":23,"accepted by the rule":10,"deliberate addition":4}
```

Unchanged from the brief: 124 rows, 81 match / 36 differs / 1 missing / 6
invented; buckets 23/10/4 = 37, Open none.

## 5. Performance and scope notes

The fold adds one multiply and one add to `Event::Ui` route construction. No
allocation, no new state, no new `Sfx`, no emitter change, no sim RNG spend and
no new draw: the rate reuses the draw every event already carries. The
ring's draw is private to audio routing (`events.rs:32-35`), so the battle RNG
and sim trajectory are untouched; no digest test was run here. No capture was
taken and no GUI app was launched.

## 6. Line caps

`wc -l` after `cargo fmt`:

```
240 src/audio/route.rs         one-line replacement, pre-existing overage unchanged in kind
193 src/audio/tests.rs         +2 module lines
 66 src/audio/tests/ui_rate.rs new
275 PARITY.md                  doc, already over the source/test cap
```

No source or test file was split or trimmed. The brief caps source/test files,
not the existing over-cap documentation.

## 7. Gate handoff

The full gate and `scripts/gate.sh` were not run. The coordinator runs them in
the main session.

## 8. Changed files

- `src/audio/route.rs` (one production line)
- `src/audio/tests.rs` (module wiring)
- `src/audio/tests/ui_rate.rs` (new deterministic tests)
- `PARITY.md` (section-1 paragraph, row 80 in sections 2 and 3)
- `docs/reports/2026-12-17-ui-rate-jitter.md` (this report)

Untouched: `docs/reports/2026-12-17-next-slice-feasibility-18.md`, earlier
reports and briefs, `docs/reports/2026-12-14-hud-pass.md`, `crops/`, the
ArrowHit and Splash committed base files, and every unrelated source file.
