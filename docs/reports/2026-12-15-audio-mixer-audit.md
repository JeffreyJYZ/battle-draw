# 2026-12-15 audio mixer audit: are our gates and levels the bundle's numbers?

Read-only. No source edited, no capture taken, no `cargo` or build run. Tree read at `8153972` on `verify/main-2026-12-15`; the only untracked file was the brief. Bundle line numbers are in `docs/research/assets/c3e6031.pretty.js` (`c3`). All arithmetic below was computed from the cited source numbers, not from a render.

## Verdict first

Row 79's current delta ("0.1 s window keyed by voice/event/preset name; names without a modelled identity still share a key, and only 24 preset rows exist") describes a structural simplification that does not bind for the events the sim emits. The mixer arithmetic has two separate, fixable mismatches that the row does not mention:

1. `src/audio/mixer/play.rs:103` multiplies voice gain by the raw event `size`. The bundle never does this: its size is already inside the arm's `t.gain` at `c3:7422-7437`, and `play` multiplies only `volume * t.gain * attenuation * jitter` (`c3:8533-8536`). Several arms port that size-dependent `t.gain` into `Layer::gain` as well, so those sounds apply size twice. This is audible at default volume for every emitted event whose size is not 1.
2. `src/audio/mixer/mix.rs:40-42` applies `s/(1+|s|)` to every pre-master sample. The bundle has no waveshaper. The filter adds 1.6 to 11 percent harmonic distortion and up to 7.96 dB of level loss on a single loud voice. It is audible on ordinary hits, not only on large battles.

Everything else in the brief's list either matches exactly or is a non-binding structural difference. Details and numbers follow.

## 1. The bundle's mixer, with lines

### Output graph (`c3:7895-7925`)

| Node | Setting | Lines |
|---|---|---|
| master gain | `0.8` when unmuted, `0` when muted | `c3:7912-7914` |
| compressor | threshold `-20` dB (`0.1` linear), knee `20` dB, ratio `3`, attack `0.01` s, release `0.25` s | `c3:7905-7911` |
| sfx path | `sfx` gain (default 1) → lowpass `8500` Hz, `Q = 0.5` → master | `c3:7915-7921` |
| bed path | `bedBus` gain (default 1) → master, **no lowpass** | `c3:7922-7923` |
| mute | master gain ramps with `setTargetAtTime(…, 0.05)` | `c3:7988-7994` |

There is no ducking or sidechain anywhere in the audio graph. An `rg -o -i 'duck|sidechain'` over `c3` hits only shader/pose code (lines 22209 and later). Priority affects start ranking and voice stealing only.

### One voice (`c3:8502-8552`)

- Take: `buffers[floor(random * bank.length)]` (`:8529`). Bank sizes are per name, from `index.json` (`:7930-7931`).
- Rate: `t.rate * (1 + (2r - 1) * row.jitter)` (`:8530-8531`).
- Gain: `min(1.5, row.volume * t.gain * n * (0.85 + 0.3r))` (`:8533-8536`). The third argument `n` is the recent-start attenuation `1/sqrt(1 + 0.35*l)` (`:8242`), not the event magnitude. Every other `this.play` call passes `1` as that argument (`:8006-8014`, `:8119`), which confirms it.
- Event magnitude `size` is consumed inside `L(kind, who, n, random, r)` by the second argument of `l(id, gain, rate, delay)` (`:7419-7438`), for example `l("trample", min(1.4, 0.5 + 0.5*n), R(n))` (`:7625`) and `l("flame")` with gain 1 (`:7536-7541`). It is never multiplied again by `play`.
- Pan: `0.75 * clamp(2x/width - 1, -1, 1)`, width floored at 1 (`:8498-8501`), then a WebAudio `StereoPannerNode` equal-power split (`:8537-8538`).
- Sum: plain bus addition of every voice gain node into `sfx` (`:8538`, `:7921`); no pre-master compressor or waveshaper.
- Cap: `playing.length >= 20` (`:8515`). Victim is lowest `priority`, oldest `started` on a tie (`:8517-8524`); a new voice is refused if the victim outranks it (`:8525`). The stolen voice is faded with `setTargetAtTime(0, now, 0.015)` and stopped at `now + 0.08` (`:8553-8561`).
- Delayed starts hold a `playing` slot and start at `currentTime + delay` (`:8550`).

