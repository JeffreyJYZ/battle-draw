# 2026-12-15 sound-set audit: are the 109 reference names on the right 24 groups?

Read-only. No source edited, no capture taken, no `cargo` or build run. Tree read at `93273a1`, with only the brief untracked at the start. Bundle lines are in `docs/research/assets/c3e6031.pretty.js`, cited as `c3:...`.

## Verdict first

The mp3s cannot ship, and their index lists filenames only (`AUDIO.md:87-89`, `c3:7930-7931`), so original timbre and duration are unrecoverable. The only judgment available is family and envelope plausibility from each name, its bank row, the arm that calls it, and how our sim reaches that arm. Within that limit, the mapping has **three family contradictions that are audible today**, **one arm-parameter collapse that changes the rate of reachable sounds**, and four lower-impact family choices on events this sim cannot emit. The rest is a reasonable approximation, because the timbre difference is unavoidable and the families are mostly the reference's own groupings.

Ranked audible failures:

1. `gator-hiss` is voiced by the dragon-roar family (`voice.rs:77-78`, `presets.rs:143-144`).
2. `scream` is voiced by the grunt family (`voice.rs:80`, `presets.rs:151-152`).
3. `lightning-water` and `lightning` are voiced by the spell chime family (`voice.rs:85`, `route.rs:156`, `presets.rs:147-148`).
4. Direct-preset arms discard the reference's per-arm `gain` and `R(n)` rate (`route.rs:141-143`, `:148-178`); reachable cases include `splash`, `slime-split`, `land` and `flop`.

Lower-impact or currently inert: `chest-beat` and `dragon-land` on the roar family, `hat-off` on the arrow family, `bow-draw` collapsed with `bow`, `mine-ping` collapsed with `mine-beep`, `place-mine` on the place chime, and `tree-uproot` on the thud. Section 5 gives each with the smallest fix. Section 6 lists what stands and why.

## 1. The reference bank, with lines (`c3:7205-7356`)

`v(volume, max, priority, jitter)` at `c3:7194-7204`: `max` is starts per 0.1 s, `priority` is the eviction rank, and an omitted `jitter` defaults to `0.08`. The bank has 109 names (counted as top-level keys in `:7205-7356`). Four are aliases resolved by `from`: `lightning-water -> lightning`, `pour -> wade`, `freeze -> ice-crack`, `place-mine -> grenade-bounce` (`AUDIO.md:58-61`). Flags are `perSecond`, `loop`, `held`, `burst`, `always`, `from`, `rate`.

