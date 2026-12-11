# Audio: the reference bank, this port's synthesis, and what differs

The reference has two halves. Its **mixer** is ordinary JavaScript in the bundle and is fully
readable. Its **source material** is a bank of recorded mp3s fetched at runtime. This port keeps the
mixer numbers and replaces the bank with short synthesised clips.

The bank index was read on 2026-12-07 from `https://neal.fun/battle-draw/sounds/index.json`
(metadata only; no audio file was downloaded). Plain `curl` gets a Cloudflare challenge (HTTP 403),
but the harness's web fetch returns the JSON, so the index itself is reachable and only the audio
bytes are not.

## 1. The reference system

### Sample bank

- `load()` fetches `/battle-draw/sounds/index.json`, then fetches and decodes every file it lists
  (`c3e6031.pretty.js:7927-7958`). The index maps a sound name to an array of mp3 paths; it carries
  no duration, gain or envelope.
- A voice picks one variant at random from that array (`:8529`).
- The sound table `y` (`:7205-7356`) holds each name's parameters: `volume`, `max` starts per 0.1 s,
  `priority`, `jitter` (default 0.08, `v()` at `:7194-7204`), and optionally `loop`, `held`,
  `perSecond`, `from`, `burst`, `always`, `rate`.

### Signal chain (`:7905-7923`)

source → stereo panner → `sfx` gain → lowpass 8500 Hz, Q 0.5 → master gain 0.8 (0 when muted) →
DynamicsCompressor (threshold −20 dB, knee 20, ratio 3, attack 0.01 s, release 0.25 s) →
destination. Ambient beds connect to `master` after the lowpass (`:7922-7923`).

### Voice (`:8502-8552`)

- 20 concurrent voices; when full, evict the lowest priority, oldest first on a tie, and refuse the
  new sound if the victim outranks it (`:8515-8526`).
- Gain `min(1.5, volume · gain · n · (0.85 + 0.3·random))` (`:8533-8536`).
- Rate `rate · (1 + (2·random − 1) · jitter)` (`:8530-8531`).
- Pan `0.75 · clamp(2x/width − 1, −1, 1)` (`:8498-8501`).
- `n` is a recent-start attenuation `1/√(1 + 0.35·l)` (`:8242`).
- A voice ends with its buffer and `onended` frees it (`:8546-8548`); `delay` shifts its start
  (`:8550`).

### Gates

- Per sound: `ceil(max · (2 − r))` starts per 0.1 s window (`:7704-7722`, `:8240`).
- Overall: 8 starts per 0.1 s, with `always` and `burst` exempt (`:8221`, `:8244`).
- A sound that already started recently is randomly thinned (`:8238-8239`); demand
  `r = clamp((demand − 8)/22)` is smoothed over 1 s (`:8150`, `:8198-8199`).
- `perSecond` budgets cap continuous sources (`:8206-8237`).

### Event routing

The switch at `:7452-7698` turns one simulation event into zero or more named voices, each with its
own gain and rate. Placement is the `H` table (`:7759-7779`, `:8053-8116`), footsteps are
`:8375-8497`, ambient beds `:7959-7981` and `:8563`, flamethrower loops `:8285+`, mine pings
`:8251+`.

## 2. Inventory

The table names 109 sounds (`:7205-7356`). The index has 105 entries and every one is a table name; the table's other four names are
aliases resolved through `from`: `lightning-water` → `lightning` (`:7239-7243`), `pour` → `wade`
(`:7262`), `freeze` → `ice-crack` (`:7263`), `place-mine` → `grenade-bounce` (`:7312`); the lookup
is at `:8067-8071`, `:8185-8192`, `:8506-8510`.

The index lists **255 sample files** across **85 non-empty entries**. Twenty entries are empty
arrays, and `play` refuses a zero-length bank (`:8511`), so those sounds are silent in the
reference. Variant counts (files per name):

