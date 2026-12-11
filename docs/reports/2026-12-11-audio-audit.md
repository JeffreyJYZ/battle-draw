# Audio audit: events that fire into nothing

Read-only audit of the sound system, 2026-12-11. No source was edited, no test or gate was run. Two lanes were editing `src/sim/` while it was read, so line numbers are as of this reading and may drift by a few lines.

The defect class hunted here is "looks wired and does nothing": a sim event with no reachable gate row, a gate row whose key never recurs, a preset that synthesises silence, or a level that is clipped or inaudible.

Verdict: the mixer, gates and synthesis are sound at unit level. The breakage is at the sim-to-mixer seam. Several common events reach a route that is silent for the source the sim actually passes, and the audio unit tests do not catch it because they drive the mixer with synthetic sources (`Who::NONE`, `Brush::Roman`, `Event::WaterShock`) that no sim path can produce. Six of the 24 presets and six of the 11 gate rows are unreachable in a normal round.

Order is by what a player notices first.

---

## P1. Every melee strike except the Giant's is silent

**Player hears:** a sword, spear, club, claw or bite lands as the victim's grunt only. The weapon itself makes no sound. An ant's own attack is fully silent, because its only sound is the Charge below.

**Files:** `src/sim/giant_swing.rs:105-107` is the only sim emitter of `Sfx::MeleeHit`. `src/sim/attack.rs:47-93` applies every other melee blow through `damage::apply`, and `src/sim/damage.rs:120-123` then calls `voices::hit`, which queues `Hurt` or `Death` on the victim (`src/sim/voices.rs:25-30`). No attacker-side strike sound is queued anywhere else: `rg "Sfx::MeleeHit" src/sim` returns only the Giant swing.

The reference emits `Strike` at every melee site: `c3e6031.pretty.js:1837`, `:2264`, `:5351`, `:14075`, `:15197`, `:15894`, `:16021`, `:17369`, `:17498`. Only the `:1837` site (the Giant, size 2) was ported.

**Should happen:** each melee brush runs `Event::Strike` through `src/audio/route/arms_combat.rs:14-103`. That table is fully written: Spear for Roman/Cavalry/Ninja, Blade for Knight, ApeSmash+Club for Giant, GatorBite, PiranhaBite, SnakeBite+Snap, and so on. In play only the Giant arm ever runs.

**Reachable:** yes, every fight. This is the single largest silence in the game.

**Side effect:** `Preset::Bite` is unreachable for the same reason. Its only producers are the Strike arms (`ZombieBite`, `CheetahBite`, `GatorBite`, `PiranhaBite`, `SnakeBite`, `RatBite`, `BiteBig`) and `Event::Tongue`, which the sim never emits. `Voice::PiranhaBite` and its gate row are dead too.

---

## P2. `Charge` is always silent, and three gate rows never fire

**Player hears:** nothing on an ant's lunge, and nothing for an alligator or a Roman charge.

**Files:** the only sim emitter of `Sfx::Charge` is `src/sim/melee.rs:53-59`, inside `melee::strike`, and `melee::strike` is called only for `UnitKind::Ant | UnitKind::SoldierAnt` (`src/sim/attack.rs:64-66`). It passes `size = 1.0`.

`src/audio/route/arms.rs:79-91` then returns, for an ant: not Alligator, not Roman with `size >= 3`, so `Route::silent(Preset::Charge)`. An ant's Charge makes no voice at all.

**Should happen:** the reference emits `Charge` at four places. Two pass size 1 (`:2183`, `:2300`, `:23305`), but `:5624` passes `e.size[g]`, a real body magnitude, which is the alligator hiss and the Roman charge. That site is not ported.

**Reachable:** the event fires constantly (every ant strike), but it can never be heard. The three gate rows it was meant to use, `GatorHiss`, `RomanCharge`, `RomanChargeCrowd` (`src/audio/names.rs:56-68`, `89-117`), have no other producer and are unreachable. `Preset::Charge` is unreachable with them.

---

## P3. A slime splitting is silent

**Player hears:** a slime splits into two with no sound. Slimes split up to three generations per body (`src/sim/specials.rs:61`), so this repeats through a round.

**Files:** `src/sim/battle.rs:154` calls `specials_apply::split_slime`, and `src/sim/specials_apply.rs:91-111` splits the body without touching `w.sounds`. `Sfx` has no `Split` variant (`src/audio/sfx.rs:9-56`), so `Event::Split` at `src/audio/catalog.rs:53` cannot be raised.

