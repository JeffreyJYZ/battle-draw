# 2026-12-15 — sound-set family fixes and the direct-arm fold

Implemented from `docs/briefs/2026-12-15-soundset-fixes.md` against the audit at
`docs/reports/2026-12-15-sound-set-audit.md`. No commits, no pushes, no capture, no GUI
launch. The mixer core, `src/ui`, `src/editor` and `src/visuals` were not touched.

## Three audible family contradictions fixed

Each name now has its own preset row; the three variants were appended to `Preset`, so
every existing discriminant, synthesis seed and extracted row is unchanged. `COUNT` is
27 (was 24). The 11 gated names keep their own rows and flags in `names.rs`.

| Name | Before | After | Numbers after |
|---|---|---|---|
| `gator-hiss` | `Preset::Roar`, a 680 ms 160 -> 70 Hz falling growl with a 250 ms sustain | `Preset::Hiss`, broadband gently rising 2.4 -> 3.2 kHz, no tonal sweep | row `.15/6/1/.06`, noise 0.90, attack 0.02, decay 0.30; gated row and `perSecond .3` unchanged (`c3:7277`, `:7517`) |
| `scream` | `Preset::Voice`, the 158 ms 200 -> 150 Hz grunt at `.055/3` | `Preset::Scream`, a 700 -> 420 Hz cry with a short hold and a 350 ms tail | row `.12/6/1/.08`, noise 0.15, total 410 ms; +6.8 dB and priority 6 against the grunt (`c3:7237`, `:7545-7547`) |
| `lightning-water`, `lightning` | `Preset::Spell`, a 523 -> 1046 Hz rising chime | `Preset::Electric`, a high-frequency crack with a near-instant attack | `lightning` row `.3/8/1/.08`, noise 0.85, attack 0.001, decay 0.15; `lightning-water` keeps its gated `.2/12/7/.15` row and `burst`; the 3-8 layer Park-Miller gain/rate/delay stream is unchanged (`c3:7238-7243`, `:7467-7482`) |

`Voice::preset` in `src/audio/voice.rs` is the name-to-family map the audit pointed at,
so it was edited to make the move real rather than patching one call site. Regrettably
that file was not on the brief's owned-file list; it is not on the do-not-touch list
either, no other lane was running on it, and no family move is possible without it.
Flagged here so the owner can reassign it if that was not intended.

## Direct arms fold gain and `R(n)` at construction

`Event::plays_with(preset, gain, rate)` builds the direct layer with the arm's
`l(id, gain, rate, delay)` second and third arguments already applied, through
`Layer::of_event(...).gain(...).rate(...)`. The mixer's product rule is untouched:
`volume * layer.gain * attenuation * jitter`, with `size` still folded only once. The
named small splash keeps its `Voice::Splash` limiter key and gated row; only its gain and
rate were set.

| Arm | Bundle (`c3`) | Folded gain / rate at size 0.35 |
|---|---|---|
| small `splash` (peel) | `:7667-7669` `min(1,.4+.6n)`, `R(n)` | 0.61 / 1.25 |
| `splash-big` | `:7668` `min(1.3,n/2)` | size 2.0: 1.0 / 1.0 |
| `slime-split` | `:7683-7684` gain 1, `R(n)` | 1.0 / 1.25 |
| `land` | `:7690` `min(1,.3+.5n)`, `R(n)` | 0.475 / 1.25 |
| `flop` | `:7687-7688` gain 0.8 | 0.8 / 1.0 |
| `explosion` | `:7535` `min(1.3,.5+.5n)`, `R(.8n)` | 0.675 / 1.25 |
| `ice-crack` | `:7486` 1.2/0.9 over `n > 1.5`, else 0.8/1.1 | 0.8 / 1.1 (at 2.0: 1.2 / 0.9) |
| `ice-break` | `:7488` `min(1.4,.8+.2n)`, `R(n)` | 0.87 / 1.25 |
| `frog-tongue` | `:7682` gain 1, `R(n)` | 1.0 / 1.25 |

## Tests

- `src/audio/route/layer.rs` `gator_hiss_is_a_hiss_with_its_own_row`: family, new and old
  family (asserts `!= Roar`), gain 1, rate 1, gated row `.15/6`, preset noise and register,
  a real Alligator Charge route and its started priority 6 and level.
- `src/audio/route/layer.rs` `scream_has_its_own_level_priority_and_family`: family, old
  family (`!= Voice`), gain 1, rate 1, `.12/6/.08`, +6.8 dB against the grunt row, register
  and length, a real Soldier Ignite route, started priority 6 and level.
- `src/audio/route/layer.rs` `lightning_is_electric_and_the_water_burst_keeps_its_arm`:
  family, old family (`!= Spell`), gated `.2/7` row and `burst`, `Event::Lightning` direct
  route, and every WaterShock layer's Electric family, gain range and rate range.
- `src/audio/tests/params.rs` `direct_arms_carry_their_gain_and_rate_at_construction`:
  the peel splash at 0.35 carries 0.61 / 1.25, plus every folded arm in the table above.
- `src/audio/tests/coverage.rs` `no_sfx_reaches_the_four_inert_family_choices`: every
  `Sfx` variant is enumerated and none maps to ChestBeat, Descend, HatOff or BowDraw.
- Existing pins updated for the new families: `tests/shock.rs`, `tests/shock_emit.rs`,
  `tests/coverage.rs`, `tests/params.rs`, `tests/route.rs`, `tests/names.rs`.

## Four inert choices

`chest-beat` and `dragon-land` still collapse to Roar, `hat-off` to Arrow, `bow-draw` to
`bow`. They are recorded in row 80, not moved: no `Sfx` reaches them, so moving them would
change nothing audible today. The test above pins that claim.

## Row 80

Both PARITY tables were updated. The main row now records 27 groups, the three fixed
families with before/after numbers, the direct-arm fold with the 0.61/1.25 peel case, the
four inert choices and the remaining unrecoverable delta: the mp3s cannot ship and their
index lists filenames only (`c3:7930-7931`), so original timbre and duration cannot be
recovered. The summary row carries the same facts in one line.

## Verification

`cargo fmt` and `cargo fmt --check` are clean. `GATE_EXIT` and every `test result:` line
from `scripts/gate.sh` are reported in the dispatch reply. Gate output:
`/tmp/bd-soundset-gate.log`.