- 12 variants: `footstep`, `wade`, `gallop`, `gallop-run`
- 10: `gorilla`, `rat-step`, `place-soldier`
- 9: `splash`, `ape-step`, `hoof`
- 8: `rat-bite`
- 6: `shot-rifle`, `bullet-hit`, `heavy-step`
- 5: `spear`, `zombie`, `rat`, `scream`
- 4: `trample`, `slime-hop`, `cough`, `steam`, `gator-bite`, `frog`
- 3: `lightning`, `boar`, `horse`, `grunt`, `boar-hit`, `hit-solid`, `ice-crack`
- 2: `shot-sniper`, `death`, `splash-big`, `flop`, `cheetah-bite`
- 1: `bow`, `bow-draw`, `arrow-hit`, `throw`, `shuriken-throw`, `grenade-pin`, `grenade-bounce`,
  `raise`, `teleport`, `mine-beep`, `mine-ping`, `slip`, `flame-loop`, `explosion`, `spell`, `club`,
  `ape-smash`, `chest-beat`, `gator`, `gator-hiss`, `piranha-bite`, `snake-bite`, `snake-snap`,
  `zombie-bite`, `slime-hit`, `slime-split`, `frog-tongue`, `giant-hit`, `hat-off`, `tree-uproot`,
  `dragon-roar`, `dragon-breath`, `dragon-land`, `roman-charge`, `roman-charge-crowd`, `amb-fire`,
  `amb-slither`, `amb-march`, `amb-march-crowd`, `ui`, `win`, `ice-break`, `place-roman`,
  `place-archer`, `place-mage`, `place-zombie`, `place-tree`, `cheetah`, `cheetah-hit`
- 0 (present but silent): `ricochet`, `flame`, `ignite`, `thunder`, `curse`, `blade`, `block`,
  `punch`, `smash`, `bite-big`, `bite-small`, `slime`, `giant`, `drum`, `tree-fall`, `amb-water`,
  `amb-gallop`, `dragon-tail`, `wings`, `flame-start`

There are no durations or sizes anywhere in the index: it lists file names only (`<name>-<n>.mp3`),
and an mp3's length lives in its bytes, so durations cannot be recovered without downloading the
audio. That is the one part of the gap this repo cannot close.

### Which events use which sounds

| Event (`:7452-7698`) | Voices |
|---|---|
| Shot | `shot-sniper` for a Sniper, else `shot-rifle` |
| BulletHit | `hit-solid` on a solid hit, else `bullet-hit` |
| Ricochet | `hit-solid` when the hit has no target (`e < 0`), else `ricochet` |
| Bow / BowDraw | `bow` / `bow-draw` |
| WaterShock | 3–8 `lightning-water` voices, staggered |
| Steam / IceCrack / IceBreak | `steam` / `ice-crack` / `ice-break` |
| Cough / HatOff / Bounce | `cough` / `hat-off` / `grenade-bounce` |
| Hop | `slime-hop`, Slime only |
| Hurt | `grunt`, `slime-hit`, `boar-hit`, `cheetah-hit` or `giant-hit` by brush |
| Charge | `gator-hiss` (Alligator); `roman-charge` for a Roman charge of n ≥ 3, plus `roman-charge-crowd` at n ≥ 11 |
| ArrowHit | `hit-solid` on a solid hit, else `arrow-hit` |
| Throw | `shuriken-throw` (Ninja); `grenade-pin` + `throw` (Grenadier); `throw` |
| Explosion | `explosion` |
| Flame | `dragon-breath` (Dragon), nothing (Flamethrower), else `flame` |
| Ignite | `ignite`, plus `scream`, plus `boar-hit` for a Boar |
| Lightning | `lightning` + `thunder` |
| Spell / Curse / Raise / Teleport | `spell` / `curse` / `raise` / `teleport` |
| Strike | per brush: `zombie-bite`, `spear`, `blade`, `cheetah-bite`, `ape-smash` + `club` + `giant`, `ape-smash` + `gorilla`, `punch` + `boar`, `rat-bite` + `rat`, `bite-small`, `gator-bite` + `gator`, `piranha-bite`, `snake-bite` + `snake-snap`, `slime`, `bite-big` + `smash`, default `punch` |
| Block | `block` |
| Trample | `dragon-tail` + `smash` (Dragon); `trample`, plus `boar`, plus `horse` |
| Death | `death`, plus `smash` + `giant` (Giant), `boar`, `gorilla`, `horse`, `gator`, `slime`, or `zombie` when bitten; `death` at 0.35 for Rat/Piranha/Ant |
| Splash | `splash-big` above n 1.2, else `splash` |
| ChestBeat | `chest-beat`, plus `gorilla` |
| TreeFall / TreeUproot | `tree-fall` / `tree-uproot` |
| Slip / Tongue / Split / MineArm | `slip` / `frog-tongue` / `slime-split` / `mine-beep` |
| Flop / Land | `flop` / `death` |
| Roar / Descend / Flap | `dragon-roar` / `dragon-land` / `wings` twice |