### Frame and gates (`c3:7702-7729`, `c3:8150-8245`)

- `r = clamp((demand - 8)/22)` (`:8150`).
- Rank `10*priority + min(9, size*t.gain*3)`, stable descending sort (`:8167-8177`, `:8214`).
- Demand and `asked` decay with `x = exp(-max(0, dt)/1)`; `demand = demand*x + f`, every `asked` entry `*= x`, then one count per budgeted voice (`:8198-8213`). `f` counts requested voices whose bank has samples (`:8182-8197`).
- Frame cap: at most 8 starts per 0.1 s, exempt for `always || burst` (`:8221-8225`, prune at `:8244-8245`).
- Per-second budget: accept when `random < perSecond / max(perSecond, asked)` (`:8228-8237`).
- Thinning: reject when not `burst`, `l > 0` and `random*(1 + 0.6*l*r) >= 1` (`:8238-8239`).
- Per-name limiter: `ceil(max * (2 - r))` starts in a 0.1 s window, `max` defaulting to 2, entries expire at `time - t >= 0.1` (`:7704-7722`, `:8240`, `:7718`).
- Attenuation `1/sqrt(1 + 0.35*l)` (`:8242`), where `l = recent` (`:7723-7729`).
- Names carry their own row and flags: 11 gated names with exact `v(volume, max, priority, jitter)` values and `perSecond` budgets at `:7225-7281`, the only `burst` at `:7239-7243`, the two `always` flags at `:7250-7251`. `v`'s default jitter is 0.08 (`:7194-7204`).

## 2. Ours, with lines

| Part | Ours | Lines |
|---|---|---|
| master gain | `MASTER_GAIN = 0.8`, clamped to 0..1 | `src/audio.rs:242-243`, `mixer.rs:115-120` |
| voice cap | `VOICES = 20` | `src/audio.rs:244-245` |
| voice peak | `VOICE_PEAK = 1.5` | `src/audio.rs:246-247` |
| frame cap, window | `FRAME_STARTS = 8`, `WINDOW = 0.1` | `src/audio.rs:248-252` |
| compressor constants | threshold `0.1` (-20 dB), knee 20, ratio 3, attack 0.01, release 0.25 | `src/audio.rs:253-259` |
| compressor curve | static soft-knee dB curve, one-pole peak envelope, final clamp | `master.rs:104-133` |
| lowpass | 8500 Hz, Q `0.5` interpreted as `10^(0.5/20)` linear Q | `master.rs:10-12`, `:58-82` |
| voice gain | `min(1.5, volume * layer.gain * size.max(0) * jitter * near)` | `play.rs:98-104` |
| pan and split | `0.75*clamp(2x/width-1,-1,1)`, `cos/sin((pan+1)*pi/4)` | `mixer/pan.rs:7-16` |
| rank | `10*priority + min(9, size*layer.gain*3)`, stable descending sort | `frame.rs:61-70`, `:89-95` |
| demand, `asked` | `exp(-dt)`, `demand*x + audible`, `asked *= x` | `gates.rs:77-98` |
| frame cap and budget | `exempt || in_window < 8`; `random < perSecond/max(perSecond, asked)` | `gates.rs:100-121` |
| thinning, attenuation | `!burst && recent>0 && random*(1+0.6*l*r)>=1`; `1/sqrt(1+0.35*l)` | `mixer.rs:161-166`, `:155-159` |
| limiter window | `ceil(max_window*(2-r))` starts in 0.1 s, capped at `GATE_STARTS = 64` | `gates.rs:143-169`, `:14-21` |
| name rows and flags | all 11 gated names, exact values | `names.rs:81-184` |
| voice stealing | lowest priority, oldest start on tie, refuse if victim outranks; slot overwritten with no fade | `play.rs:107-125` |
| pre-master sum | plain sum, then `s/(1+|s|)` on every sample | `mix.rs:11-43` |
| mute | output zeroed immediately, bus reset | `mix.rs:48-60` |

