# 2026-12-15 — fear field audit against the bundle

Read-only audit of `PARITY.md` row 9. No source edits, no captures, no build. Sources: `c3e6031.pretty.js`
(hereafter `c3`), `src/sim/fear.rs`, `src/sim/step.rs`, `src/sim/morale.rs`, `src/sim/morale_table.rs`,
`src/sim/damage.rs`, `src/sim/attack_fire.rs`, `src/sim/explosion.rs`, `src/sim/state.rs`,
`src/sim/step_move.rs`, `src/sim/battle.rs`, `src/sim/anim.rs`, `src/sim/fear_tests.rs`.

## 1. The bundle's fear field

Module 494 (`c3:12997-13111`) defines field class `f`, exported as `k.a` (`c3:13005-13007`), constructed
once as `new k.a(w.b)` (`c3:6784`). Module 380 exports `w.b = 40` (`c3:10868`), so the cell size is 40 px.

**Layering** (`c3:13008`, `13039-13041`):

- `o = n(367)`; module 367 exports `b = r` with `r = 27` (`c3:10547-10548`, `10593`). Hence `o.b = 27`.
- `l = o.b = 27`, `h = o.b + 1 = 28`.
- `d = [...Array.from({ length: o.b }, () => 4), 1.5]` = 27 entries of `4`, then `1.5`.
- There are 28 layers: indices 0-26 are the 27 factions, index 27 (`l`, exported as `k.b`, `c3:13002-13004`) is
  the single shared noise layer. `k.c` is the identity `c(t){return t}` (`c3:12999-13001`, `13036-13038`),
  so a faction id is used directly as its layer index.

**Decay** (`c3:13098-13107`): `Math.pow(0.5, dt / d[t])` per layer, then `data[t] = n < 1e-4 ? 0 : n`.
Called once per frame as `this.fields.decay(w.a)` (`c3:6844`), with `w.a = 1/60` (`c3:10858`). Because the
factor is time-based, frame rate does not change total decay over a given simulated time.

**Splat** (`c3:13060-13077`): layer `t`, centre `e,n`, amplitude `o`, radius `r`; for every cell centre within
the radius, `data[row*cols + col] += o * (1 - sqrt(dx*dx + dy*dy) / r)` when that factor is positive.

**Sample** (`c3:13078-13097`): bilinear interpolation over cell centres, clamped at the field edges.

**Sources and weights**:

| Source | Bundle call | Layer | Amplitude | Radius |
|---|---|---|---|---|
| Death | `fields.splat(Object(k.c)(u.faction[i]), u.x[i], u.y[i], O.c[c].morale.deathFear, 90)` (`c3:6613-6619`) | dead unit's faction | `deathFear` | 90 |
| Morale break | `n.splat(Object(k.c)(u.faction[i]), u.x[i], u.y[i], c.panicFear, 70)` (`c3:6133-6139`) | breaking unit's faction | `panicFear` | 70 |
| Shot | `t.fields.splat(c.b, u.x[i], u.y[i], 0.4, n.noiseRadius)` (`c3:11493`) | noise | 0.4 | `noiseRadius` |
| Explosion | `t.fields.splat(c.b, e, n, 1.2, l.noiseRadius)` (`c3:11183`) | noise | 1.2 | `noiseRadius` |

**Consumption** (`c3:6092-6093`, `6110-6115`): `u.fear[i] = o.sample(Object(k.c)(E), S, M)` and
`u.noise[i] = o.sample(k.b, S, M)` are read at the unit's feet. The morale pass computes
`f = baseline*bravery - max(0, odds-1)*oddsWeight - fear*fearWeight - casualty*casualtyWeight -
wound*woundWeight` (`c3:6110-6115`) and breaks the unit when `m < breakAt` (`c3:6123-6139`). The noise sample
is read separately by the Boar brain, which snaps it to Alert above 0.5 (`c3:22582`).

There is no global amplitude multiplier in the bundle: the extracted amplitudes and weights are used verbatim
(effective scale 1.0).

## 2. Ours