Outside the switch: placement plays `place-soldier`, `place-roman`, `place-archer`, `place-mage`,
`place-zombie`, `place-tree`, `hoof`, `ape-step` or the `giant-hit` + `death` pair by brush
(`:7759-7779`, `:8053-8116`); footsteps pick `footstep`, `wade`, `rat-step`, `heavy-step`,
`gallop`, `gallop-run` or `ape-step` (`:8375-8497`); ambient beds loop `amb-fire`, `amb-water`,
`amb-gallop`, `amb-slither`, `amb-march`, `amb-march-crowd` (`:8563`); a flamethrower loops
`flame-loop` (its `flame-start` entry is empty, `:8285+`); `pour` and `freeze` fire on their own
throttles (`:7998-8035`); `win` and `ui` are called directly (`:8118-8136`).

## 3. What this repo ships

`src/audio.rs` defines seven `Sfx` variants (`:51-66`) and the constants; `src/audio/synth.rs` holds
the clip table and the synthesiser; `src/audio/mixer.rs` the voice pool and master stage;
`src/audio/gates.rs` the two start-rate windows; `src/audio/master.rs` the compressor;
`src/audio/events.rs` the 1024-slot event ring; `src/audio/device.rs` the cpal output.

### Ported exactly (numbers extracted from the bundle)

- 20-voice cap, lowest-priority eviction, oldest-first tie, and refusal when the victim outranks the
  newcomer (`src/audio/mixer.rs:102-120`; bundle `:8515-8526`).
- Voice gain shape `volume · size · (0.85 + 0.3r)` capped at 1.5 (`mixer.rs:95-98`;
  `:8533-8536`), without the reference's `n` factor.
- Rate jitter `1 + (2r − 1) · jitter` (`mixer.rs:99-100`; `:8530-8531`).
- 8 starts per 0.1 s frame and `max` starts per sound per 0.1 s window (`gates.rs`;
  `:8221-8245`, `:7704-7722`).
- Master gain 0.8, mute to exact silence (`audio.rs:31`, `mixer.rs:176-186`; `:7913`).
- Compressor threshold 0.1 (−20 dB), ratio 3, attack 0.01 s, release 0.25 s (`master.rs`;
  `:7906-7910`).
- 1024-slot event ring with a monotonic writer and a reader that skips overflow
  (`events.rs:1-100`; `:11649-11677`).
- Held `flame-loop` bed: one looping voice per live Flamethrower whose attack pose is above zero,
  capped at four, with a 0.05 s fade-in and a 0.3 s release (`mixer/bed.rs`, `beds.rs`,
  `sim/voices.rs`; `:7223`, `:8285-8373`). The loop is synthesised at 2.0 s with a 60 ms
  equal-power seam crossfade.

### Not ported (and visible in the code)

- **Stereo.** Ours is mono: no panner, and `device.rs` copies one sample to every channel. The
  reference pans each voice by battlefield x, up to ±0.75.
- **The 8.5 kHz lowpass.** Cited in `master.rs`'s own doc comment but not implemented.
- **The demand thinning and recent-start attenuation.** Ours enforces only the hard caps; the
  reference also randomly drops a sound that started recently and scales its gain by
  `1/√(1 + 0.35l)`.
- **Ambient beds.** The four ambience loops (`:8609-8612`) are absent; the flamethrower's
  `flame-loop` bed is present (`mixer/bed.rs`, `beds.rs`) and is started and released from the
  sim's own unit state each frame.
- **Variant selection.** One clip per `Sfx`, where the reference picks among up to 12 recorded
  takes.
- **Compressor knee.** The reference node has a 20 dB knee; `master.rs` is a hard-knee one-pole
  approximation.
- **A safety soft limiter before the master** (`x/(1+|x|)`, `mixer.rs:168-170`) that the reference
  does not have. It is an addition, not a port.
- **A non-finite input guard** on the pan and the master gain (`src/audio/mixer/pan.rs:5-9`,
  `mixer.rs:96-101`). `f32::clamp` passes NaN through, so one non-finite pan left every later
  sample of the master bus NaN; a non-finite `x` is treated as the centre and a non-finite gain
  is ignored. An addition, not a port.
- **Event payload.** The ring carries kind and size only; the reference ring carries kind, x, y,
  size and who (`:11650-11677`), and the position is what feeds its panning.

### What the simulation actually asks for

Only three of the seven are emitted by the sim: `MeleeHit` and `Death` on any damage
(`src/sim/damage.rs:119-149`) and `Launch` on a shot (`src/sim/attack_fire.rs:96`). `UiClick` and
`Victory` are played by the app (`src/app.rs:57`, `:134`). `Impact` and `Spawn` are defined but
never emitted. The reference distinguishes Strike, BulletHit, ArrowHit, Explosion, Splash and dozens
more event kinds; this sim currently flattens them into the three above.

## 4. Per-sound reconstruction parameters

