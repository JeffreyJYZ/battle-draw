# 2026-12-18: live peel slip sound and speed gate

Implementation of `docs/briefs/2026-12-18-peel-slip-sound.md`. One tree, no
worktree, no commit, no push, no PR, no tag, no GUI launch or capture. Every
command ran in the foreground. The full gate and CI watch are left to the
coordinator; this lane ran only `cargo fmt`, `cargo fmt --check`, targeted
`cargo test --lib` filters and the fail-on-old proof.

## 1. Factual checks and errors found

1. Brief line 13 says the source is PR #185's head `708ff24`. At dispatch the
   branch `fix/peel-slip-sound` was at `782db8a` (`docs: twenty-eighth residual
   slice feasibility`), whose parent `a99ec69` is the merged PR #185. `708ff24`
   is the pre-merge tip named by the feasibility report, not the working HEAD.
   No production change from #185 was missing.
2. Feasibility report §2 rank 1 says the golden trajectory digest will move
   because the kick no longer fires below the gate. Measured before and after:
   `cargo test --lib golden_trajectory -- --nocapture` printed
   `golden trajectory digest fc1b6369baa50c3d · 40 units · 1200 ticks · done=false · winner=None · macos aarch64`
   both times, with the test green. The drawing in `determinism_tests.rs:92-99`
   contains Soldier, Archer, Giant and Boar strokes, no Banana peel, and this
   port has no peel spawning step, so no body ever enters the slip gate. No
   digest was re-recorded and no assertion was relaxed.
3. Feasibility report §2 calls `c3:17086-17094` a "slip-threshold note" for
   PARITY row 28. Those bundle lines are the ice-grip speed predicate, ending
   in `>= E` (`:17094`), not the peel's gate. The peel gate is `c3:38` and
   `c3:88-89`. PARITY row 28 and row 58 were worded here with both citations,
   and the deferred ice-grip threshold stays an accepted divergence.
4. Feasibility report §3 lists "one mod after `audio.rs:484`" and eight
   production files. The new sim test also needs registration. It is wired as
   a `#[cfg(test)] #[path = "terrain_slip_sound_tests.rs"] mod` at the foot of
   `terrain_hazards.rs`, so `src/sim/mod.rs` was not touched. The slip speed
   constant lives in `src/sim/terrain_consts.rs`, its natural home and the only
   file added beyond the report's ownership list; without that move
   `terrain_hazards.rs` grew to 203 lines and broke the 200-line cap.
5. Every other checked fact in the feasibility report holds: `c3:7220`,
   `:7679-7680`, `:38`, `:88-95`, `:66`, `catalog.rs:51`, `route.rs:254` and
   `terrain_hazards.rs:174-177` were re-read before editing. The bank lists
   `slip` with one sample (`AUDIO.md:77`), so `Voice::empty()` stays false.

## 2. Production change

- `src/audio/sfx.rs`: `Sfx::Slip`, mapped in `src/audio/catalog.rs` to the
  already-present `Event::Slip`.
- `src/audio/voice.rs`: `Voice::Slip` on `Preset::Voice`, kept out of `empty()`.
- `src/audio/names.rs`: gated-name count 38 to 39, `Id::Slip` and a row of
  `v(0.25, 2, 5, 0.1)` from `c3:7220`, with no budget or frame-cap exemption.
- `src/audio/route.rs`: the old `Slip => self.plays(Preset::Voice)` arm now
  names `Voice::Slip` through `Named::new(Layer::new(...)).route(who)`, so the
  mixer reads the slip row at priority 5 and volume 0.25 instead of the grunt
  representative `0.055/3/1/0.08` (`presets.rs:161`).
- `src/sim/terrain_hazards.rs`: a dry peel now gates on
  `on_banana && speed >= PEEL_SLIP_SPEED` and emits `Sfx::Slip` at magnitude 1
  at the peel position with the victim's brush. The bound is inclusive,
  matching `if (h < v) continue` (`c3:89`). The floating-peel skip (`c3:66`)
  and the 0.9 stun and velocity reversal (`c3:92`) stay intact.
- `src/sim/terrain_consts.rs`: `PEEL_SLIP_SPEED = 20.0` with the `c3:38`,
  `:88-89` citation.
- `src/audio/tests/coverage.rs`: `Sfx::Slip` added to both coverage lists.
- No new preset, waveform, bank sample, state field or RNG draw was added.
  The ring's own routing LCG still draws once per emitted event, as every
  `emit_source` does; the simulation's `w.rng` is untouched.

## 3. Tests and foreground results

New `src/audio/tests/slip_name_row.rs` (73 lines) drives `Event::Slip` through
the route and mixer and pins one named layer, `Key::Voice(_)`, the `Voice`
family, gain/rate/delay 1/1/0, the exact row `(0.25, 5, 2, 0.1)`, no budget,
priority 5, a jittered gain inside `0.25 * 0.85..1.15` and a non-empty bank.

New `src/sim/terrain_slip_sound_tests.rs` (91 lines) drives
`terrain_hazards::apply_fluids` with one Soldier on a dry peel: 25 px/s queues
one `Slip` at magnitude 1 at x = 100 and keeps the kick; exactly 20 px/s slips
and 19.999 does not; a still body emits nothing and keeps zero stun and zero
velocity; a floating peel emits nothing.

Commands and results, all foreground:

- `cargo fmt` then `cargo fmt --check`: clean.
- `cargo test --lib slip -- --nocapture`: 9 passed, 0 failed. Includes
  `specials_apply::tests::peel_slip_stuns_and_reverses` and
  `battle::tests::wading_tests::a_dry_ice_dab_does_not_slip`.