`src/sim/fear.rs`: `CELL = 40.0` (line 30), `HALF_LIFE = 4.0` (32), `NOISE_HALF_LIFE = 1.5` (34),
`MIN_VALUE = 1e-3` (39), `SCALE = 0.3` (44), `TEAMS = 2` (46), `NOISE = 2` (48), `LAYERS = 3` (50),
`HALF_LIVES = [4.0, 4.0, 1.5]` (52), `DEATH_RADIUS = 90.0` (54), `PANIC_RADIUS = 70.0` (56).
`splat_at` (110-131) applies the same `amount * (1 - dist/radius)` falloff at cell centres with the same
bounds; `sample_at` (144-158) is the same edge-clamped bilinear sample; `decay` (162-171) computes
`0.5f32.det_powf(dt / half_life)` and zeroes values below `MIN_VALUE`. `det_powf` is `libm::powf`
(`fmath.rs:77-79`), the same function as `Math.pow`. `battle.rs:60-62` calls `decay(dt)` once per tick.

Sources in our code:

| Source | Ours | Amplitude | Radius |
|---|---|---|---|
| Death | `damage.rs:133-142` splats `team`, `death_fear`, `DEATH_RADIUS` | `deathFear * SCALE` (`morale_table.rs:84`) | 90 |
| Panic | `step.rs:119-130` splats `team`, `panic`, `PANIC_RADIUS` | `panicFear * SCALE` (`morale_table.rs:85`) | 70 |
| Shot | `attack_fire.rs:116-117` splats noise, 0.4, `p.noise()` | 0.4, unscaled | `noiseRadius` |
| Explosion | `explosion.rs:29-30`, `106-109` splats noise, `BLAST_NOISE`, `b.noise_radius` | 1.2, unscaled | `noiseRadius` |

Consumption: `step.rs:93-99` samples the unit's team layer and the noise layer into `u.fear` and
`u.noise`. `morale.rs:36-44` computes the same target formula with `fear * m.fear_weight`; `morale_table.rs:74`
stores `fear_weight = fear * SCALE`. `state.rs:128-149` (`decide_full`) reads morale through
`morale::breaks`/`morale::rallies` and returns `FLEE`; `step_move.rs:139-169` (`flee_goal`) steers with the
negated threat vector. `anim.rs:109-113` also uses a positive fear sample as the mood target, which is
animation, not movement.

## 3. Per-item comparison

| Item | Bundle | Ours | Verdict |
|---|---|---|---|
| Cell size | 40 (`c3:10868`) | `CELL = 40.0` | **Match** |
| Decay law | `pow(0.5, dt/halfLife)` (`c3:13100`) | `libm::powf(0.5, dt/halfLife)` | **Match** |
| Decay cadence | once per frame, `w.a` (`c3:6844`) | once per tick, `dt` (`battle.rs:62`) | **Match** (time-based, frame-rate independent) |
| Faction half-life | 4 s, 27 entries (`c3:13041`) | 4 s, 2 entries | **Named divergence** (layering) on count; the value 4.0 matches |
| Noise half-life | 1.5 s (`c3:13041`) | `NOISE_HALF_LIFE = 1.5` | **Match** |
| Splat falloff and bounds | linear, cell centres (`c3:13060-13077`) | identical (`fear.rs:110-131`) | **Match** |
| Sample | clamped bilinear (`c3:13078-13096`) | identical (`fear.rs:144-158`) | **Match** |
| Death source, radius | faction, `deathFear`, 90 (`c3:6613`) | team, `deathFear*0.3`, 90 | **Match** on source/radius; amplitude is the **named divergence** |
| Panic source, radius | faction, `panicFear`, 70 (`c3:6133`) | team, `panicFear*0.3`, 70 | **Match** on source/radius; amplitude is the **named divergence** |
| Shot noise source | noise, 0.4, `noiseRadius` (`c3:11493`) | noise, 0.4, `noiseRadius` | **Match** |
| Explosion noise source | noise, 1.2, `noiseRadius` (`c3:11183`) | noise, 1.2, `noiseRadius` | **Match** |
| Floor | 1e-4 (`c3:13104`) | 1e-3 | **Named divergence** |
| Overall amplitude | 1.0 (no scale) | `SCALE = 0.3` on faction fear and all fear weights | **Named divergence**, kept by the user |
| Layering | 27 faction layers + 1 noise = 28 | 2 team layers + 1 noise = 3 | **Named divergence** |