| Name (line) | `v(volume, max, priority, jitter)` and flags | Name (line) | `v(...)` and flags |
|---|---|---|---|
| `shot-rifle` 7206 | `.2645, 2, 4` | `shot-sniper` 7207 | `.35, 1, 6, .05` |
| `bullet-hit` 7208 | `.3, 2, 4` | `ricochet` 7209 | `.12, 1, 1, .15` |
| `hit-solid` 7210 | `.15, 2, 2, .12` | `bow` 7211 | `.2, 2, 3` |
| `bow-draw` 7212 | `.084, 2, 2, .06` | `arrow-hit` 7213 | `.16, 2, 2, .12` |
| `throw` 7214 | `.22, 1, 3` | `shuriken-throw` 7215 | `.2, 2, 3` |
| `grenade-pin` 7216 | `.2, 1, 3, .06` | `raise` 7217 | `.25, 1, 7, .04` |
| `teleport` 7218 | `.3, 2, 6, .08` | `mine-beep` 7219 | `.22, 3, 6, .03` |
| `slip` 7220 | `.25, 2, 5, .1` | `mine-ping` 7221 | `.05, 1, 0, 0` |
| `flame-start` 7222 | `.2, 99, 5, 0`, `held` | `flame-loop` 7223 | `.21, 99, 5, 0`, `loop`, `held` |
| `grenade-bounce` 7224 | `.1215, 2, 2, .1` | `steam` 7225 | `.15, 2, 2, .12`, `perSecond 3` |
| `slime-hop` 7226 | `.15, 2, 1, .12`, `perSecond 9` | `slime-split` 7227 | `.2, 2, 4, .1`, `perSecond 6` |
| `frog-tongue` 7228 | `.22, 2, 4, .1` | `slime-hit` 7229 | `.14, 2, 3, .12` |
| `boar-hit` 7230 | `.2, 2, 3, .08` | `cheetah-hit` 7231 | `.2, 2, 3, .08` |
| `giant-hit` 7232 | `.25, 1, 5, .06`, `perSecond 1` | `hat-off` 7233 | `.22, 2, 4, .15` |
| `explosion` 7234 | `.484, 2, 10, .1` | `flame` 7235 | `.22, 1, 3` |
| `ignite` 7236 | `.14, 1, 4` | `scream` 7237 | `.12, 1, 6, .08` |
| `lightning` 7238 | `.3, 1, 8` | `lightning-water` 7239-7243 | `.2, 12, 7, .15`, `from lightning`, `burst` |
| `thunder` 7244 | `.4, 1, 7, .1` | `spell` 7245 | `.3, 1, 5` |
| `curse` 7246 | `.4, 1, 7` | `blade` 7247 | `.22, 2, 3, .1` |
| `spear` 7248 | `.187, 2, 3, .08` | `zombie-bite` 7249 | `.17, 2, 3, .08` |
| `roman-charge` 7250 | `.3, 1, 8, .04`, `always` | `roman-charge-crowd` 7251 | `.26, 1, 8, .04`, `always` |
| `grunt` 7252 | `.055, 1, 3, .08` | `cough` 7253 | `.15, 2, 2, .1`, `perSecond 4` |
| `footstep` 7254 | `.0714, 99, 0, .12` | `wade` 7255 | `.11, 99, 0, .12` |
| `rat-step` 7256 | `.075, 99, 0, .1` | `heavy-step` 7257 | `.16, 99, 0, .1` |
| `gallop` 7258 | `.14, 99, 0, .06` | `ape-step` 7259 | `.14, 99, 0, .08` |
| `gallop-run` 7260 | `.16, 99, 0, .06` | `hoof` 7261 | `.12, 99, 0, .1` |
| `pour` 7262 | `.1, 99, 6, .1`, `from wade` | `freeze` 7263 | `.12, 99, 6, .1`, `from ice-crack` |
| `block` 7264 | `.15, 1, 2, .1` | `punch` 7265 | `.25, 2, 3, .1` |
| `club` 7266 | `.3, 1, 4` | `smash` 7267 | `.45, 1, 7, .08` |
| `ape-smash` 7268 | `.35, 1, 6, .08` | `trample` 7269 | `.4, 2, 4, .1` |
| `death` 7270 | `.2, 3, 4, .1` | `bite-big` 7271 | `.4, 1, 6` |
| `bite-small` 7272 | `.14, 2, 1, .15` | `gator-bite` 7273 | `.3, 2, 6, .08` |
| `cheetah-bite` 7274 | `.25, 2, 5, .08` | `snake-bite` 7275 | `.154, 2, 4, .1` |
| `snake-snap` 7276 | `.27, 2, 4, .12` | `gator-hiss` 7277 | `.15, 1, 6, .06`, `perSecond .3` |
| `rat-bite` 7278 | `.14, 2, 2, .12` | `piranha-bite` 7279 | `.15, 1, 3, .15`, `perSecond 2` |
| `splash` 7280 | `.22, 2, 1, .15`, `perSecond 6` | `splash-big` 7281 | `.5, 1, 6` |
| `slime` 7282 | `.28, 2, 4, .12` | `flop` 7283 | `.18, 1, 1, .15` |
| `chest-beat` 7284 | `.45, 1, 7, .05` | `gorilla` 7285 | `.35, 1, 5, .06` |
| `gator` 7286 | `.3, 1, 4, .05` | `boar` 7287 | `.28, 1, 4, .1` |
| `cheetah` 7288 | `.28, 1, 4, .08` | `horse` 7289 | `.25, 1, 3, .06` |
| `zombie` 7290 | `.2, 1, 2, .1` | `giant` 7291 | `.45, 1, 7, .05` |
| `frog` 7292 | `.216, 1, 1, .1` | `rat` 7293 | `.15, 1, 1, .12` |
| `drum` 7294 | `.3, 1, 4, .03` | `tree-fall` 7295 | `.4, 1, 6, .08` |
| `tree-uproot` 7296 | `.4, 1, 6, .08` | `dragon-roar` 7297 | `.5, 1, 10, .05` |
| `dragon-breath` 7298 | `.45, 1, 9, .05` | `dragon-land` 7299 | `.45, 1, 9, .05` |
| `wings` 7300 | `.45, 2, 6, .08` | `dragon-tail` 7301 | `.55, 1, 8, .05` |
| `ui` 7302 | `.3, 2, 10, .05` | `win` 7303 | `.55, 1, 10, 0` |
| `ice-crack` 7304 | `.2, 2, 4` | `ice-break` 7305 | `.4, 2, 8` |
| `place-soldier` 7306 | `.1, 99, 10, 0` | `place-roman` 7307 | `.1, 99, 10, 0` |
| `place-archer` 7308 | `.1, 99, 10, 0` | `place-mage` 7309 | `.1, 99, 10, 0` |
| `place-zombie` 7310 | `.05, 99, 10, 0` | `place-tree` 7311 | `.1, 99, 10, 0` |
| `place-mine` 7312 | `.14, 99, 10, 0`, `from grenade-bounce` | `amb-fire` 7313-7319 | `.18, 0 jitter`, `loop` |
| `amb-water` 7320-7326 | `.12, 0 jitter`, `loop` | `amb-gallop` 7327-7333 | `.25, 0 jitter`, `loop` |
| `amb-slither` 7334-7340 | `.135, 0 jitter`, `loop` | `amb-march` 7341-7347 | `.191, 0 jitter`, `loop` |
| `amb-march-crowd` 7348-7355 | `.166, 0 jitter`, `loop`, `rate .94` | | |