**Should happen:** the reference emits `Split` at `c3e6031.pretty.js:19023-19028` with size `(e * sqrt(2)) / radius`. The route and gate already exist: `src/audio/route.rs:175` (`Named::new(Layer::new(Voice::SlimeSplit))`), `Voice::SlimeSplit` gate `perSecond: 6` (`src/audio/names.rs:58`, `95`), preset Slime.

**Reachable:** yes, in every slime round. The `SlimeSplit` gate row is unreachable until this is wired.

---

## P4. Hurt and Death always arrive at full magnitude

**Player hears:** every hit is as loud as a near-kill, and every death has the same pitch regardless of body size.

**Files:** `src/sim/voices.rs:29` passes `1.0` as the size for both `Hurt` and `Death`. `src/sim/damage.rs:120-123` already computes `lethal` but not a damage fraction.

**Should happen:** the reference passes `M / maxHp` for `Hurt` (`c3e6031.pretty.js:11021`) and `radius / X.b` for `Death` (`:6634`). Those magnitudes drive:

- `src/audio/route/arms.rs:70-73`: a hit under `size < 0.4` is dropped on a random draw, so light hits often do not sound at all.
- `src/audio/route/arms.rs:73`: gain `min(1.2, 0.7 + 2 * size)`, so a glancing hit is quieter.
- `src/audio/route/death.rs:68-71`: death gain and `size_rate`, so a large body dies deeper and slower.

With a constant `1.0`, none of these branches ever varies. Hurt is always the loudest legal gain (1.2) and never enters the quiet-hit drop. Death never scales with the body.

**Reachable:** every hit and death in every round.

---

## P5. An archer's arrow plays the rifle shot, and `Preset::Arrow` is unreachable

**Player hears:** an archer firing a bow sounds like the `shot-rifle` preset (900 to 300 Hz, 0.07 s) instead of the `bow` preset (600 to 240 Hz). The difference is modest but it is the wrong weapon.

**Files:** `src/sim/attack_fire.rs:116-118` emits `Sfx::Launch` for every unit with a projectile block, and `src/audio/catalog.rs:97` maps `Launch` to `Event::Shot`. `Event::Bow` and `Event::BowDraw` exist (`src/audio/catalog.rs:21-22`) and route to `Preset::Arrow` (`src/audio/route.rs:154`), but no sim code emits them.

The reference separates them: the generic projectile shot is `Shot` (`c3e6031.pretty.js:11496`), while the Archer has its own bow block emitting `Bow` (`:22398`) and `BowDraw` (`:22415`).

**Should happen:** the Archer's projectile path emits `Bow`, or the Shot arm dispatches on brush the way `shot-sniper` does at `:7454`.

**Reachable:** yes, any round with an Archer. `Preset::Arrow` and its four takes never sound.

---

## P6. Ranged impacts, ricochets and blocks are silent

**Player hears:** an arrow or bullet landing on a body sounds as the victim's grunt; landing on ground or cover is silent. There is no impact tick, no ricochet, no shield block, no hat-off.

**Files:** the sim has no emitters for `BulletHit`, `Ricochet`, `ArrowHit`, `Block`, `HatOff` or `Bounce`: `rg "Sfx::Impact" src` returns only `Sfx`'s own declaration (`src/audio/sfx.rs:19-20`, `#[allow(dead_code)]`). The reference routes all six at `c3e6031.pretty.js:7455-7462`, `:7525-7528`, `:11257`, `:11291`.

**Should happen:** `projectile_hit` should emit `BulletHit` on a body and `Ricochet` on ground or a solid, as `src/audio/route.rs:153` already supports. The presets exist (`Hit`).

**Reachable:** yes, every ranged exchange. The missing impact is why ranged fights sound thinner than melee, which is already thin (P1).

---

## P7. Six of eleven gate rows are unreachable

The gate table itself is correct: every reference `perSecond`, `burst` and `always` value is present and in `Id` order (`src/audio/names.rs:89-117`, `122-137`). The problem is producers, not values.

