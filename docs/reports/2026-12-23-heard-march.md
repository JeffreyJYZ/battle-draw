# Heard-march beds and Roman footstep skip

Branch `fix/heard-march`, cut from current `main` after the daze-wobble fix
(`f453d47`). Brief: `docs/briefs/2026-12-23-heard-march.md`. Bundle source:
`docs/research/assets/c3e6031.pretty.js`.

## Bundle lines read

- `:7341-7347`: `amb-march` is `{ volume: 0.191, jitter: 0, max: 1, priority: 0, loop: !0 }`.
- `:7348-7355`: `amb-march-crowd` is `{ volume: 0.166, jitter: 0, max: 1, priority: 0, loop: !0, rate: 0.94 }`.
- `:8613-8627`: `A` counts every unit with `alive[i] === 1`, `type[i] === Roman`, `group[i] >= 0`, `groups.marching[g] === 1` and `groups.charging[g] === 0`.
- `:8628-8639`: `marchHeard = A >= 4 && amb-march buffer length > 0`; `bed("amb-march", t || A < 4 ? 0 : 1)` and `bed("amb-march-crowd", t || A < 11 ? 0 : 1)`.
- `:8417-8424`: while `marchHeard`, a unit that is Roman, `group >= 0`, marching and not charging hits `continue` before choosing any step voice. `:8425-8496` is the rest of the step pass, and `w++` (`:8455`) sits after the skip, so a skipped unit does not feed the smoothed `stepsDue` either.
- `:8661-8676`: `bed(name, level, now)` sets gain to `level * y[name]?.volume ?? 0.5` with `setTargetAtTime(value, now, 0.6)`, an exponential approach with a 0.6 s time constant.
- `:7959-7981`: `startBed` creates a looping source at the name's `rate` (default 1), starts it at gain 0 at a random offset, and keeps one gain node per name.
- `:10240-10243`: the first argument of `audio.update` is `this.loop.paused`, so `t` is the paused flag, not a mute flag. Muting is the separate master gain (`:7913`, `:7982-7996`).
- `:7758`, `:8246`: `I = 0.25`, so the beds and `marchHeard` are sampled every 0.25 s of audio time.

## Brief and prior-record corrections

- The brief names `src/audio/voices.rs`; that file does not exist. Brush and
  `Who` live in `src/audio/source.rs`, and the sim-side voice helpers are in
  `src/sim/voices.rs`.
- The brief cites the Roman footstep skip as `:8415-8424`; the skip condition
  itself is `:8417-8424` (`:8415-8416` closes the eligibility `continue`).
- The brief calls `t` a "mute flag". Verified: `t` is `this.loop.paused`
  (`:10240-10243`), so the beds are silenced while paused, not while muted.

## Production changes

- `src/sim/voices.rs` (170 lines): `March` holds the extracted count. `March::read`
  counts alive Romans in a real, marching, non-charging cohort (`:8613-8627`);
  `heard()` is `count >= MARCH_MIN` (4) and the buffer term is dropped because
  this port always synthesises the loop; `beds()` adds the crowd threshold
  (`MARCH_CROWD_MIN`, 11, `:8638-8639`); `skips_step` is the `:8417-8424`
  condition. All pure reads: no rng, no unit write.
- `src/sim/step_sound.rs` (93 lines): `tick` reads `March` once, excludes a
  skipped unit from the footfall count that feeds `steps_due`, and skips its
  step emission. Exactly the bundle order: eligibility, then the march skip,
  then the rate counter and voice choice.
- `src/audio/mixer/ambience.rs` (105 lines, new): two always-running loops with
  per-sample `g += (target - g) * (1 - exp(-dt / 0.6))`, matching
  `setTargetAtTime(..., 0.6)`, and per-loop playback rate. `set_march_beds`
  applies each name's extracted volume. Beds never stop; only their gain moves,
  as `startBed`/`bed` do.
- `src/audio/presets.rs` (300 lines): `BedSpec` gains `rate`, `FLAME_LOOP` is 1,
  and `MARCH_LOOP` / `MARCH_CROWD_LOOP` carry the extracted volumes and the
  crowd's 0.94 rate. Waveforms, lengths and seams are reconstructed, the same
  audio-synthesis divergence as every other voice.
- `src/audio/mixer.rs` (194 lines), `src/audio/mixer/mix.rs` (116 lines): the two
  clips and loop states live beside the flame bed; `mix_ambience` runs after
  `mix_beds`, and `advance` moves the gain on the no-device path.
- `src/audio/beds.rs` (64 lines): `Engine::set_march_beds` and a test accessor
  for targets and gains.
- `src/run.rs` (122 lines): `pump_audio` derives `March::read(&world).beds()` and
  passes zero targets when the round is not live (paused, held, done), the
  bundle's `t`.
- Gap records: `PARITY.md` section 9 (three bullets), `src/sim/world.rs`
  `Cohort::marching` doc, `src/sim/roman_march.rs` module doc, `src/audio/beds.rs`
  module doc, `src/sim/step_sound.rs` module doc.