Twenty names are present with zero files and are silent upstream (`AUDIO.md:83-85`), including `ricochet`, `flame`, `ignite`, `thunder`, `curse`, `blade`, `block`, `punch`, `smash`, `bite-big`, `bite-small`, `slime`, `giant`, `drum`, `tree-fall`, `amb-water`, `amb-gallop`, `dragon-tail`, `wings` and `flame-start`.

## 2. The arm table, with lines (`c3:7419-7698`)

`L(kind, who, n, random, r)` defines `l(id, gain, rate, delay)` with defaults `1, 1, 0` (`c3:7422-7437`). The arm then returns one or more names with their own parameters. `R(n) = clamp(1/sqrt(max(.2, n)), .6, 1.25)` (`c3:7416-7418`).

| Event and lines | Voices, with `l(id, gain, rate, delay)` |
|---|---|
| Shot 7453-7454 | `shot-sniper` for a Sniper, else `shot-rifle`, all defaults |
| BulletHit 7455-7458 | `hit-solid` or `bullet-hit`, gain `min(1.3, .6+.4n)` |
| Ricochet 7459-7462 | `hit-solid` gain `min(1, n+.2)` when `e<0`, else `ricochet` gain `min(1,n)` |
| Bow 7463-7464 / BowDraw 7465-7466 | `bow`, `bow-draw`, defaults |
| WaterShock 7467-7482 | 3-8 `lightning-water`, gain `.6+.4r`, rate `.85+.35r`, delay `0` first then `.35r` |
| Steam 7483-7484, IceCrack 7485-7486, IceBreak 7487-7488 | `steam` gain `min(1.3,.5+.5n)`; `ice-crack` gain `1.2` or `.8`, rate `.9` or `1.1`; `ice-break` gain `min(1.4,.8+.2n)`, rate `R(n)` |
| Cough 7489-7490, Hop 7491-7494 | `cough` default; `slime-hop` gain `min(1.3,.6+.4n)`, rate `R(n)` |
| HatOff 7495-7496, Bounce 7497-7498 | `hat-off` gain `min(1.2,.6+.4n)`, rate 1, **delay .08**; `grenade-bounce` gain `.25+.75 min(1,n)` |
| Hurt 7499-7515 | `grunt`, `slime-hit`, `boar-hit`, `cheetah-hit` or `giant-hit`, gain `min(1.2,.7+2n)` |
| Charge 7516-7524 | `gator-hiss` default; `roman-charge` default; `roman-charge-crowd` gain 1, rate `.93`, delay `.18` |
| ArrowHit 7525-7528 | `hit-solid` gain `.8`, else `arrow-hit` gain `min(1,n+.3)` |
| Throw 7529-7533 | `shuriken-throw` default; `grenade-pin` default plus `throw` gain `min(1.4,n)`, rate `R(n)` |
| Explosion 7534-7535 | `explosion` gain `min(1.3,.5+.5n)`, **rate `R(.8n)`** |
| Flame 7536-7541, Ignite 7542-7549 | `dragon-breath` / `flame` default; `ignite` gain `min(1.2,.6+.4n)`, rate `R(n)`, plus `scream` or `boar-hit` default |
| Lightning 7550-7551, Spell/Curse/Raise/Teleport 7552-7559 | `lightning` default plus `thunder` gain 1, rate 1, delay `.18+.25o`; the four magic names default |
| Strike 7560-7619 | per brush, e.g. `ape-smash` gain 1.2 rate .75, `club` default, `giant` gain .8 delay .1, `snake-bite` and `snake-snap` gain `min(1.3,.8+.2n)` rate `R(n)` with `.09` on the snap |
| Block 7620-7621, Trample 7622-7632 | `block` default; `trample` gain `min(1.4,.5+.5n)` rate `R(n)`, plus `boar` gain `.9` or `horse` gain `.8`; the Dragon arm names `dragon-tail` at defaults plus `smash` gain .8 rate .8 |
| Death 7634-7662 | `death` gain `min(1.1,.4+.3n)`, rate `R(n)`, plus calls: `smash` 1.1/.6, `giant` .8/.85, `boar` .8/1.05, `gorilla` .7/.95, `horse` .7/.95, `gator` .7/1.05, `zombie` .6/.9, and `death` .35/1.25 for Rat, Piranha and Ant |
| Splash 7663-7670 | `splash-big` gain `min(1.3,n/2)`, else `splash` gain `min(1,.4+.6n)`, **rate `R(n)`** |
| ChestBeat 7671-7674 | `chest-beat` default, plus `gorilla` gain .8 rate 1 **delay .9** at `o<.5` |
| TreeFall 7675-7676, TreeUproot 7677-7678 | `tree-fall` / `tree-uproot` default |
| Slip 7679-7680, Tongue 7681-7682, Split 7683-7684 | `slip` default; `frog-tongue` gain 1 rate `R(n)`; `slime-split` gain 1 **rate `R(n)`** |
| MineArm 7685-7686, Flop 7687-7688, Land 7689-7690 | `mine-beep` default; `flop` **gain .8**; `land` that names `death`, gain `min(1,.3+.5n)`, **rate `R(n)`** |
| Roar 7691-7692, Descend 7693-7694, Flap 7695-7696 | `dragon-roar`, `dragon-land`, two `wings` at rates .75 and .7 with delay .35 on the second |

