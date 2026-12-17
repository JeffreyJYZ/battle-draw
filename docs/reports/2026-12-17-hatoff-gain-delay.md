# 2026-12-17: HatOff gain fold and 0.08 s delay

Implementation of `docs/briefs/2026-12-17-hatoff-gain-delay.md`. One tree, no
worktree. Branch `fix/audio-gain-batch`; HEAD was `124d4d4` (the Steam gain
slice) on the merged #174 base `be84ce3`. No commit, push, tag or PR. No full
gate or `scripts/gate.sh`; the coordinator runs those. No GUI launch, capture,
background shell, sleep/poll or new build artifact deletion.

## Production

The direct `HatOff` arm on `src/audio/route.rs:165` was one of five events on
`Bow | BowDraw | ArrowHit | Throw | HatOff => self.plays(Preset::Arrow)` at gain
1, delay 0. It is now split:

```rust
Bow | BowDraw | ArrowHit | Throw => self.plays(Preset::Arrow),
// `c3:7495-7496`: hat-off folds `min(1.2, 0.6 + 0.4 * n)` and starts at +0.08 s.
HatOff => delay::delayed(HatOff, Preset::Arrow, (0.6 + 0.4 * size).min(1.2), 0.08),
```

`src/audio/route/delay.rs` (new, 16 lines) builds the layer through the existing
`Layer::of_event(...).gain(...).delay(...)` and `Route::list`. `plays_with` has
no delay argument (`route.rs:150-152`), so a separate helper was needed. New
`mod delay;` is the only other `route.rs` edit. The route keeps
`Key::Event(Event::HatOff)` and `Preset::Arrow`; nothing else moves. No emitter
size, sim RNG, effect channel, asset, `Sfx`, bank row or other arm changed.
The mixer already consumes the field: `src/audio/mixer/play.rs:133-146` maps
`layer.delay * SAMPLE_RATE` to the voice's `wait` while holding its pool slot.

## Bundle lines

`c3e6031.pretty.js:7495-7496`: `case f.d.HatOff: return [l("hat-off",
Math.min(1.2, 0.6 + 0.4 * n), 1, 0.08)];`. So gain is
`min(1.2, 0.6 + 0.4 * n)`, rate 1, delay 0.08 s. Family identity at `c3:7233`
stays Arrow. Reachable emitters: `src/sim/bullet_hat_knock.rs:28` with
`HAT_OFF_SIZE = 1.0` (gain 1.0) and `src/sim/explosion.rs:187` with
`0.6 + fall` (gain 0.84..1.2).

## Tests

`src/audio/tests/hatoff_gain_delay.rs` (new, 77 lines) is wired after `mod fuzz;`
in `src/audio/tests.rs`. Three deterministic tests:

- `hat_off_folds_the_bundle_gain_and_delay`: n = 0/0.5/1/1.5/2 gives gain
  0.6/0.8/1/1.2/1.2, delay 0.08, rate 1, `Preset::Arrow`,
  `Key::Event(HatOff)`, one audible layer.
- `hat_off_delay_holds_its_pool_slot_before_sounding`: mixer `live_views()[0].wait`
  is `0.08 * SAMPLE_RATE` (3840 frames at 48 kHz), proving the field is live.
- `neighbouring_direct_arms_keep_gain_one_and_no_delay`: `Bow`, `BowDraw`,
  `ArrowHit`, `Throw`, `Shot` keep gain 1 / delay 0; the landed `Bounce` fold
  still reads 0.625 at n = 0.5.