The reference values are extracted; the waveform columns are reconstructed to sit under the
extracted budget. All seven rows live in `SPECS` (`src/audio/synth.rs:28-113`) and are consumed by
`Mixer::new` (`src/audio/mixer.rs:48-60`).

| `Sfx` | Reference source | Extracted budget | Reconstructed clip | Length |
|---|---|---|---|---|
| MeleeHit | Strike: `blade` / `spear` / `punch` (`blade` and `punch` have no samples) | `blade` 0.22, max 2, prio 3, jit 0.1 | 190 → 92 Hz, attack 2 ms, decay 85 ms, noise 0.35 | 87 ms |
| Death | `death` | 0.2, max 3, prio 4, jit 0.1 | 150 → 58 Hz, 6 ms, 280 ms, noise 0.18 | 286 ms |
| Launch | `shot-rifle`, `bow` | `shot-rifle` 0.2645, max 2, prio 4, jit 0.08 | 320 → 620 Hz, 1 ms, 70 ms, noise 0.30 | 71 ms |
| Impact | `bullet-hit`, `arrow-hit`, `hit-solid`, `ricochet` | `bullet-hit` 0.3, max 2, prio 4; `arrow-hit` jit 0.12 | 780 → 210 Hz, 1 ms, 60 ms, noise 0.55 | 61 ms |
| Spawn | `place-soldier` and its siblings | 0.1, max 99, prio 10, jit 0 | 520 → 780 Hz, 3 ms, 50 ms, no noise | 53 ms |
| UiClick | `ui` | 0.3, max 2, prio 10, jit 0.05 | 900 Hz flat, 1 ms, 35 ms, no noise | 36 ms |
| Victory | `win` | 0.55, max 1, prio 10, jit 0 | 523 → 784 Hz, 4 ms, 700 ms, no noise | 704 ms |

The synthesis is a swept triangle plus a linear-congruential noise burst under one attack and a
squared decay, peak-normalised so the extracted `volume` is the only gain applied
(`src/audio/synth.rs:125-150`).

## 5. Why the original samples are not shipped

They are the original author's assets, and this repo ships no original assets: no sprites, no
sounds, only the Luckiest Guy font under its Apache-2.0 licence (`README.md:11-12`, `AGENTS.md`).
The mp3s are fetched from the live site by the reference and are never copied into this tree. The
index listing above is metadata about them, not the audio.

## 6. What a listener would hear differently

- **Timbre.** Every sound is a short synthetic blip: a swept triangle with a noise layer. There is
  no recorded character at all, no sword ring, gun crack, animal vocalisation or wet splash.
- **No variation.** Repeats differ only in rate and gain; the reference draws among up to 12
  recorded takes per sound.
- **No stereo.** The reference spreads voices across the field; ours is centred.
- **Brighter.** Without the 8.5 kHz lowpass the noise-heavy impacts are harsher than the reference.
- **Busier in a crowd.** Without demand thinning and the recent-start attenuation, dense fights
  stack more voices at full gain, up to the 20-voice cap.
- **Some sounds that are silent upstream play here.** `blade` and `punch` are empty in the
  reference bank, but this port's single `MeleeHit` clip covers every strike, so a Knight's sword or
  a bare punch is audible here and silent upstream. The other empty entries (`block`, `slime`,
  `giant`, `smash`, `bite-big`, `bite-small`, `tree-fall`, `thunder`, `curse`, `ricochet`, `ignite`,
  `flame`, `wings`, `dragon-tail`, `drum`, `amb-water`, `amb-gallop`, `flame-start`) have no
  counterpart here either.
- **Most of the reference has no counterpart.** There are seven sounds here against 109 named
  upstream: no explosions, splashes, footsteps, animal calls, ambient beds, placement variety,
  per-brush strike sounds or per-event rate windows.
- **Durations differ.** Ours are 36–704 ms by the table above; the reference's are the mp3s' own
  lengths, which are unknown here.
- **The same in both:** the 20-voice priority policy, the 8-per-frame and per-sound windows, the
  0.8 master gain, the compressor's threshold/ratio/attack/release, and mute.

## 7. What changed in this pass

Nothing in the synthesis. The index exposes only file names and variant counts: no durations, no
envelopes, no gains. There is therefore no recoverable clip parameter to retune, and the SPECS table
stands as reconstructed. The only new fact that could feed a future pass is the variant count per
sound, and that describes the original takes rather than any synthesised parameter.

## 8. What cannot be recovered

- Durations, spectral content or envelopes of the original samples, without downloading the audio.
- Which mp3 a given reference event would draw, which is random per voice.
- Whether the bank has changed since the bundle was captured; the index was read live and matches
  the table's names except for the four aliases.