## 3. Our mapping, with lines

`PRESETS` has 24 rows (`presets.rs:44`, `:108-205`). Each row carries one extracted budget (`volume`, `priority`, `max_window`, `jitter`) plus a reconstructed waveform (`hz0 -> hz1`, attack, sustain, decay, noise), and `synth::variant` gives four takes with rate `0.92..1.08` and decay `0.85..1.15` (`synth.rs:34-48`, `:60-90`). Total clip length is attack + sustain + decay.

| Preset (line) | Extracted row | Waveform and length |
|---|---|---|
| Hit 109-110 | punch `.25/3/2/.10` | 190 -> 92 Hz, 2 ms + 85 ms, noise .35, 87 ms |
| Bite 111-112 | gator-bite `.3/6/2/.08` | 150 -> 80, 1 + 90 ms, noise .55, 91 ms |
| Heavy 113-114 | trample `.4/4/2/.10` | 110 -> 48, 6 + 120 + 320 ms, noise .40, 446 ms |
| Thud 115-116 | death `.2/4/3/.10` | 150 -> 58, 6 + 280 ms, noise .18, 286 ms |
| Shot 117-126 | shot-rifle `.2645/4/2/.08` | 900 -> 300, 1 + 70 ms, noise .50, 71 ms |
| Arrow 127-128 | bow `.2/3/2/.08` | 600 -> 240, 1 + 90 ms, noise .45, 91 ms |
| Blast 129-130 | explosion `.484/10/2/.10` | 90 -> 35, 2 + 50 + 450 ms, noise .80, 502 ms |
| Splash 131-132 | splash `.22/1/2/.15` | 400 -> 120, 4 + 160 ms, noise .80, 164 ms |
| Step 133-142 | footstep `.0714/0/99/.12` | 120 -> 70, 2 + 60 ms, noise .30, 62 ms |
| Roar 143-144 | dragon-roar `.5/10/1/.05` | 160 -> 70, 30 + 250 + 400 ms, noise .50, 680 ms |
| Fire 145-146 | dragon-breath `.45/9/1/.05` | 500 -> 250, 10 + 200 + 300 ms, noise .80, 510 ms |
| Spell 147-148 | spell `.3/5/1/.08` | 523 -> 1046, 8 + 380 ms, noise .10, 388 ms |
| Slime 149-150 | slime-hit `.14/3/2/.12` | 220 -> 110, 5 + 120 ms, noise .60, 125 ms |
| Voice 151-152 | grunt `.055/3/1/.08` | 200 -> 150, 8 + 150 ms, noise .25, 158 ms |
| Charge 153-154 | roman-charge `.3/8/1/.04` | 80 -> 120, 10 + 300 ms, noise .50, 310 ms |
| Mine 155-164 | mine-beep `.22/6/3/.03` | 1200 flat, 1 + 80 ms, noise .05, 81 ms |
| Place 165-174 | place-soldier `.1/10/99/0` | 520 -> 780, 3 + 50 ms, no noise, 53 ms |
| Ui 175-176 | ui `.3/10/2/.05` | 900 flat, 1 + 35 ms, 36 ms |
| Win 177-186 | win `.55/10/1/0` | 523 -> 784, 4 + 80 + 620 ms, 704 ms |
| StepHeavy 187-188 | heavy-step `.16/0/99/.10` | 95 -> 55, 3 + 120 ms, 123 ms |
| StepGallop 189-190 | gallop `.14/0/99/.06` | 180 -> 120, 2 + 90 ms, 92 ms |
| StepApe 191-192 | ape-step `.14/0/99/.08` | 140 -> 90, 3 + 100 ms, 103 ms |
| StepRat 193-202 | rat-step `.075/0/99/.10` | 260 -> 160, 1 + 50 ms, 51 ms |
| StepWade 203-204 | wade `.11/0/99/.12` | 90 -> 60, 4 + 140 ms, 144 ms |

`Voice::preset` is the name-level collapse (`voice.rs:70-87`): all nine bites to `Bite`; `ape-smash`, `smash`, `trample`, `dragon-tail` to `Heavy`; `spear`, `club`, `blade`, `punch` to `Hit`; eleven animal and hurt calls including `gator-hiss` to `Roar`; four slimes to `Slime`; `grunt`, `cough`, `scream` to `Voice`; `dragon-breath`, `flame`, `ignite` to `Fire`; two charges to `Charge`; `death` to `Thud`; `steam`, `splash` to `Splash`; `lightning-water` to `Spell`. `route.rs:148-195` sends the remaining cases straight to a preset. The 11 gated names keep their own row and flags (`names.rs:81-184`, `mixer.rs:126-139`), so their level, priority, window and jitter are correct even where their waveform family is not.