Three existing controls pinned HatOff gain 1 and were updated with reasons, not
relaxed: `tests/route.rs:140-144` (dropped HatOff from the Arrow control loop),
`tests/route.rs:180` (dropped HatOff from the #174 Hit control loop) and
`tests/steam_gain.rs:41` (dropped HatOff from the Steam control loop). The last
one is a one-line control consequence of this landing, not a change to the
committed Steam slice's behavior.

Foreground commands and results:

- `cargo fmt && cargo fmt --check`: exit 0, no output (clean, import order included).
- `cargo test --lib audio::tests -- --nocapture`: `test result: ok. 41 passed;
  0 failed; 0 ignored; 0 measured; 1619 filtered out`.
- `cargo test --lib sim::bullet_hat_knock`: `test result: ok. 6 passed;
  0 failed; 0 ignored; 0 measured; 1654 filtered out`.
- `cargo test --lib audio::tests::hatoff_gain_delay`: `ok. 3 passed; 0 failed`.

Warnings are the seven pre-existing unused-import/unused-mut warnings in other
test modules; none is in this change.

## Fail-on-old

Production checksum before the temporary revert:
`e36fec0e6a7e6bc400d7e12c6e0e88c7c8cd4e407a205eb58bc12b98bf92f693
src/audio/route.rs`,
`87302e6d0d7b82be3d569716ebd03ff3338594309bd3cf3ed3cf4988e72d1f0d
src/audio/route/delay.rs`.

`src/audio/route.rs` was temporarily restored to the Steam-slice head's single
arm `Bow | BowDraw | ArrowHit | Throw | HatOff => self.plays(Preset::Arrow)`;
the new test module and helper were left in place and compiled against the old
behavior. `cargo test --lib audio::tests::hatoff_gain_delay -- --nocapture`
reported:

```
test audio::tests::hatoff_gain_delay::neighbouring_direct_arms_keep_gain_one_and_no_delay ... ok
HatOff n=0: gain 1
test ...::hat_off_folds_the_bundle_gain_and_delay ... FAILED
assertion `left == right` failed: HatOff start offset
  left: 0.0
 right: 3840.0
test ...::hat_off_delay_holds_its_pool_slot_before_sounding ... FAILED
test result: FAILED. 1 passed; 2 failed; 0 ignored; 0 measured; 1657 filtered out
```

Only the two new assertions went red; the unaffected-arms control stayed green.
Production was then re-applied byte-identically. Post-restore
`shasum -a 256` matched both pre-revert values exactly, `cargo fmt --check`
stayed clean and the three new tests passed again. No reverted production was
left on disk.

## PARITY

`PARITY.md` row 80 (section 2) now says `hat-off` keeps the Arrow preset and
its bundle gain `min(1.2, 0.6 + 0.4 * n)` plus 0.08 s delay fold on that arm
through `route/delay.rs`, keeping `Key::Event(HatOff)`. The section 3 row 80
clone says it reaches its arm, keeps Arrow and now folds that gain and delay.
Row 4's long text gained one dated sentence; a dated summary paragraph was
added after the Steam entry. No status, count or bucket moved.

Scripted check after the edits (heading-aware `awk -F'|'` over section 2 rows
and section 3 bucket labels):

- Section 2: 124 rows, match 81, differs 36, missing 1, invented 6.
- Section 3: 37 real rows, accepted divergence 23, accepted by the rule 10,
  deliberate additions 4, open 0. Buckets 23/10/4 = 37.

## Performance and line caps

No new allocation, RNG draw, per-frame work or emitter change: one `Layer` is
built in the existing route construction, and the 0.08 s offset uses the mixer's
existing `wait` field. No capture was run, so no visual claim is made.

`wc -l`: `src/audio/route.rs` 236 (233 before this slice, +3; pre-existing
overage, unchanged in kind), `src/audio/route/delay.rs` 16,
`src/audio/tests/route.rs` 192, `src/audio/tests/steam_gain.rs` 49,
`src/audio/tests/hatoff_gain_delay.rs` 77, `src/audio/tests.rs` 187. Every
changed or new file except the already-over-cap `route.rs` is at or under 200
lines.

## Factual errors and drift in the brief / feasibility-17

1. Feasibility-17 §2 rank 3 cites `route.rs:163` for the direct `HatOff` arm;
   at this head it is `route.rs:165`. Line drift after ranks 1 and 2 landed,
   not a behavior error.
2. Feasibility-17 §2 rank 3 names only the `tests/route.rs:140-144` control.
   Two more pin HatOff gain 1: `tests/route.rs:180` (from #174) and
   `tests/steam_gain.rs:41` (from the Steam slice at HEAD `124d4d4`). All three
   needed a reasoned update; omitting either would leave the tree red.
3. Feasibility-17 §0 item 5 says `route.rs` is 227 lines at its own HEAD. True
   there, stale now: 233 before and 236 after this slice.
4. Feasibility-17 §2 rank 3's `c3:7495-7496` formula, rate 1, delay 0.08, the
   two emitter paths and the `Key::Event` / `Preset::Arrow` constraint all
   check out. Brief line 13's branch/base description and line 31's PARITY
   counts check out.

Full gate is intentionally not run; the coordinator runs it in the main session.

Report path: `docs/reports/2026-12-17-hatoff-gain-delay.md`.