## Documented divergences

- The bundle samples the beds and `marchHeard` every 0.25 s of audio time; this
  port reads the count immediately in both step and bed paths. It only shifts an
  on/off edge by up to 0.25 s under a 0.6 s fade, and it avoids a shared sampled
  state in the sim.
- The `amb-march` buffer-existence term of `marchHeard` is constant true here
  because both loops are synthesised at startup. A failed audio device does not
  change the sim's step skip, exactly as the bundle's skip is independent of the
  mute flag.
- Loops start at position 0 rather than `Math.random() * duration`, for a
  reproducible render. Gain, rate, volume and wrapping are exact.

## Tests

- `src/sim/voices_tests.rs` (98 lines, new, 6 tests): thresholds 0/3/4/10/11/12,
  charging exclusion, non-marching exclusion, non-Roman exclusion, dead and
  ungrouped exclusion, and the skip gate.
- `src/sim/step_sound_tests.rs` (142 lines, +4 tests): four marching Romans are
  all skipped (0 steps in 10 s), three still step, a charging cohort still steps,
  a marching Soldier cohort still steps.
- `src/audio/tests/march_bed.rs` (86 lines, new, 3 tests): exact bed targets at
  3/4/10/11 through `March` and `Engine::set_march_beds`; exponential fade in and
  out of the extracted volume; a lit bed renders non-silent and a released one
  falls below the silence bound.

Targeted runs, raw:

- `cargo test --lib march_bed`: 3 passed.
- `cargo test --lib voices`: 11 passed.
- `cargo test --lib step_sound`: 9 passed.
- `cargo test --lib roman_march`: 13 passed.
- `cargo test --lib determinism_1000`: 1 passed.
- `cargo test --lib deterministic_replay`: 1 passed (57.75 s).

## Fail-on-old, sequential

Each behavior was disabled alone, its test run, then the file restored from a
copy. `shasum -a 256` was taken before and after; both values are identical.

1. March count (`March::read` returning `count: 0`):
   - before/after restore: `553a2b460aaeee8ea56753f7b658f850a7990dd5f2a2446b728cc15a7f6be374` (`src/sim/voices.rs`).
   - red: `the_bed_thresholds_are_four_and_eleven` `left: 0 right: 3`; `the_dead_and_the_ungrouped_are_not_counted` `left: 0 right: 3`; `the_step_skip_needs_the_march_heard` `assertion failed: m.heard()`; `test result: FAILED. 3 passed; 3 failed`.
2. Roman footstep skip (`skips_step` returning `false`):
   - before/after restore: `553a2b460aaeee8ea56753f7b658f850a7990dd5f2a2446b728cc15a7f6be374` (`src/sim/voices.rs`).
   - red: `a_marching_roman_cohort_is_skipped_while_march_heard` `a skipped Roman still stepped` `left: 46 right: 0`; `test result: FAILED. 8 passed; 1 failed`.
3. March bed gain (`set_march_beds` a no-op):
   - before/after restore: `3d96d64f6a0c9673b437c3b149b3ca1c4cfe95df672ea3694a3f07994b8a0ad0` (`src/audio/mixer/ambience.rs`).
   - red: `the_bed_targets_follow_the_four_and_eleven_thresholds` `4 Romans` `left: (0.0, 0.0) right: (0.191, 0.0)`; `a_lit_bed_fades_in_and_out_exponentially` `not a fade: 0`; `a_lit_bed_renders_and_a_dark_one_falls_silent` `a lit bed rendered silence`; `test result: FAILED. 0 passed; 3 failed`.

## Formatting and lint

- `cargo fmt --check`: clean.
- `cargo clippy --all-targets`: clean, zero warnings.

## Golden

No sim behavior changed: both determinism tests pass unchanged, and no golden
was re-recorded.

## Changed and new files (exact `wc -l`)

- `src/audio/mixer/ambience.rs` 105 (new)
- `src/audio/tests/march_bed.rs` 86 (new)
- `src/sim/voices_tests.rs` 98 (new)
- `src/sim/voices.rs` 170
- `src/sim/step_sound.rs` 93
- `src/sim/step_sound_tests.rs` 142
- `src/audio/beds.rs` 64
- `src/audio/mixer.rs` 194
- `src/audio/mixer/mix.rs` 116
- `src/audio/presets.rs` 300 (already over the cap; minimal additions)
- `src/audio.rs` 496 (already over the cap; two-line test registration)
- `src/run.rs` 122
- `src/sim/roman_march.rs` 194
- `src/sim/world.rs` 289 (already over the cap; doc line only)
- `PARITY.md` (three section-9 bullets)

`docs/reports/2026-12-14-hud-pass.md` was already modified in the checkout and
`crops/` already untracked before this work; neither was touched.

## Remaining blockers

- The 0.25 s audio sampling cadence and the random loop start offset are the two
  documented timing/rendering divergences above; neither changes a threshold or
  a gain law.
- The full gate (`scripts/gate.sh`) was intentionally not run; the coordinator
  runs it.