Named arms port `gain`, `rate` and `delay` into `Layer` (`layer.rs:25-27`, `:72-85`; `arms.rs:41-50`, `:56-74`, `:79-91`, `:108-124`; `arms_combat.rs:14-103`, `:108-129`; `death.rs:13-81`), and the WaterShock Park-Miller stream reproduces `c3:7467-7482` exactly apart from the documented count choice (`shock.rs:15-59`). Direct routes use `Layer::of_event`, all defaults (`route.rs:46-55`, `:141-143`). `start_voice` multiplies `volume * layer.gain * jitter * near` and applies `layer.rate` as the step, so a default layer has no size-dependent gain or rate (`play.rs:99-108`, `:133-146`). This is the arm-parameter gap in finding 4.

Reachability matters for ranking. The sim emits `Sfx::Charge` (`sim/charge.rs:44`, `sim/voices.rs:71`), `Sfx::Ignite` (`sim/fire.rs:136`), `Sfx::WaterShock` (`sim/explosion.rs:92`), `Sfx::Splash` (`sim/terrain_peel.rs:28`, `sim/attack.rs:96`), `Sfx::Split` (`sim/specials_split.rs:52`) and `Sfx::Land` (`sim/toss.rs:134`), so findings 1 to 4 are heard today. `ChestBeat`, `Descend`, `HatOff`, `BowDraw`, `MineArm`, `Explosion`, `IceCrack`, `IceBreak`, `Tongue`, `Slip`, `TreeUproot` and `Place` have no `Sfx` variant (`sfx.rs:10-66`), so their family choices are data defects but currently silent. `src/audio/tests/coverage.rs:178-196` pins several of those choices as equivalence assertions; per `AGENTS.md`, a passing test proves our behaviour is stable, not that it matches the live game.

## 4. Per-name and per-family verdicts

`OK` means the family, level and envelope are plausible for the name and its arm. `WEAK` means the family is plausible but an individual name loses its own row, rate or delay. `WRONG` means the family contradicts the name's use. `INERT` means the event is not reachable from the sim today. Timbre is never judged, because no original audio is available.