## 3. Per-part comparison

| Part | Bundle | Ours | Class | Audible at default volume? |
|---|---|---|---|---|
| Master gain | 0.8 (`c3:7913`) | 0.8 (`audio.rs:243`) | match | no difference |
| SFX lowpass | 8500 Hz, Q 0.5 (`c3:7915-7919`) | 8500 Hz, Q 0.5 (`master.rs:10-12`) | match | no difference |
| Bed routing | beds bypass lowpass (`c3:7922-7923`) | beds share the SFX lowpass (`mix.rs:39`, `:55-59`) | mismatch, inaudible | no: bed tone is 70/187 Hz and its noise is one-pole filtered at `0.05` of 48 kHz, about 382 Hz (`synth.rs:103-111`, `presets.rs:223-229`). A 2-pole 8.5 kHz lowpass is under 0.01 dB there. |
| Compressor constants | -20 dB / 20 / 3 / 0.01 / 0.25 (`c3:7905-7911`) | 0.1 / 20 / 3 / 0.01 / 0.25 (`audio.rs:253-259`) | match | no difference in the static curve; `master.rs:148-175` pins transparency below the knee and the 3:1 slope above it |
| Compressor detector | WebAudio `DynamicsCompressorNode` | one-pole peak detector, static curve (`master.rs:104-133`) | deliberate simplification | transient only; no constant to change, the node's own numbers are exact |
| Pre-master summing | plain addition (`c3:8538`, `:7921`) | addition plus `s/(1+|s|)` (`mix.rs:40-42`) | **mismatch** | **yes.** See 4. |
| Event size in voice gain | size folded into `t.gain` only (`c3:7422-7438`, `:8533-8536`) | `layer.gain` ported from `t.gain`, then multiplied by `size` again (`play.rs:103`) | **mismatch** | **yes.** See 4. |
| Voice peak clamp | `min(1.5, …)` (`c3:8535`) | `min(…, 1.5)` (`audio.rs:247`) | match | no difference in the constant, but our extra size term reaches it more often |
| Pan and equal-power split | `0.75*clamp(2x/w-1)`, StereoPanner (`c3:8498-8501`, `:8537-8538`) | identical formula and `cos/sin((pan+1)*pi/4)` (`pan.rs:7-16`) | match | no difference |
| Voice cap and victim choice | 20, lowest priority then oldest, refuse if victim outranks (`c3:8515-8525`) | 20, same comparison (`play.rs:107-125`) | match | no difference in the rule |
| Stolen-voice release | 0.015 s fade, stop at +0.08 s (`c3:8553-8561`) | slot overwritten immediately (`play.rs:127-141`) | mismatch | yes, a click when all 20 voices are live; no constant to tune, the fade and tail are absent |
| Distance/spatial attenuation | none; only pan | none; only pan | match | no difference |
| Recent-start attenuation | `1/sqrt(1+0.35*l)` (`c3:8242`) | same (`mixer.rs:155-159`) | match | no difference |
| Demand `r` and thinning | `clamp((demand-8)/22)`, `random*(1+0.6*l*r)>=1` (`c3:8150`, `:8238-8239`) | same (`gates.rs:77-79`, `mixer.rs:161-166`) | match | no difference |
| Frame cap and perSecond | 8, exempt `always||burst`; `c/max(c,asked)` (`c3:8221-8237`) | same (`gates.rs:100-121`) | match | no difference |
| Per-name limiter window | `ceil(max*(2-r))`, unbounded map (`c3:7704-7722`, `:8240`) | `ceil(max*(2-r))` capped at 64 (`gates.rs:154-169`) | simplification, non-binding | no: frame cap 8 binds for ordinary names; the exempt names peak at `ceil(12*2)=24` (lightning-water) and `ceil(1*2)=2` (the two Roman charges), all under 64 |
| Name-map capacity | unbounded `Map` (`c3:7702`) | `MAX_NAMES = 128` (`gates.rs:19-21`) | simplification, non-binding | no: total possible keys are 44 voices + 46 events + 24 presets = 114 (`voice.rs`, `catalog.rs`, `presets.rs:44`), under 128 |
| Key identity | keyed by reference name (`c3:7702`, `:8240`) | `Key::Voice` for named layers, `Key::Event` for direct event routes, `Key::Preset` for `step` (`names.rs:26-36`) | deliberate simplification, non-binding here | no: every direct event route and every `step` route creates exactly one layer (`route.rs:45-47`, `:141-143`), and all gated names use `Key::Voice` (`layer.rs:32-41`). The sim's `BulletHit` emitter always passes `Who::NONE` (`projectile_step.rs:135`), so only the `bullet-hit` branch of `c3:7455-7458` can occur. No two distinct names share a key inside one emitted event. |
| Name rows and flags | exact for 11 gated names (`c3:7225-7281`) | exact for the same 11 (`names.rs:81-184`) | match | no difference |
| Mute | 0.05 s gain ramp (`c3:7990-7993`) | instant zero (`mix.rs:50-54`) | mismatch | a click at the toggle; outside the brief's core list |