| Gate row | Producer needed | Producer that exists | Reachable |
|---|---|---|---|
| `Steam` | burning body in water | `src/sim/water_life.rs:88-95` | yes |
| `SlimeHop` | slime landing | `src/sim/slime.rs:141-146` | yes |
| `SlimeSplit` | slime split | none (P3) | **no** |
| `GiantHit` | Giant taking a non-lethal hit | `src/sim/voices.rs:25-30` via Hurt | yes |
| `Cough` | infected person | `src/sim/plague_cough.rs:28-31` | yes |
| `GatorHiss` | Alligator Charge | none (P2) | **no** |
| `PiranhaBite` | Piranha Strike | none (P1) | **no** |
| `Splash` | water impact | `water_life`, `toss`, `attack`, `terrain_peel` | yes |
| `LightningWater` | WaterShock event | none (see P10) | **no** |
| `RomanCharge` | Roman Charge at size >= 3 | none (P2) | **no** |
| `RomanChargeCrowd` | Roman Charge at size >= 11 | none (P2) | **no** |

Five rows are reachable; six are not. Note the coverage test `src/audio/tests/coverage.rs:126-155` asserts `Sfx::Charge` and `Sfx::Trample` play, but it drives them with `Who::NONE`. That is not a source the sim ever passes: `Who::NONE` waives the brush-conditional silence at `src/audio/route.rs:118-136`, so the test proves the route but not that play reaches it.

## P8. The per-name row is populated for one name of eight, so gated levels are wrong

**Player hears:** a cough is 8.7 dB quieter than the reference's cough, a gator hiss 10.5 dB louder, a Giant's hurt grunt 6 dB louder, a piranha bite 6 dB quieter.

**Files:** `Gate.row` exists precisely to carry a name's own `volume / priority / max / jitter` (`src/audio/names.rs:47-49`) and `Mixer::row` reads it first (`src/audio/mixer.rs:118-132`). Only `LIGHTNING_WATER` fills it (`src/audio/names.rs:72-77`, `107-112`). Every other gated voice falls through to its preset's representative row.

| Name | Reference row (volume) | Row used (preset) | Delta |
|---|---|---|---|
| steam | 0.15 | Splash 0.22 | +3.3 dB |
| slime-hop | 0.15 | Slime 0.14 | -0.6 dB |
| slime-split | 0.20 | Slime 0.14 | -3.1 dB |
| giant-hit | 0.25 | Roar 0.50 | +6.0 dB |
| cough | 0.15 | Voice 0.055 | **-8.7 dB** |
| gator-hiss | 0.15 | Roar 0.50 | **+10.5 dB** |
| piranha-bite | 0.15 | Bite 0.30 | -6.0 dB |
| splash | 0.22 | Splash 0.22 | exact |

The same mismatch changes `priority` (GiantHit 5 vs 10, GatorHiss 6 vs 10) and, for two names, the window: `cough` gets max 1 instead of 2 and `piranha-bite` gets max 2 instead of 1, so coughs are throttled twice as hard and piranha bites twice as loose as the reference.

**Classification:** part of this sits inside the accepted row 80 divergence (24 preset rows for 109 names). The specific seam defect is that `Gate.row` is wired and read but left empty for seven of the eight names, so the mechanism that exists to fix the gated names does nothing. The two extremes (cough, gator-hiss) cross from "approximation" into an audible imbalance.

## P9. Preset levels: none is silent or clipped, but the loudest are waveshaped

The synthesiser peak-normalises every clip to 1.0 (`src/audio/synth.rs:77-80`), so every preset has signal; no row can synthesise silence. Per-voice peak after the pan and master gain, at unity layer gain, size 1.0 and mean jitter, is `volume * 0.707 * 0.8 = volume * 0.5657`. The compressor (`src/audio/master.rs:104-133`) pulls anything above -20 dB down by 2 to 6 dB.

| Preset | volume | per-voice peak (dBFS, pre-compressor) |
|---|---|---|
| Win | 0.55 | -10.1 |
| Roar | 0.50 | -11.0 |
| Blast | 0.484 | -11.2 |
| Fire | 0.45 | -11.9 |
| Heavy | 0.40 | -12.9 |
| Bite, Spell, Charge, Ui | 0.30 | -15.4 |
| Shot | 0.2645 | -16.5 |
| Hit | 0.25 | -17.0 |
| Splash, Mine | 0.22 | -18.1 |
| Thud, Arrow | 0.20 | -18.9 |
| StepHeavy | 0.16 | -20.9 |
| Slime, StepGallop, StepApe | 0.14 | -22.0 |
| StepWade | 0.11 | -24.1 |
| Place | 0.10 | -24.9 |
| StepRat | 0.075 | -27.4 |
| Step | 0.0714 | -27.9 (times `size`) |
| Voice | 0.055 | -30.1 |