| Reference family and names | Our preset | Verdict and reason |
|---|---|---|
| Shots `shot-rifle` 7206, `shot-sniper` 7207 | Shot | `WEAK`: gunshot family right; `shot-sniper` keeps its own bank row `.35/6/.05` but our Shot rep is `.2645/4/.08` (finding in row 80 already). |
| Bullet impacts `bullet-hit` 7208, `hit-solid` 7210, `ricochet` 7209 | Hit | `OK`: both audible arms are short impacts; `ricochet` is empty upstream, so our always-audible Hit is the `hit-solid` branch. |
| Bow `bow` 7211, `arrow-hit` 7213, `throw` 7214, `shuriken-throw` 7215, `grenade-pin` 7216 | Arrow | `OK`: sharp release or landing click, 91 ms fits. |
| `bow-draw` 7212 | Arrow | `WEAK` and `INERT`: a draw creak is a different phase from the loose; bank `.084` is 7.5 dB below `bow`'s `.2`. |
| `hat-off` 7233 | Arrow | `WRONG` and `INERT`: a soft hat flutter is not a 600 -> 240 Hz twang; the arm's `.08` delay is also dropped (finding 6). |
| `grenade-bounce` 7224 | Arrow | `WEAK` and `INERT`: a metallic clink is close enough to a short click, but its size gain is dropped. |
| `explosion` 7234 | Blast | `OK`: 90 -> 35 Hz, .8 noise, .45 s tail is a blast; `R(.8n)` rate is dropped but the event is inert (finding 4). |
| Mines `mine-beep` 7219, `mine-ping` 7221 | Mine | `WEAK`: beep family right; `mine-ping` `.05` played at our `.22` is 12.8 dB loud, and `mine-ping`/`place-mine` are inert. |
| Hurt calls `boar-hit` 7230, `cheetah-hit` 7231, `giant-hit` 7232 | Roar | `OK`: these are animal grunts on being hit, not impacts; all three gate rows are exact (`names.rs:99-104`, `:168-169`). |
| `grunt` 7252, `cough` 7253 | Voice | `OK`: low short vocalisations; `cough` has its own `.15/2/2/.10` row and `perSecond 4`. |
| `scream` 7237 | Voice | `WRONG`: bank `.12/1/6/.08`, a 158 ms 200 -> 150 Hz grunt at `.055/3` cannot read as a scream (finding 2). |
| `lightning` 7238, `lightning-water` 7239-7243 | Spell | `WRONG`: `from: "lightning"` ties the water bursts to lightning, not to a rising magic chime (finding 3). |
| `thunder` 7244, `curse` 7246, `block` 7264 | none | `OK`: all empty upstream; `Block` and `Curse` are in `ALWAYS_SILENT` (`catalog.rs:88-89`). |
| Magic `spell` 7245, `raise` 7217, `teleport` 7218 | Spell | `OK`: a short rising shimmer fits all three. |
| Footsteps `footstep` 7254, `wade` 7255, `rat-step` 7256, `heavy-step` 7257, `gallop` 7258, `ape-step` 7259, `gallop-run` 7260, `hoof` 7261, `pour` 7262, `freeze` 7263 | Step and five family steps | `OK`: one row per brush buffer, extracted volumes and jitter kept; `gallop-run` folds to Gallop (1.2 dB), and `hoof` is never selected because Cavalry uses StepGallop. `pour` and `freeze` have no event. |
| Steam `steam` 7225 | Splash | `OK`: noisy hiss family, 164 ms fits `perSecond 3`; own row and budget kept. |
| Splashes `splash` 7280, `splash-big` 7281 | Splash | `OK` family, `WEAK` rate: `R(n)` dropped on the reachable small splash, `.35` gives 1.25 instead of 1.0 (finding 4). |
| Ice `ice-crack` 7304, `ice-break` 7305 | Splash | `OK` family, `WEAK` rate: `.9`/`1.1` and `R(n)` dropped; inert. |
| Slimes `slime` 7282, `slime-hit` 7229, `slime-hop` 7226, `slime-split` 7227 | Slime | `OK`: wet blob family; hop and split keep rows, budgets and `R(n)` from the named arms, though bare `split` drops its own rate (finding 4). |
| Bites `zombie-bite` 7249, `gator-bite` 7273, `cheetah-bite` 7274, `snake-bite` 7275, `snake-snap` 7276, `rat-bite` 7278, `piranha-bite` 7279, `bite-big` 7271, `bite-small` 7272 | Bite | `OK`: all are snaps in a 91 ms noisy family; gated rows for piranha kept. |
| `frog-tongue` 7228 | Bite | `OK`: a sticky flick is close enough to a short snap; `R(n)` dropped but inert. |
| Strikes `spear` 7248, `club` 7266, `blade` 7247, `punch` 7265, `death` 7270, `flop` 7283, `land` via 7690 | Hit, Heavy, Thud | `OK`: the reference itself reuses `death` for Land (`c3:7690`), so our Death/Flop/Land collapse is the bundle's, not an invented one. `Flop` gain .8 and `Land` `R(n)` are dropped (finding 4). |
| Slams `ape-smash` 7268, `smash` 7267, `trample` 7269, `dragon-tail` 7301 | Heavy | `OK`: 446 ms heavy tail, noise .4; the empty names stay silent (`voice.rs:93-108`). |
| Animal calls `gorilla` 7285, `gator` 7286, `boar` 7287, `cheetah` 7288, `horse` 7289, `zombie` 7290, `giant` 7291, `frog` 7292, `rat` 7293 | Roar | `OK`: vocal calls share a growl family; call gains and rates are ported in `death.rs:24-62`. |
| `gator-hiss` 7277 | Roar | `WRONG`: hiss versus falling tonal growl (finding 1). Its row and `perSecond .3` are exact, so only the family is wrong. |
| `chest-beat` 7284, `dragon-roar` 7297 | Roar | `chest-beat` `WRONG` and inert: a percussive beat on a sustained call; `dragon-roar` `OK`. |
| `dragon-breath` 7298, `flame` 7235, `ignite` 7236 | Fire | `OK`: 510 ms sustained noisy fire. `flame` is empty upstream; our unknown-source path plays `dragon-breath` by the deliberate waiver in `route.rs:114-117`. |
| `dragon-land` 7299 | Roar | `WRONG` and inert: a landing thump on a vocal growl (finding 5). |
| `tree-uproot` 7296, `tree-fall` 7295, `slip` 7220, `drum` 7294 | Thud / silent / Voice / none | `WEAK` for `tree-uproot` (quiet muffled thud for a crash, inert); `slip` is ambiguous, a vocal slip is plausible so it is not counted as a failure; `tree-fall` and `drum` inert. |
| Charges `roman-charge` 7250, `roman-charge-crowd` 7251 | Charge | `OK`: the crowd's `.93` rate and `.18` delay are ported at `arms.rs:86`; both `always` flags kept. |
| Place `place-soldier` 7306 to `place-tree` 7311 | Place | `OK`: one chime, all six rows nearly identical. `place-mine` 7312 is `WEAK` and inert: its `from` is `grenade-bounce`, a clink, not a chime. |
| `ui` 7302, `win` 7303 | Ui, Win | `OK`: click and fanfare, distinct rows and envelopes. |
| `flame-loop` 7223 | flame bed | `OK` (row 80a): 2 s synthesised loop with 60 ms crossfade; no reference duration is recoverable. |
| Ambient beds 7313-7355 | none | `OK` as accepted divergence: absent here, and `amb-water` and `amb-gallop` are empty upstream anyway. |

## 5. Ranked failures worth fixing