For non-gated names our preset row can differ from the name's own row, for example `shot-sniper` priority 6 (`c3:7207`) against our Shot row priority 4 (`presets.rs:117-126`). That changes rank and steal order only under voice pressure and belongs to row 80's accepted bank simplification, not to the gate arithmetic.

## 4. Audibility arithmetic

Pre-master `s/(1+|s|)` (`mix.rs:41`):

| Input `s` | Output | Level change | Harmonic distortion of a sine at that amplitude |
|---|---|---|---|
| 0.1 | 0.0909 | -0.83 dB | 1.62% |
| 0.3 | 0.2308 | -2.28 dB | 4.40% |
| 0.5 | 0.3333 | -3.52 dB | 6.70% |
| 1.0 | 0.5000 | -6.02 dB | 11.12% |
| 1.5 | 0.6000 | -7.96 dB | about 14% |

The distortion column is a 32768-point Fourier decomposition of `A*sin(theta)` through the shaper, odd harmonics 3, 5 and 7; the bundle's compressor is a time-varying gain and adds no harmonics at steady level. With master 0.8 and the 3:1 curve above the -20 dB threshold, a steady pre-limit amplitude of 1.0 gives about 0.200 at the bundle's output but 0.159 through ours, a 2.0 dB loss plus the distortion.

The extra `size` factor (`play.rs:103`), with the bundle's own arm gains:

| Event, emitted size | Bundle `t.gain` and volume | Ours after the extra size | Result at default master, steady compressor |
|---|---|---|---|
| `Flame` at size 3 (`sim/attack.rs:75`, bundle `l("flame")` at `c3:7536-7541`, volume 0.22 at `c3:7235`; ours reads the Fire row's 0.45 at `presets.rs:145-146`, a row-80 difference) | pre-limit 0.22, output 0.115 | pre-limit 1.35, shaper 0.574, output 0.166 | +3.2 dB plus distortion; two seams stacked |
| `Trample` at size 1.6 (`sim/stomp.rs:37`, `:102-104`, bundle `min(1.4, 0.5+0.5n)` at `c3:7625`, volume 0.4 at `c3:7269`, ours `arms_combat.rs:117-121`) | pre-limit 0.52, output 0.161 | pre-limit 0.832, shaper 0.454, output 0.154 | about level-matched after compression, but the shaper still distorts |
| `Splash` at size 0.35 (`sim/terrain_consts.rs:23`, bundle `min(1, 0.4+0.6n)` at `c3:7663-7670`, volume 0.22 at `c3:7280`) | pre-limit 0.134, output 0.087 | pre-limit 0.077, shaper 0.072, output 0.054 | -4.0 dB, clearly quieter |

The raw size factor is -9.12 dB at 0.35, -4.44 dB at 0.6, +6.02 dB at 2.0, +7.96 dB at 2.5 and +9.54 dB at 3.0. The shaper partly cancels the loud end, which is why the stomp example is level-matched after the master bus, but it cannot cancel the quiet end. A peel landing in water is audibly quieter than the reference; a stomp is distorted.

## 5. Verdict and exact fixes

1. **Fixable:** delete the `* size.max(0.0)` factor at `src/audio/mixer/play.rs:103`. Its bundle counterpart does not exist (`c3:8533-8536`). To keep the direct event routes correct, their `Layer::gain` must first carry the arm's `l(id, gain, …)` second argument (`c3:7419-7438`), as `route.rs:141-143` and `route.rs:45-47` currently create gain-1 layers. The named arms already carry their `t.gain` in `Layer::gain` (`arms.rs:43-46`, `:73`, `arms_combat.rs:117-121`), so they would become exact.
2. **Fixable:** delete the waveshaper loop at `src/audio/mixer/mix.rs:40-42`. The bundle sums voices linearly into `sfx` (`c3:8538`, `:7921`) and relies on the master compressor (`c3:7905-7911`), which ours already implements. There is no constant to retune; the function itself is the addition.
3. **Fixable, lower impact:** add the stolen-voice fade and 80 ms tail of `c3:8553-8561` to the steal path at `play.rs:107-125`, and the 0.05 s mute ramp of `c3:7990-7993` to `mix.rs:50-54`. These matter only at the voice cap and at a mute toggle.
4. **No fix needed, measured reasons:** the bed lowpass difference is under 0.01 dB because bed energy sits near 70-187 Hz plus a 382 Hz-filtered noise band; the 64-start cap is above every reachable exempt window (24 maximum); the 128-name cap is above the 114 possible keys; the key collapse cannot bind because every unmodelled-name route emits one layer and all gated names keep their own key.
5. **Structural, accepted:** one-pole peak detector instead of the WebAudio detector, four synthesised takes instead of per-name recorded banks, and preset rows for non-gated names. Their constants match where the bundle states them.

Row 79 should stay `differs`, but its delta should name items 1 and 2, not the limiter-key simplification alone.

## 6. Proposed PARITY row text

| # | Behaviour | Status | Ours | Bundle | Delta |
|---|---|---|---|---|---|
| 79 | Audio mixer and gates | differs | `audio/mixer/play.rs:98-125`, `mix.rs:39-60`, `gates.rs:74-169`, `names.rs:81-184` | `c3:7205-7356`, `:7704-7729`, `:8150-8242`, `:7905-7923`, `:8498-8561` | All 11 gated rows, both 0.1 s windows, the 8-start frame cap, `perSecond` odds, thinning, attenuation `1/sqrt(1+0.35l)`, rank `10p+min(9,3sg)`, pan, 20-voice cap and master/compressor constants agree exactly. Two unlisted arithmetic mismatches remain: `play.rs:103` multiplies gain by event `size` again although the bundle has already folded it into `t.gain` (`c3:7422-7438`, `:8533-8536`), giving -9.1 dB at size 0.35 and +9.5 dB at size 3 before the cap; `mix.rs:40-42` adds an `s/(1+|s|)` pre-master waveshaper the bundle lacks, -3.5 dB and 6.7% THD at amplitude 0.5. Stolen voices are cut without the bundle's 0.015 s fade and 0.08 s tail (`c3:8553-8561`). The `Key::Voice`/`Event`/`Preset` simplification and 64-start, 128-name caps do not bind for emitted events. |
| 80 | Audio sound set | differs | `audio/presets.rs:108-205`, `synth.rs:34-90`, `catalog.rs` | `c3:7205-7356`, `:7930-7931`, `:8529` | 24 synthesised groups with 4 takes for 109 named mp3s; originals unshippable. The 11 gated names keep their exact rows and flags (`names.rs:81-184`), and the take/rate/gain jitter formulas match (`play.rs:98-100`, `c3:8529-8536`); non-gated names inherit their group's representative volume, priority, max and jitter, so individual names such as `shot-sniper` (priority 6, `c3:7207`) differ from our Shot row (priority 4). Accepted divergence. |