### Behavioural size of the three named divergences

- **Floor, 1e-3 vs 1e-4.** The residual difference at the cut is at most `9e-4` of field value. The largest
  `fear_weight` in the table is 0.06 (Ape; `morale_table.rs:105`), so the largest morale-target difference the
  floor alone can make is about `5.4e-4`, against break thresholds of 0.12-0.30. From a peak of 1.0, the bundle
  tail persists for `log2(1e4) ≈ 13.3` half-lives (about 53 s) versus about 40 s at 1e-3, but the entire extra
  span is sub-threshold. Effect on a flee decision: negligible.
- **Amplitude, 0.3 vs 1.0.** Fear's contribution to the morale target is three times smaller, so about 3.33x
  the bundle field magnitude is needed for the same morale drop. With the largest weight (0.06), a field of 1.0
  lowers morale by 0.06 in the bundle and 0.018 here. A unit needs roughly 0.5-0.7 total morale drop to break,
  so fear is a modifier rather than the sole cause; the divergence mainly delays fear-assisted breaks under a
  pile of bodies. Kept by the user; not a defect.
- **Layering, 2 vs 27.** All same-team factions now share one field, so samples sum contributions that the
  bundle keeps in separate layers. This can raise a sample near a mixed allied pile, but it is the accepted
  team-axis collapse and is recorded.

### Unrecorded mismatches

None found. Two documentation nits only, neither behavioural:

1. `fear.rs:5-6` cites `w.b = 40` at `c3:10860`; the value is actually at `c3:10868` (`c3:10860` is `c = 2`).
   The `new k.a(w.b)` call is at `c3:6784`, as cited.
2. `fear.rs:40-43` says `SCALE` is "applied to every splat amplitude and every per-unit fear weight". In fact
   it is applied to `death_fear`, `panic_fear` and `fear_weight` only (`morale_table.rs:74,84,85`); the shot
   (0.4) and blast (1.2) noise amplitudes are unscaled and therefore match the bundle exactly. The code is
   correct; the comment overstates the scope.

## 4. Reachability

The field feeds movement through one chain: `step.rs:97` samples `fear` at the unit's feet →
`morale.rs:36-44` subtracts `fear * fear_weight` from the morale target → `morale.rs:57-65` steps morale →
`state.rs:128-149` returns `FLEE` when `morale::breaks` is true → `step_move.rs:155-169` steers along the
negated threat vector. Fear weights range 0 to 0.06 and the field sample is unbounded above as bodies pile,
so the reachable morale penalty is 0 to roughly 0.06 per unit of field; break thresholds are 0.12-0.30.
A wrong half-life, weight or amplitude would therefore move the moment a unit breaks and flees, which is
visible in movement. The separate noise sample reaches movement through `boar_alert` (`step.rs:144-152`,
`c3:22582`), which snaps a Boar to Alert; the noise constants match the bundle exactly.

## 5. Verdict

Everything in row 9's "field, half-lives, splat sources and weights ported" claim matches the bundle, apart
from the three recorded divergences (0.3 amplitude on the faction-fear path, floor 1e-3, 27-to-2 layer
collapse). No constant needs fixing, so no new failing test is required. `fear_tests.rs` already pins the
4 s and 1.5 s half-lives (lines 22-68), the splat falloff and the layer separation.

### Proposed replacement text for `PARITY.md` row 9

| 9 | Fear field and noise layer | differs | `sim/fear.rs:27-174`, `step.rs:70-130` | `c3:6092-6114`, `:6613`, `:6133`, `:11493`, `:11183`, `:13039-13107` | 40 px cell, `pow(0.5, dt/halfLife)` decay, 4 s faction and 1.5 s noise half-lives, cell-centre linear splat, edge-clamped bilinear sample, and all four sources (death 90 px, panic 70 px, shot noise 0.4, blast noise 1.2) match; three divergences recorded: faction-fear amplitude scaled 0.3 (kept by user), floor 1e-3 not 1e-4, 27 faction layers collapsed to the port's 2 teams. Audit: `docs/reports/2026-12-15-fear-audit.md` |