| Rank | Name, bundle line and kind | Our preset | Why wrong | Heard today? | Smallest fix |
|---|---|---|---|---|---|
| 1 | `gator-hiss`, `c3:7277`; a hiss called by Alligator Charge at `c3:7517`, budget `perSecond .3` | `Roar`, `presets.rs:143-144` | A hiss is broadband and high; our 680 ms 160 -> 70 Hz falling tone with a 250 ms sustain is a growl. `voice.rs:77-78` puts it with `boar`, `giant` and `zombie`. Row and `perSecond` are exact, so only family is wrong. | Yes, `Sfx::Charge` with an Alligator or unknown source (`arms.rs:79-82`) | Add one `Hiss` row (noise .85 or higher, flat or gently rising 2-4 kHz, attack ~.02, decay ~.30, no tonal sweep) and map `Voice::GatorHiss` to it. Keep `GATES::GATOR_HISS` unchanged. |
| 2 | `scream`, `c3:7237`; a person's ignite scream at `c3:7545-7547` | `Voice`, `presets.rs:151-152` | Bank `.12/1/6/.08` against our grunt row `.055/3`, so it plays 6.8 dB quiet and ranks 3 not 6. The 200 -> 150 Hz, 158 ms grunt has neither the register nor the tail of a scream. Non-gated, so no own row exists. | Yes, `Sfx::Ignite` on a person with draw `< 1/3` (`arms.rs:120-122`) | Add a `Scream` preset (about 700 -> 420 Hz, attack .01, sustain .05, decay .35, noise .15, row `.12/1/6/.08`) and map `Voice::Scream` to it. Leave grunt and cough on `Voice`. |
| 3 | `lightning-water`, `c3:7239-7243` with `from: "lightning"`; `lightning`, `c3:7238` | `Spell`, `voice.rs:85`, `route.rs:156`, `presets.rs:147-148` | The bundle explicitly aliases the water bursts to `lightning`, and calls both a `burst` in water. Our 523 -> 1046 Hz, .38 s, noise .10 chime is a magic shimmer. `src/audio/tests/coverage.rs:193-195` pins this equality, but the live game is the authority. `lightning-water` keeps its exact gated row, so only the waveform family is wrong. | Yes, `Sfx::WaterShock` from `sim/explosion.rs:92` | Add an `Electric` preset (noise .8, high-frequency crack, attack ~.001, decay ~.15) and map both `Voice::LightningWater` and `Event::Lightning` to it; keep the 3-8 layer Park-Miller burst and the gated row intact. |
| 4 | Single-voice arms `splash` 7667-7669, `slime-split` 7683-7684, `land` 7689-7690, `flop` 7687-7688, plus inert `explosion` 7535, `ice-crack` 7486, `ice-break` 7488, `tongue` 7682 | Preset defaults from `route.rs:141-143`, `:154-178` | `Layer::of_event` and bare `Layer::new` leave gain 1 and rate 1. The bundle gives these arms `R(n)` and size-dependent gains. At the peel splash size `.35` (`sim/terrain_peel.rs:28`) the bundle asks for gain `.61` and rate `1.25`; ours are `1` and `1`, so about +4.3 dB and 20 percent low in pitch. | Yes for splash, split and land; inert for the rest | Use sized `Layer`s for these arms: `.gain(min(1,.4+.6*size)).rate(size_rate(size))` for the small splash, `.rate(size_rate(size))` for `slime-split`, `.gain(min(1,.3+.5*size)).rate(size_rate(size))` for `Land`, `.gain(.8)` for `Flop`. Update `coverage.rs` only if the preset changes; these keep the presets. |
| 5 | `chest-beat` `c3:7284`, `dragon-land` `c3:7299` | `Roar` (`route.rs:171`) | Both are percussive events, one a gorilla drumming (its extra call has a `.9` delay at `c3:7673`), one a landing. Our Roar has a 250 ms sustain and a 680 ms falling vocal tail; `Heavy` or `Thud` is the right kind. The `.9` delay is also dropped. | No (`ChestBeat` and `Descend` have no `Sfx`) | Route `ChestBeat` and `Descend` to `Preset::Heavy` (or `Thud`) and change the two assertions at `coverage.rs:191-192`. |
| 6 | `hat-off` `c3:7233` | `Arrow` (`route.rs:154`) | A hat coming off is a soft cloth flutter, not a 600 -> 240 Hz arrow twang, and the arm's `.08` delay is never applied. | No | Route `HatOff` to `Thud` or a small soft foley preset and carry the `.08` delay on its `Layer`. |
| 7 | `bow-draw` `c3:7212` | `Arrow`, same row as `bow` `c3:7211` | The draw is a creak at `.084` (7.5 dB below the release) and is a distinct phase; our Arrow row makes it as bright and loud as a loose. | No | Give `BowDraw` its own row or preset with volume `.084` and a short noise-led creak; keep `bow` on Arrow. |
| 8 | `mine-ping` `c3:7221`, `place-mine` `c3:7312`, `tree-uproot` `c3:7296` | `Mine`, `Place`, `Thud` | `mine-ping` `.05` is played at our `.22`, +12.8 dB; `place-mine` aliases a `grenade-bounce` clink but gets the place chime; a tree uproot gets a muffled `.18`-noise thud. | No | Per-name row overrides for `mine-ping` and `place-mine`, and route `TreeUproot` to `Heavy`. |