- `cargo test --lib coverage -- --nocapture`: 12 passed, 0 failed.
- `cargo test --lib name_tests -- --nocapture`: 9 passed, 0 failed.
- `cargo test --lib route -- --nocapture`: 14 passed, 0 failed.
- `cargo test --lib golden_trajectory -- --nocapture`: 1 passed, digest
  `fc1b6369baa50c3d`, unchanged from the pre-edit run.

The seven compiler warnings in these runs are pre-existing unused imports and
unused mutables in unrelated test files.

## 4. Fail-on-old evidence

The two production behaviour files were copied to a private temp dir, then
only the route arm and the peel gate/emitter were restored to pre-slice
behaviour. All new test files stayed in place; they name no symbol added by
this slice. The red run was:

```
cargo test --lib slip -- --nocapture
thread 'audio::slip_name_row::slip_names_its_own_row_and_voice' panicked at src/audio/tests/slip_name_row.rs:24:29:
Slip has no named voice
thread 'audio::slip_name_row::slip_starts_at_its_own_priority_and_gain' panicked at src/audio/tests/slip_name_row.rs:54:5:
assertion `left == right` failed: Slip kept the grunt priority
  left: [3]
 right: [5]
thread 'sim::terrain_hazards::slip_sound_tests::a_fast_body_on_a_dry_peel_queues_one_slip_at_magnitude_one' panicked at src/sim/terrain_slip_sound_tests.rs:39:5:
assertion `left == right` failed: fast peel queued 0 Slip events
  left: 0
 right: 1
thread 'sim::terrain_hazards::slip_sound_tests::the_slip_gate_is_inclusive_at_twenty' panicked at src/sim/terrain_slip_sound_tests.rs:61:5:
assertion `left == right` failed: 20 px/s missed the inclusive gate
  left: 0
 right: 1
thread 'sim::terrain_hazards::slip_sound_tests::a_slow_body_on_a_dry_peel_is_silent_and_unmoved' panicked at src/sim/terrain_slip_sound_tests.rs:77:5:
assertion `left == right` failed: a still body was stunned
  left: 0.9
 right: 0.0
test result: FAILED. 4 passed; 5 failed; 0 ignored; 0 measured; 1710 filtered out; finished in 0.01s
```

The two guard tests `slip_keeps_the_voice_family_that_starts` (the event is
still audible on old code) and `a_floating_peel_does_not_slip` (already gated
by `afloat`) stayed green, as did `specials_apply::tests::peel_slip_stuns_and_reverses`
and the audio coverage module.

Both files were then restored from the saved copies and verified byte-for-byte:

```
$ shasum -a 256 src/audio/route.rs src/sim/terrain_hazards.rs
82fa14ae6bc811eedba571272c2c7520465b6a5326f74b5c5a521a03395f7fce  src/audio/route.rs
dd356216ce04cb9821f8a6ba189eec85fdb223668960018f8e01bc2e320ad823  src/sim/terrain_hazards.rs
```

Those checksums are identical before and after the red run. `cargo fmt --check`
and `cargo test --lib slip -- --nocapture` were then green again: 9 passed,
0 failed. No production file was left reverted.

## 5. PARITY wording and counts

`PARITY.md` records the landed sound and gate in the summary paragraph and in
rows 28 and 58 of both section 2 and section 3. Row 28's old "speed or
footstep/slip threshold" wording now reads "ice-grip/footstep speed
threshold" for `c3:17086-17094` and `:23891`, and separately records the peel
gate at `c3:38` and `:88-89`. Row 58 records the `Sfx::Slip` bridge. No row
status, count or bucket moved.

Scripted check after the edit:

```
section2 rows 124 {"match":81,"differs":36,"invented":6,"missing":1}
section3 rows 37 {"accepted divergence":23,"accepted by the rule":10,"deliberate addition":4}
```

That is 124 rows, 81 match / 36 differs / 1 missing / 6 invented, with buckets
23 accepted divergence / 10 accepted by the rule / 4 deliberate additions,
Open none (23 + 10 + 4 = 37).

## 6. Performance, line caps and scope

One extra ring event per slip above the gate, one extra gated-name row and one
extra voice lookup. No new preset, clip, waveform, allocation or per-tick
work for bodies below the gate, and no golden trajectory change.

`wc -l` on every changed source and test file:

```
89 src/audio/sfx.rs
130 src/audio/catalog.rs
138 src/audio/voice.rs
524 src/audio/names.rs
280 src/audio/route.rs
200 src/sim/terrain_hazards.rs
43 src/sim/terrain_consts.rs
253 src/audio/tests/coverage.rs
488 src/audio.rs
73 src/audio/tests/slip_name_row.rs
91 src/sim/terrain_slip_sound_tests.rs
```

`names.rs`, `route.rs`, `coverage.rs` and `audio.rs` were already over 200
lines at HEAD; growth was kept to the minimum needed. `terrain_hazards.rs`
landed exactly at 200 after the constant moved to `terrain_consts.rs`. Neither
new test file exceeds the cap.

WaterShock count, flying props, wall Spark, deflect, `wild`, full alight, the
placement chime and every other divergence row were left untouched. The HUD
report edit, `crops/` and the briefs were not modified. The full gate belongs
to the coordinator and was not run here.

Changed files: `PARITY.md`, this report, `src/audio/sfx.rs`,
`src/audio/catalog.rs`, `src/audio/voice.rs`, `src/audio/names.rs`,
`src/audio/route.rs`, `src/audio.rs`, `src/audio/tests/coverage.rs`,
`src/audio/tests/slip_name_row.rs` (new), `src/sim/terrain_hazards.rs`,
`src/sim/terrain_consts.rs` and `src/sim/terrain_slip_sound_tests.rs` (new).