Two level observations:

- `Voice` (grunt, cough, scream) is the quietest row at -30.1 dB nominal. P8 makes a cough 8.7 dB quieter than the reference's own cough name, so the most frequent plague sound is the first to disappear under the rest of the mix.
- Footsteps carry `size = loud * crowd` (`src/sim/step_sound.rs:56-64`), with `loud = 0.3 + 0.7 * (speed/run)^1.5`. At walking speed the per-voice peak falls to about -40 dBFS. Footsteps are audible only when running.

No preset can hard-clip because `mix_into` maps every sample through `s / (1 + |s|)` (`src/audio/mixer/mix.rs:39-41`) and `render` clamps at the end. That limiter is a memoryless waveshaper applied to every voice, not a compressor: a Flame at size 3 reaches a pre-limit peak of about 1.06 per channel and leaves at 0.515, so the loudest hits and the dragon breath are audibly distorted rather than merely compressed. The reference applies only the master compressor, which is a time-varying gain and does not distort (`c3e6031.pretty.js:7905-7919`). This is a timbre defect on every loud event, not a clipping failure.

## P10. Unreachable vocabulary and the Flamethrower bed

Declared and routed but never emitted by the sim, so the preset or row behind it never sounds:

| `Sfx` / event | Preset | Note |
|---|---|---|
| `Impact`, `BulletHit`, `Ricochet`, `ArrowHit` | Hit / Arrow | impact silence, P6 |
| `Spawn` (`Place`) | Place | no placement chime exists; the preset never sounds |
| `WaterShock` (`Lightning`) | Spell via `shock.rs` | no lightning producer in the sim at all |
| `MineArm` | Mine | no mine beep |
| `Explosion` | Blast | no separate blast sound; blasts are visual only |
| `Roar`, `ChestBeat`, `Descend` | Roar | the Roar preset is reached only through named animal voices |

`Sfx::Impact` and `Sfx::Spawn` carry `#[allow(dead_code)]` (`src/audio/sfx.rs:19-23`), so the compiler already knows they have no producer.

The Flamethrower is a separate case. `src/audio/route/arms.rs:95-102` silences `Event::Flame` for `Brush::Flamethrower` because "its loop is a bed", and `src/sim/attack_fire.rs:60-64` does emit `Flame` at size 1 for a Flamethrower. No bed exists: `rg "loop|ambient|bed" src/audio` returns only that comment. The reference has `flame-loop` and four ambience beds (`c3e6031.pretty.js:7223`, `7313-7353`, `8609-8610`), all absent here. A Flamethrower therefore makes its shot sound and no continuous flame.

**Reachable:** the Flamethrower and blasts are in normal play; `Spawn`/`Mine` depend on whether the editor places units and whether mines are spawned, but neither has a sim emitter today.

## P11. Listener side: a silent device failure is handled, a wrong-rate device is not

**Good:** a missing or refused device cannot crash or stall the game. `device::open` returns `None` on any failure (`src/audio/device.rs:10-48`), `Engine` keeps the mixer and `enabled`, and without an output stream `pump` advances the mixer clock itself (`src/audio.rs:103-111`). The result is silence, not a panic, and the game keeps running.

**Two silent-failure risks remain:**

1. **Sample rate is ignored.** `Mixer::SAMPLE_RATE` is fixed at 48 kHz (`src/audio.rs:40`) and clips are synthesised at that rate (`src/audio/synth.rs:58-76`). `device.rs:12-14` takes the device's own `StreamConfig` and never converts. On a 44.1 kHz device every sound plays about 9 percent flat and 9 percent long, and the 8.5 kHz lowpass (`src/audio/master.rs:11-12`, `60-75`) is mistuned because its coefficients assume 48 kHz. `device.open` cannot detect this because it never compares `supported.sample_rate()` to `SAMPLE_RATE`. Reachable on any external DAC or headset that runs at 44.1 kHz.
2. **Sample format is assumed.** `build_output_stream::<f32, _, _>` (`src/audio/device.rs:16-17`) ignores `supported.sample_format()`. On a device whose default format is not `F32`, cpal refuses the build and `open` returns `None`, leaving the game silent with no message. Low risk on macOS built-in output, real on USB and on other platforms.

Both failures are reported only through `eprintln!("audio: {err}")` in the error callback and a silent `None`, so the player sees nothing.