Confidence note: findings 1 to 3 rest on the names, the arms and the bank rows, not on hearing the mp3s. `gator-hiss` is a hiss by name and by its `perSecond .3`; `scream` is a person's vocalisation with a much larger bank row than `grunt`; `from: "lightning"` is bundle data, not an inference. Finding 4 is arithmetic read directly from the two arm tables. Findings 5 to 8 are semantic judgments and are ranked last for that reason.

## 6. What is correctly approximated, and why

1. **Timbre and duration cannot be copied.** The index exposes names and variant counts only (`AUDIO.md:87-89`, `c3:7930-7931`); no file was downloaded. Every preset is a reconstruction, so only family, register, envelope shape and extracted budget can be judged. A correct call here means right kind, not right sample.
2. **Blast for explosion.** The reference's explosion is the loudest one-shot (`.484`, priority 10) with a 10-voice window. Our Blast is a 90 -> 35 Hz noise-led 502 ms burst with the same row. Four synthesised takes stand in for the single recorded mp3. The event is not emitted today.
3. **Footstep families.** The reference keeps eight distinct step buffers plus two aliases; our six step rows are one per audible kind, with extracted volumes (`.0714`, `.11`, `.075`, `.16`, `.14`, `.14`) and the brush selection at `arms.rs:16-28` follows `c3:8425-8447`. `gallop-run` folds into Gallop at 1.2 dB and `hoof` is never selected on a Cavalry step, so neither fold is heard as wrong.
4. **Impact and death families.** Spear, blade, club and punch are all strikes; every bite is a snap; smash, ape-smash and trample are slams. Death, flop and land share one thud, and the bundle itself names `death` for Land at `c3:7690`, so that is the reference's collapse. Empty upstream names are skipped by `voice.rs:93-108` and `catalog.rs:88-89`, so a Knight's strike, a Giant's death and a Slime strike are silent as upstream.
5. **Magic, mine, place, ui and win.** Spell, raise and teleport fit one shimmer; mine-beep is a beep; the six place chimes share effectively identical rows; ui is a 36 ms click and win a 704 ms fanfare. `RomanChargeCrowd`'s `.93` rate and `.18` delay are exact (`arms.rs:86`).
6. **All 11 gated names.** `steam`, `slime-hop`, `slime-split`, `giant-hit`, `cough`, `gator-hiss`, `piranha-bite`, `splash`, `lightning-water` and the two Roman charges carry their own volume, priority, window, jitter and flags (`names.rs:81-184`). For findings 1 and 3 this means the loudness is already right and only the family needs changing.
7. **Silence where the bank is empty.** `ricochet`, `thunder`, `curse`, `blade`, `punch`, `smash`, `bite-big`, `bite-small`, `slime`, `giant`, `dragon-tail` and `wings` do not start voices, matching `play`'s refusal of a zero-length bank (`c3:8511`). The always-silent events are pinned at `catalog.rs:88-89`.
8. **The unknown-source waiver.** `Cough`, `Hurt`, `Charge`, `Hop` and `Flame` play for `Who::NONE` where the reference's brush branch would be empty (`route.rs:114-117`, `arms.rs:31-37`, `:56-74`, `:79-82`, `:95-102`). This is a deliberate choice to keep legacy callers audible, not a wrong family, and it is the reason `gator-hiss` is reachable in finding 1.

## 7. Proposed PARITY row 80 text

| # | Behaviour | Status | Ours | Bundle | Delta |
|---|---|---|---|---|---|
| 80 | Audio sound set | differs | `audio/presets.rs:108-205`, `synth.rs:34-90`, `voice.rs:70-87`, `route.rs:148-195`, `names.rs:81-184` | `c3:7205-7356`, `:7419-7698`, `:7930-7931`, `:8529` | 24 synthesised groups with 4 takes stand in for 109 named mp3s; originals are unshippable and their index carries no duration or timbre. The 11 gated names keep exact rows and flags, and the take, rate and gain jitter formulas match. Three family contradictions remain among audible names: `gator-hiss` uses the sustained low growl (`voice.rs:77-78`, `presets.rs:143-144`, `c3:7277`, `:7517`), `scream` uses the 158 ms grunt row at `.055/3` instead of its own `.12/6` (`voice.rs:80`, `presets.rs:151-152`, `c3:7237`), and `lightning-water` and `lightning` use the rising spell chime although the bundle aliases the water bursts to `lightning` (`voice.rs:85`, `route.rs:156`, `presets.rs:147-148`, `c3:7238-7243`). Direct-preset arms also drop their `l(id, gain, rate, delay)` second and third arguments, so the reachable small splash at size `.35` plays gain 1 and rate 1 where the bundle asks for `.61` and `1.25` (`route.rs:154-178`, `mixer/play.rs:99-108`, `c3:7667-7669`). Four inert name choices are lower impact: `chest-beat` and `dragon-land` on the roar, `hat-off` on the arrow, `bow-draw` collapsed with `bow`. Right families with unavoidable synthesised timbre: blast, six step families, impact and death thuds, bites, slimes, fire, magic, mine, place, ui and win (`docs/reports/2026-12-15-sound-set-audit.md`). |