## P12. Why the tests did not catch any of this

`src/audio/tests/coverage.rs:126-155` iterates `Sfx` with `Who::NONE`, which is not a value the sim produces (the sim always resolves a real `Who`, `src/sim/voices.rs:14-21`). `Who::NONE` waives every brush-conditional silence (`src/audio/route.rs:118-136`), so the test proves a Charge or a Trample "plays" while real ants and dragons reach only the silent arms.

`src/audio/tests/params.rs:87-153` goes further and constructs `Brush::Roman` at size 12, `Brush::Alligator`, and `Event::WaterShock` directly. Those tests are correct as route tests, but they assert behaviour for sources and events the simulation cannot emit.

A useful regression shape would assert from the sim side: run a short round with each unit type and require at least one started voice per expected preset, and require that no `Sfx` the sim emits is silent for the brush that emitted it.

---

## Appendix A: sim emitter to route trace

Every `Sfx` the simulation emits, the route it reaches, and whether it can sound for the source the sim passes.

| Emitter | `Sfx` | Event | Route | Sounds |
|---|---|---|---|---|
| `giant_swing.rs:105` | MeleeHit | Strike | `arms_combat::strike`, Giant arm | yes |
| `voices.rs:29` | Hurt / Death | Hurt / Death | brush arm | yes except brush-silent types |
| `attack_fire.rs:118` | Launch | Shot | `Plays(Shot)` | yes |
| `attack_fire.rs:124` | Flame | Flame | Dragon only | yes for Dragon, silent for Flamethrower |
| `attack.rs:74` | Flame | Flame | Dragon | yes |
| `attack.rs:90` | Splash | Splash | `Voice::Splash` (size 0.6) | yes |
| `attack.rs:65` via `melee.rs:53` | Charge | Charge | ant: no arm | **no** |
| `fire.rs:135` | Ignite | Ignite | people scream 1/3, boar-hit, else empty | partial |
| `trample.rs:126` | Trample | Trample | non-Dragon arm | yes for Boar/Cavalry |
| `stomp.rs:104` | Trample | Trample | Dragon: empty voices | **no** |
| `dragon_landing.rs:110` | Trample | Trample | Dragon, size 3 stops at `size >= 2.8` | **no** |
| `dragon_kick.rs:156` | Trample | Trample | Dragon, empty voices | **no** |
| `slime.rs:146` | Hop | Hop | Slime only | yes |
| `plague_cough.rs:31` | Cough | Cough | people only | yes for people |
| `necromancer.rs:98` | Raise | Raise | `Plays(Spell)` | yes |
| `necromancer_seek.rs:97` | Teleport | Teleport | `Plays(Spell)` | yes |
| `toss.rs:138` | Land / Flop / Splash | Land/Flop/Splash | `Plays` by preset | yes |
| `water_life.rs:90` | Steam | Steam | `Voice::Steam` | yes |
| `water_life.rs:129` | Splash | Splash | voice or preset by size | yes |
| `terrain_peel.rs:28` | Splash | Splash | `Voice::Splash` (unknown who) | yes |
| `step_sound.rs:64` | Step | Step | preset by brush and wet | yes |

Route entries marked **no** are silent in normal play even though a voice starts nowhere: `start_voice` never runs because `Route::silent` yields zero layers.

## Appendix B: unreachable presets in a normal round

Six of the 24 rows never sound:

- `Bite`: only the Strike arms and `Tongue` name a Bite voice, and Strike is Giant-only (P1).
- `Arrow`: only `Bow`, `BowDraw`, `ArrowHit`, `Throw`, `HatOff`, `Bounce`, none emitted (P5, P6).
- `Blast`: only `Explosion`, not emitted (P10).
- `Charge`: only Charge, always silent (P2).
- `Mine`: only `MineArm`, not emitted (P10).
- `Place`: only `Spawn`, not emitted (P10).

The other 18 are reachable. `Preset::Hit` is reached only through the Giant's `Club` layer, so it is one wiring accident away from being dead too.

## Appendix C: what is already known and not re-reported

`PARITY.md:102-103` (rows 79 and 80) already records that the limiter key is approximate and that 24 synth groups stand in for 109 mp3s. This report does not re-count those. P8 touches the same row-80 approximation but reports a narrower, actionable seam: `Gate.row` exists and is read, and is filled for one name of eight. The waveform and sample-bank differences are left as accepted.

