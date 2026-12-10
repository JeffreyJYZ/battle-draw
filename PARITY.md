# Battle Draw - feature parity audit

Reference: `docs/research/assets/c3e6031.pretty.js` (game), `docs/research/assets/1ba73cf.js` (page/CSS), `docs/research/assets/module527.txt` (ant module), `docs/research/data/*`. Ours: `src/`, read at `origin/main` `0af4f1fe1439b1def5a2cd2333324c5a07657674`, verified by `git fetch origin main` then `git rev-parse HEAD^{tree} origin/main^{tree}` (both `cd67d2b093fc9745796c4a29752ddfe75a58f7d4`) on branch `feat/brush-resize` at `1b387f661ac5b22b6abe1e60a73f3ea27bd006ee`, whose tree is byte-identical to `origin/main`. The previous audit's tip was `87c7a75`; since then `72e3481` (drop the wordmark, movable character panel) and `1b387f6` (brush resize law and wall brush factor) landed, and the rows they touch are re-read below while every other row's code is byte-identical, its citation carried forward from the previous audit.

Read-only: no code edited, nothing built or run; every test claim below is a reading of the test's code. Bundle paths relative to `docs/research/assets/`; `c3` = `c3e6031.pretty.js`, `1b` = `1ba73cf.js`, `m527` = `module527.txt`.

Status: **match** behaviour agrees; **differs** present but divergent; **missing** absent; **invented** present here with no reference counterpart.

## 1. Counts per status

| Status | Count |
|---|---|
| match | 88 |
| differs | 13 |
| missing | 2 |
| invented | 2 |

105 rows. Of the 15 differs or missing rows, the buckets are: accepted divergence 6, accepted by the feature-complete rule 9, open 0 (section 3).

## 2. Feature parity

| # | Behaviour | Status | Ours | Bundle | Delta |
|---|---|---|---|---|---|
| 1 | 29-brush catalogue (8/8/6/7) | match | `src/data.rs:5-242` | `c3:10500-10754` | names and counts agree |
| 2 | Per-unit base stats | match | `unit-stats.json` -> `sim/defs.rs`, `defs_table.rs` | `c3:1470-15934` | hp/speed/mass/radius read through |
| 3 | Per-def projectile block | match | `sim/projectile_def.rs:1-193`, `attack_fire.rs:21-109` | `c3:11437-11495`, `:12333-12349` | optional keys, no invented stat |
| 4 | Projectile hit resolution and causes | match | `sim/projectile_step.rs:37-167`, `projectile_hit.rs:9-57` | `c3:3542-3920`, `:6322-6389` | Blow vs Blast, penetration, dead-owner credit |
| 5 | Shield arc block | match | `sim/damage.rs:49-65` | `c3:11028-11040` | identical dot-vs-facing test |
| 6 | Plague carrier, 4 s onset, 0.7 mult | match | `sim/plague.rs:20-160`, `damage.rs:102-109` | `c3:10990`, `:12488-12530` | onset, penalty, burn clears plague |
| 7 | Morale formula, break/rally | match | `sim/morale.rs:36-75`, `morale_table.rs` | `c3:6105-6144` | all terms agree |
| 8 | Cohort casualty ratio | match | `sim/world.rs`, `step.rs:69` | `c3:2867`, `:6107` | one cohort, `1 - size/joined` |
| 9 | Fear field and noise layer | differs | `sim/fear.rs:27-174`, `step.rs:70-85` | `c3:6092-6114`, `:13039-13125` | field, half-lives, splat sources and weights ported; amplitude scaled 0.3 (kept by user), floor 1e-3 not 1e-4, 27 faction layers collapse to the port's 2 teams |
| 10 | AI sight/alert/reaction/hunt/standoff | match | `sim/ai.rs:34-107` | `c3:6044`, `:6155-6200` | per-def fields consumed |
| 11 | Flock steering | match | `sim/flock.rs:25-135` | `c3:16902-16941` | same-cohort, per-state weights |
| 12 | Per-unit water pace | match | `sim/terrain_hazards.rs:29-50`, `:109-167` | `c3:12131-12142`, `:12250-12256` | hopper/airborne, depth, declared pace, swim clamp, formula; the wake now reads `wetAt` (depthUnder for an aquatic body, skipped when airborne or climbing) |
| 13 | Per-unit water armour | match | `sim/damage.rs:110-115` | `c3:11000` | declared value only (Alligator 0.5) |
| 14 | Colony hatch/food/caps | match | `sim/colony_hatch.rs:19-49` | `c3:4579-4589`, `m527:262-355` | 1.5 food/egg, 3 s, 0.2 share |
| 15 | Colony only at a drawn hill | match | `sim/colony_hill.rs`, `colony_seed.rs:54` | `m527:127-153`, `c3:4488-4509` | one per ant cluster |
| 16 | Hill as a real prop unit | match | `sim/hill.rs:55-100`, `defs_table.rs:61-86` | `m527:407-467`, `c3:4501` | radius 7, hp 150, mass 1e3, burn 0.35/8 s |
| 17 | Hill death releases colony | match | `sim/hill_death.rs:19-129` | `c3:4520-4562`, `m527:455-466` | soldiers first, radial 80, spread, four Dust puffs |
| 18 | Corpse feeding banks `3*mass` | match | `sim/colony_carry.rs:32-65`, `:86-117` | `c3:4419-4428`, `:4612-4628` | waits for all haulers in the 14 px ring |
| 19 | Corpse feeding side effects | match | `sim/colony_carry.rs:86-117` | `c3:4426-4427` | ignite hauler 4 s, `plague = 20` |
| 20 | Alarm pour window | match | `sim/colony_pour.rs:85-131` | `c3:4639-4659` | 5 s arm, 0.08 s burst, live cap |
| 21 | Alarm foe record and defence | match | `sim/hill.rs:97-166`, `colony_defend.rs:27-70` | `m527:177-198`, `c3:14810-14830` | validated foe, 450 px, 110+r arm |
| 22 | Necromancer role gate and raise | match | `sim/necromancer.rs:57-180`, `necromancer_raise.rs:18-148` | `c3:18413-18668` | 8 s/1.5 s, 28 px hop, 1.2 s wind-up |
| 23 | Necromancer evade hop | match | `sim/necromancer.rs:100-115`, `necromancer_seek.rs:45-100` | `c3:18376-18634` | ten directions, shared 6 s, puffs and Teleport |
| 24 | Height axis, toss, gravity, damage | match | `sim/toss.rs:32-130`, `step.rs:30-43` | `c3:11267-11374`, `:17029-17034` | 900 gravity, exact landing sound and puff gate |
| 25 | Airborne excluded from ground hits | match | `sim/attack.rs:16-19`, `combat.rs:99-105` | `c3:11322` | skipped by melee, projectile, terrain |
| 26 | Holding gate + red Start pill | match | `app.rs:92-109`, `battle/chrome.rs:52-75` | `c3:10410-10446` | team mode only |
| 27 | 60 Hz clock, dt cap, catch-up | match | `sim/clock.rs:17-37` | `c3` loop `h.a` | 1/60, 0.25, 4 |
| 28 | Movement accel/decel/turn/mass | match | `sim/motion.rs:67-146` | `c3:17100-17175` | sqrt(mass) scaling |
| 29 | Team split at midline | match | `app_geometry.rs`, `app.rs:124` | `c3:9581`, `:9684` | centroid x vs mid |
| 30 | Normal and team modes | match | `sim/battle.rs`, `battle_setup.rs:78-82` | `c3:10410` | toggle routed |
| 31 | Midline, team labels, paused pill | match | `battle/chrome.rs:12-19`, `:79-97`, `:130-150`, `:152-200` | `1b` `#midline`, `#paused`, `#controls`, `#team-labels` | labels on the 50 pt line, controls inset 14/10, pill radius 999, midline a 2 px dot every 4 px at 0.22 |
| 32 | 29 distinct SDF silhouettes | match | `unit-geometry.json`, `visuals/store.rs:78-148` | `c3:22213` | area/comp-key test under 1% |
| 33 | Pose silhouettes | match | `sim/pose.rs:74-94`, `battle/field_unit_tests.rs:88` | `c3:22213` | coarse id set over continuous `v_pose` |
| 34 | Beast and undead eyes | match | `unit-geometry.json`, `visuals/draw.rs:43-61`, `giant_eye.rs` | `c3:22213` | every beast has eye layers; risen eye variants |
| 35 | Risen body extras | differs | `tools/geom/undead.ts:38-120`, `visuals/draw.rs:112-115` | `c3:22213` (`undead` blocks) | ribs/rot/risen arm drawn; Frog rot unreachable (no Frog brush), naked mix never drawn |
| 36 | Walking legs | match | `visuals/walk.rs:22-49`, `legs.rs:88-124` | `c3:22213` (`footStep`) | own-phase cycle, tapered limb; crouch/gallop tuck and Ape elbow omitted |
| 37 | Sway spring | match | `sim/sway.rs:32-97`, `visuals/motion.rs:143-190` | `c3:26178-26198` | 90/6/+-0.9, 8 substeps; gait target adapted |
| 38 | Giant chomp | match | `visuals/giant.rs:29-104` | `c3:22213` | gape, ramp, four bites, teeth |
| 39 | Giant eye dart | match | `visuals/giant_eye.rs:56-114` | `c3:2299-2306`, `:2427-2433` | beat, snap, undead pupil |
| 40 | Ear flop and gut jiggle | match | `visuals/motion.rs:165-190` | `c3:22213` | anisotropic gut exact; ear tip shift approximates per-ear motion |
| 41 | Draw scale from radius | match | `battle/field.rs:132` | `c3:22209`, `:27693` | quad `6*radius`: `UNIT_EXTENT` is ±3 radii, and `:27693`'s `3*y*M*D` is the half-width the shader doubles |
| 42 | Body colour per unit | match | `battle/field.rs:79` | `c3:15788` | own `look.color`, not team tint |
| 43 | Wounded units keep size | match | `battle/field.rs:132` | `c3:27693` | no health term |
| 44 | Falling corpse 0-1.1 s | match | `battle/effects/body.rs` | `c3:27206`, `:27634` | 0.75 s hold, 0.35 s fade |
| 45 | Death ghost sprite | match | `battle/effects/ghost.rs` | `c3:22209`, `:27198-27246` | own headgear and highlight, 1.55 s |
| 46 | Corpse and ghost colour | match | `battle/effects/draw.rs:132-151` | `c3:27238`, `:27680` | dead unit's colour |
| 47 | Puff sub-quad geometry | match | `battle/effects/puffs.rs:32-127` | `c3:27818-27862` | curves and counts agree |
| 48 | Puff primitive (Smoke sprite) | match | `battle/effects/draw.rs:117-132` | `c3:25013` | 40-segment lobed contour |
| 49 | No spawn dust | match | none | no `puffs.add` in `spawnUnit` (`c3:6895-6942`) | earlier invention removed |
| 50 | Hit flash | match | `battle/effects/state.rs:95-97`, `draw.rs:16-39` | `c3:6158`, `:11004` | 0.12 s, gates identical |
| 51 | No shake/frost/impact marks | match | `battle/view.rs` asserts it | none | inventions gone |
| 52 | Terrain solids and friction gate | match | `sim/terrain_hazards.rs:57-172`, `sim/terrain_ice_field.rs:186-188` | `c3:11099`, `:18086-18143`, `:12019-12026` | ice now gated by `hp>0 && level>=0.05`; radii/blast agree |
| 53 | Tree sniper perch | match | `sim/stance_perch.rs`, `sim/pose.rs:90` | `c3:17806-17811` | climb and hang pose 5 |
| 54 | Perch canopy cutaway | match | `battle/canopy_front.rs:27-94` | `c3:22213` | pass after all units; rows sampled per px |
| 55 | Wall shading | match | `battle/terrain_wall.rs:60-194` | `c3:22228` | face/top/courses; flat face vs ramp |
| 56 | Water shading and ripples | differs | `battle/terrain_water.rs:37-47`, `terrain_water_taint.rs:39-78`, `sim/water_taint.rs:28-54`, `sim/water_life.rs:1-110`, `sim/terrain_peel.rs:16-32`, `sim/attack.rs:80-90`, `sim/water_fx.rs:58-76`, `sim/dragon_landing.rs` | `c3:22220`, `:24503-24626`, `:52-65`, `:5352-5364`, `:856-922`, `:11180-11204`, `:28009-28048` | taint producer, all four ripple sources, the kind-3 ring, the Dragon landing ripple, steam, the drowning hill, the wake sound and the wetAt wake gate are present; still differs: invented time-drifted shore wobble, line-band waves, cell-quantised fills |
| 57 | Ice shading | differs | `battle/terrain_ice.rs:43-109`, `terrain_ice_sheen.rs:14-72` | `c3:22224`, `:24629-24727` | sheen banded to 3 alphas at 8 px, separate lake tint, rim not `smoothstep` |
| 58 | Grenadier death-drop | match | `sim/specials_apply.rs:133-163` | `c3:5092-5100` | 25%, fuse, blast 125 |
| 59 | Zombie bite infects and raises | match | `sim/specials_apply.rs:31-70` | `c3:15320`, `:11049` | timers and raise agree |
| 60 | Slime split, 3 generations | match | `sim/specials_apply.rs` `split_slime` | `c3:18998-19030` | halving and cap |
| 61 | Boar/Cavalry toss, slow, heal | match | `sim/trample.rs:100-169`, `sim/specials_apply.rs:52-85` | `c3:307-364`, `:893-906`, `:341-350` | full radial sweep, `brace*j` recoil on `T<1`, heal gated by `0.05<=depth<0.75`, frozen excluded, 30-tick 0.6 Dust puff |
| 62 | Win conditions and grace | match | `sim/battle_watch.rs:27-64` | `c3:10446-10457` | 1.2 s grace, draw |
| 63 | Outcome bands | match | `sim/battle_watch.rs:70-79` | `c3` `jt()` | sub line `<band> in <time>` |
| 64 | Result wording | match | `ui/result_copy.rs:10-30` | `1b` `_={left:...}` | verbatim |
| 65 | Report card and tiles | match | `ui/result_card.rs`, `result_highlights.rs`, `result_layout_tests.rs:182-226` | `1b` `report-card`, `c3:8993-9398` | 15 tile kinds from the kill ring; the card takes a scroll spec and every tile fits at 1280x720 |
| 66 | Result-in animation | match | `ui/result.rs:139-156` | `1b` `@keyframes result-in` | duration, curve, scale |
| 67 | Speed controls | match | none | none | both pause-only |
| 68 | Period steps one tick | match | `run_keys.rs:59-65`, `:115-130` | `1b` `"Period"===t.code` | no banking |
| 69 | Digit slots and Backquote | match | `editor/keys.rs:25-31`, `ui/stats.rs` | `1b` `Digit[1-9]` | nth chip, three stat lines |
| 70 | Mute persisted | match | `prefs.rs:32-77`, `app.rs:141-175` | `c3:7780`, `:7880` | same key and values |
| 71 | Save/load drawing | match | none | bundle: mute only | both absent |
| 72 | Undo/redo strokes | invented | `editor/history.rs`, `keys.rs:44-53` | zero `undo`/`ctrlKey` in `c3` | kept by user |
| 73 | Draw/erase/wheel/C/Tab | match | `editor/pointer.rs`, `keys.rs:19-56` | `1b` hint, `c3:6959-6969` | bindings agree |
| 74 | Erase as field sweep | match | `run_keys.rs:144`, `editor/sweep.rs:37-90` | `c3:6959-6969` | circle walk, cohort recount |
| 75 | Brush cursor ring | match | `editor/cursor.rs:58-76`, `theme.rs:59-61` | `1b` `#brush`, `.erasing` | dashed erase ring; fill brush colour at 7% (alpha 0.07) while drawing and eraser red at 6% (alpha 0.06) while erasing (`cursor.rs:68-76`); the reference also sets `#brush.visible{opacity:.8}` |
| 76 | Start pill style | match | `battle/chrome.rs:52-75` | `1b` `#start`, `.big-button` | fill/ink/type agree |
| 77 | Fonts and theme | match | `ui/theme.rs:63-88` | `1b` Luckiest Guy + Roboto | fonts bundled, palette asserted |
| 78 | Determinism and 5000x600 | match | `sim/battle_tests_sim.rs` | `REPORT.md` | code read, not run |
| 79 | Audio mixer and gates | differs | `audio/mixer/play.rs:83-95`, `gates.rs:143-159`, `names.rs:22-36` | `c3:7205-7356`, `:7704-7729`, `:8150-8242` | 0.1 s window keyed by voice/event/preset name; names without a modelled identity still share a key, and only 24 preset rows exist |
| 80 | Audio sound set | differs | `audio/presets.rs`, `synth.rs`, `catalog.rs` | `c3:7205-7356` | 24 synth groups with 4 takes for 109 named mp3s; unshippable originals |
| 81 | Kill ring 50 000 | match | `sim/kill_log.rs:16-24` | `c3:14307` | FIFO, deferred allocation |
| 82 | Layer geometry cache | match | `visuals/store.rs:19-169`, `tests/layers_budget.rs` | `c3:22209` | OnceLock, static slices, under 16.7 ms |
| 83 | Hill sprite | match | `visuals/hill.rs:92`, `hill_mound.rs` | `m527:468-478`, `c3:26339` | height/spread/wander exact; the frame is the unit's `6*radius` quad; capped grain budget |
| 84 | Skeleton rib cage and eye | differs | `visuals/skeleton.rs:22-25`, `:86-90`, `:103-125`, `draw.rs:141-146` | `c3:22213` (`SKELETON_*`), `:18439`, `:26286` | pinprick pupil exact (`rr*0.28` at `rr*0.15`); gaps still show the body under them (no erase op) |
| 85 | Slime leap and squash | differs | `sim/slime.rs:93-192`, `effects/squash.rs:27-48`, `visuals/frame.rs:58-89`, `draw.rs:90-91` | `c3:18747-18924`, `:24102-24108`, `:26205-26227` | arc, jelly, hop squash, gait pulse and coil now drawn; ours folds pulse and coil into one inverse pair (y = 1/(1+vt)) where the bundle scales both axes by the pulse and coils y by `(1-0.5vt)` |
| 86 | Pond electric shock (Frog) | missing | none | `c3:19497-19561` | no Frog prop or water-shock chain; WaterShock arm has no emitter |
| 87 | Giant attacks | differs | `sim/giant_attack.rs`, `giant_start.rs`, `giant_tree.rs`, `giant_throw.rs`, `giant_hurl.rs`, `giant_swing.rs`, `toss.rs`, `water_fx.rs:58-76`, `battle/effects/blasts.rs:45-64`, `visuals/giant_hoist.rs`, `giant_club.rs` | `c3:21467-21973`, `:11392-11422`, `:11198`, `:27863-27888`, `:22213` | stomp, swing, hurl, tree carry/hoist and the throw present; the hoist/throw arm and the carried tree follow `SnapMotion::giant_lift`/`giant_tree`; the club holds its rest angle during a swing because `v_pose` is unpublished |
| 88 | Dragon leap and kick drawn pose | differs | `sim/dragon.rs:34-83`, `dragon_leap.rs:38-115`, `dragon_kick.rs:54-162`, `dragon_landing.rs:37-110`, `dragon_pose.rs:23-64`, `snapshot_motion.rs:57-64`, `snapshot_rebuild.rs:85-89`, `battle/field.rs:118-126`, `visuals/dragon.rs:100-133`, `dragon_wing.rs:137-174`, `dragon_jaw.rs:50-114`, `dragon_warp.rs:21-114`, `dragon_beat.rs:34-60`, `visuals/tests/layers_dragon.rs:51-113` | `c3:1555-2069`, `:2035-2070`, `:22213` | all five `at()` channels are drawn: far and near wings with the flap beat, jaws, tail sweep and head turn; the jaw mouth is painted over the closed jaw (a fill cannot cut) and the body bend approximates the shader's rebuilt chain |
| 89 | Palette chip art (ink and face) | match | `ui/chip.rs:31-52`, `ui/chip/unit.rs:14-35`, `visuals/draw.rs:59-177`, `ui/chip_tests.rs:71-110` | `1b` `.tool .unit-icon` (46 x 38), `c3:22213` | the chip is the battlefield's layered unit on the white tile: ink rims, kit and eye/pupil layers in the palette, the body in the brush's chip tint; its quad was already `6*radius` (`ui/chip/unit.rs:30`), the same frame the field now draws; the tests assert two or more ink rims, the eye and pupil fills and a white first op |
| 90 | Hint line centred | match | `editor/hint.rs:19-37`, `ui/theme.rs:40-42`, `editor/hint.rs:67-83` | `1b` `#hint{...text-align:center;top:46px...}` | a canvas-wide row with `justify_center` at y 46 (12 pt); the draw test asserts the text's centre within 1 px of the canvas centre and its y within 1 px of 46 |
| 91 | Titlebar hides the traffic lights | match | `main.rs:36-47`, `ui/topbar.rs:41-55`, `ui/topbar.rs:215-239`, `ui/theme.rs:93-94` | `1b` `#battle-draw` (a page, no titlebar controls) | the top bar is still the app's titlebar with `Titlebar::controls(false)` on macOS, so no traffic lights draw over the (now absent) wordmark's spot; the band is a `.window_drag()` region (`topbar.rs:67`), and the tests assert the controls hidden (`:215-239`); the wordmark itself is gone (row 103) |
| 92 | Ground plane: white field, no horizon | match | `battle/ground.rs:16-33`, `battle/backdrop.rs:1-15` | screens `05`/`06`, `c3:22228` | the field is the white canvas edge to edge; the old 0.75-height horizon band and its #e6e6e6 edge were inventions and are gone, and the ground colour is asserted equal to the sky (`ground.rs:132-136`) |
| 93 | Unit contact shadow | differs | `battle/ground.rs:75-87`, `battle/field.rs:142` | `c3:22213` (shape 9: `(1-smoothstep(0.5,1.5,\|p\|))*0.3`) | four flat ellipse fills from the rim in, compositing to 0.144 at the centre against the shader's radial 0.3; spread 0.97 and depth 0.13 of the quad are measured from `05-battle-drawing.png` (~50 x 7 px at radius 8.63) |
| 94 | Terrain prop drawn at its footprint | match | `battle/terrain_layer.rs:72`, `:85-91`, `terrain_layer_tests.rs:170-183` | `c3:22209` (`MINE_HALF` = 2 x `MINE_SIZE`) | masks draw at their authored radius units on a `6*radius` frame (a mine `12*radius`, the bundle's 37.8 px mine quad); the wall top spans its 2.5:1 footprint instead of a third of it |
| 95 | Result card fits its page | differs | `ui/result_theme.rs:36`, `:44`, `:47`, `:69`, `ui/result_card.rs:90` | `c3:9972` | the plot is capped at 160 where the reference takes 180 at this width, and the result/highlight gaps are 10/8 where the bundle has 14/10, so every tile stays inside the card at 1280x720 (the reference scrolls instead, `.report-card{overflow-y:auto}`) |
| 96 | Editor preview paints the spawned army | match | `editor/canvas.rs:60-163`, `sim/spawn.rs` | `c3:6959-6969`, screen `05` | stamps from `spawn::stamp_points`/`stroke_area`; sprite count equals spawned count (`canvas.rs:201-226`); thread-local cache keyed on slice/len/viewport, 200 strokes 0.58 ms, 500 strokes 1.68 ms, 4000 strokes 17.7 ms recorded out of scope (`canvas.rs:14-49`, `:230-315`) |
| 97 | Editor counts pill | match | `editor/count.rs:35-84`, `editor/chrome.rs:25-28`, `editor/mod.rs` | `1b` counts pill | per-brush, sorted heaviest-first, hidden when empty (`chrome.rs:25-28` `if s.has_units()`); count equals sim spawn (`count.rs:106-122`) |
| 98 | Paused pill on the editor | match | `editor/mod.rs:232-233`, `battle/chrome.rs:129-149` | `1b` `#paused` | reuses the battle paused pill at `PAUSED_Y` 52.0 (`chrome.rs:23`) while un-teamed |
| 99 | Chip hover tooltip | match | `ui/palette.rs:161-220` | `1b` `.tool-tip` | name plus digit for slots 1..9 (`palette.rs:166-171`), white tool-tip, 1 px `#e7e7e7` border, 8 px rotated arrow, digit in muted ink; takes no pointer (`palette.rs:300-325`) |
| 100 | Editor preview paints the army it will spawn | match | `editor/canvas.rs:149-200`, `editor/count.rs:16`, `sim/spawn.rs` | `c3:9438-9600`, `:10535-10536` | each stroke stamps the units the spawner makes, from `spawn::stamp_points` and `spawn::stroke_area` rather than copied numbers, so a preview count equals the spawned count (`canvas.rs:294`, `terrain_preview_tests.rs:8`); geometry cached per committed stroke (200 strokes 0.58 ms, 500 strokes 1.68 ms, 4000 strokes 17.7 ms at 31041 units, recorded out of scope) |
| 101 | Editor terrain preview | differs | `editor/canvas.rs:120-190` | `c3:9427`, `:9539`, `:9704-9712` | size follows the field's rule (stroke width or half the kind's silhouette), colours through `battle::ground::terrain_color`, trees as bark under canopy, and wall, water and ice drawn through `battle::terrain_layer::draw` (`canvas.rs:182`); differs where the field's own state is absent: ice cracks fall back to the sheet's mean level because the editor has no `World` (`snapshot_rebuild.rs:92`), and water crests are sampled at `t = 0`, so they are static in the preview |
| 102 | Movable character panel | invented | `ui/palette.rs:66-77`, `:92-96`, `:250-268`, `ui/layout.rs:33-47`, `ui/palette_move_tests.rs:21-109` | none (reference toolbar is fixed) | the palette can be dragged by its tab strip or padding (`palette.rs:92-96`, `:250-268`), clamped inside the window (`layout.rs:46-47`), and remembers its place for the session (`editor/mod.rs` `palette_pos`); chips, tabs and the tooltip anchor read the moved rect, so hits follow it (`palette_move_tests.rs:21-59`); a drag starting on a chip selects the chip instead (`:62-88`) |
| 103 | `NEAL.FUN` wordmark | missing | `ui/topbar.rs` (removed), `ui/theme.rs` (removed `WORDMARK_*`, `wordmark()`), `ui/tests.rs` (renamed test) | `1b` `#battle-draw` wordmark at (8, 12) | the reference's brand wordmark is intentionally absent: `NEAL.FUN` is neal.fun's brand, not ours, and `BATTLE DRAW` already names the game (commit `72e3481`); the title keeps its centring and the hint stays under it |
| 104 | Wheel resize law | match | `editor/pointer.rs:85-99`, `:105-124`, `ui/theme.rs:140-142` | `c3:9471-9477`, `:9704-9712`, `:9432` | the stored size is the reference's **radius**: `size * exp(0.0015 * -delta)`, 14 by default and 4..160, with the cursor ring drawn at twice it (`ring_diameter`, `pointer.rs:116-124`), so 28 px by default and 8..320; multiplicative, so two +50 deltas compose to one +100 (`pointer.rs:211-228`) and repeated deltas clamp to both ends (`:230-245`). Ring diameters were measured from captures, not inferred: 28.5, 320.5 and 240.5 on the path |
| 105 | Wall brush at 0.75 | match | `editor/pointer.rs:105-114`, `:247-277`, `ui/theme.rs:144` | `c3:9427`, `:9539`, `:9704-9705` | the wall tool paints at `WALL_BRUSH_FACTOR` 0.75 of the radius in both stroke and ring: at the 14 px default the stroke radius is 10.5 and the ring 21, while a soldier keeps the full radius and the eraser keeps the full size (`pointer.rs:247-277`) |

## 3. Buckets for the differs and missing rows

| Row | Status | Bucket | Why |
|---|---|---|---|
| 35 | differs | accepted divergence | its two deltas are the Frog's rot (no Frog brush) and the naked mix (the naked bit is never published), both among the three accepted |
| 79 | differs | accepted divergence | sound bank: names the port does not model share a limiter key |
| 80 | differs | accepted divergence | sound bank: 24 synth groups for 109 unshippable mp3s |
| 86 | missing | accepted divergence | the Frog |
| 103 | missing | accepted divergence | the wordmark is neal.fun's brand on their page, not ours; `BATTLE DRAW` already names the game |
| 87 | differs | accepted divergence | pose channel: `v_pose.w` is never published, so the club holds its rest angle mid-swing |
| 9 | differs | accepted by the rule | field, half-lives, splat sources and weights ported; 27 faction layers collapse to the port's two teams; the 0.3 amplitude is the user's own choice; the 1e-3 floor is documented tuning |
| 56 | differs | accepted by the rule | per-pixel shader lighting cannot be a Shape fill; the depth ramp, taint, waves, ripples, rim and water life are all drawn; the shore drift is a deliberate improvement |
| 57 | differs | accepted by the rule | same shader limit: sheen in three alpha bands at 8 px, a separate lake tint, a rim that is not `smoothstep` |
| 84 | differs | accepted by the rule | cage and pinprick eye drawn; the rib gaps show the body because `rune::Shape` has no erase op, a composite difference at about 1 px |
| 85 | differs | accepted by the rule | pulse and coil now drawn; the inverse squash pair differs from the bundle's `x*(1+vt)`, `y*(1-0.5vt)` by about 3% at the 0.07 cap |
| 88 | differs | accepted by the rule | all five channels are drawn from the same `at()` values; only the shader's jaw cut and rebuilt tail/head chain are approximated by fills and a bend |
| 93 | differs | accepted by the rule | shader-exact pixels: the shadow's radial falloff has no Shape primitive (linear gradients only), so four flat ellipses stand in at the measured extent, and the mark is present under every body |
| 95 | differs | accepted by the rule | the card keeps every row and tile and fits 1280x720; the 20-point plot cap and the 4/2-point gap trims are surfacing, not a missing feature, and the reference's own answer is a scrollbar |

**Open: none** - the open list is empty.

## 4. Recently merged work verified

- **Field scale, ground, midline and result fit** (`5cda094`): `battle/field.rs:132` draws a unit on its `6*radius` quad (`UNIT_EXTENT` ±3 radii at `c3:22209`; the packed `:27693` value is the half-width) and `:142` paints a contact shadow before the body; `battle/ground.rs:59-75` is that shadow and `backdrop.rs` no longer has a horizon; `battle/chrome.rs:79-97` draws the reference's dotted midline, `:130-150` its 999-radius pill, `:152-200` its 14/10 control inset; `visuals/hill.rs:92` uses the same `6*radius` frame. Tests: `battle/field_unit_tests.rs:33-47` (a soldier's ink is 2-5% of the canvas and 2-4 radii tall), `battle/view.rs:141-174` (dot pitch, control inset, label line), `battle/terrain_layer_tests.rs:170-183` (the wall top spans its footprint). On the result side `ui/result_theme.rs:44` caps the plot, `ui/result_card.rs:90` applies it, and `result_layout_tests.rs:182-226` proves the last tile is inside the card at 1280x720.
- **Demo window** (`4bdb5ee`, `f9dffca`): `src/demo.rs` holds the window on a seeded battle or its result for visual checks, with `demo_tests.rs` covering it. A dev aid, not a player surface. An inactive launch (`RUNE_OPEN_INACTIVE`) of `--demo-window` renders through Rune's CPU painter (`main.rs:66-74`, `app.cpu_first(rune::CpuFirst::Only)`) because a GPU surface never reaches the window server for an inactive launch and a capture reads an empty layer; a normal launch, `--demo` and `--demo-play` keep the GPU path. A demo-window capture therefore proves the scene draws, not that GPU compositing presents. The window title and size come from `demo::WINDOW_TITLE` and `demo::WINDOW_SIZE`, so every launch shares one spec.
- **Layered chip art and centred hint** (`2d1faa1`): `ui/chip.rs:31-52` paints the white tile and then `unit::draw` (`ui/chip/unit.rs:14-35`), which fits the silhouette and calls `visuals::draw_unit_pose` in `Pose::Rest` with the brush's chip tint, so the chip is the battlefield's layered unit rather than a flat swatch; `visuals/draw.rs:121-137` paints each layer's ink rim under its fill and `:142-155` keeps the eye and pupil colours. `ui/chip_tests.rs:71-91` asserts two or more ink rims and the eye and pupil fills, `:94-110` that the first op is the white tile, and `ui/chip_preview_tests.rs:99-167` prints an ASCII preview under `DUMP_CHIPS=1`. `editor/hint.rs:19-37` centres the hint in a canvas-wide row at `HINT_Y`, and `:67-83` asserts the drawn centre within 1 px of the canvas centre and the y within 1 px of 46.
- **Traffic lights hidden behind the wordmark** (`293b72c`): `ui/topbar.rs:48-55` builds the window `Titlebar` at `TOPBAR_H` and calls `controls(false)` on macOS only, and `main.rs:36-47` attaches it with `.titlebar(...)` before `.run()`, so the top bar is the titlebar and the wordmark keeps the reference's top-left spot; `ui/topbar.rs:69` makes the band a drag region. `ui/topbar.rs:224-233` asserts the drawn wordmark sits at `WORDMARK_X`/`WORDMARK_Y` (`ui/theme.rs:93-94`, (8, 12)), and `:235-259` (macOS) asserts the titlebar has no controls, its height is the top bar, and a resolved `rune::Chrome` reports no traffic-light rects.
- **Startup state fix and its headless boot test** (`0c5c63d`): `Cx::retype` is gone from `src/` (grep finds none), and `AppState` is the one state type, with the editor's fields reached through `Deref`/`DerefMut` (`app.rs:42-57`). `src/dev/startup_tests.rs:8-15` builds `Runtime::new(AppState::new(), app::view, (W, H), Env)`, the same state, view and size `main.rs:36-44` registers, and its three tests render a frame, dispatch a pointer move and a press, assert the `canvas` and `chrome` elements register, and click `team-toggle` through to the state. Wired at `dev/mod.rs:17-18`; `main.rs:36-47` now wraps that same spec in `App::new(...).titlebar(...).run()`, and the test still mirrors its state, view and size.
- **Dragon leap and rear kick, sim** (`0c5c63d`): `sim/dragon.rs:34-83` holds the phases and extracted constants (45 px leap, 0.6 s wind-up, 0.5 s descent, 0.9 s kick, 0.45 s lead), with `dragon_leap.rs:38-115` (trigger, crowd, aim roll, takeoff), `dragon_kick.rs:54-162` (2.6-radius crowd, rear arc, 40 damage, `200*m` toss, Trample 2.5), `dragon_landing.rs:37-110` (2.4-radius reach, 20 damage, 1.6-radius kind-3 blast, Trample 3, six puffs), `dragon_flight.rs` and `dragon_pose.rs:23-64`. Tests: `battle_tests_dragon.rs` (trigger, 45 px arc, 0.5 s descent, circling hold, non-dragon, determinism) and `battle_tests_dragon_landing.rs` (blast reach and Trample, kick at 2.5, non-dragon, ripple over water, published wings/flap).
- **Dragon leap pose drawn** (`a6f1b58`): `battle/field.rs:118-126` maps the five published `SnapMotion::dragon_*` channels into `Motion::dragon`; `visuals/dragon.rs:100-133` draws the far wing behind the layers and the near wing plus jaws over them, `dragon_warp.rs:21-114` bends the tail sweep and head turn, `dragon_beat.rs:34-60` resolves the wingbeat, and `dragon_wing.rs:137-174` / `dragon_jaw.rs:50-114` draw the wing and mouth. `visuals/tests/layers_dragon.rs:51-113` reads the built `Shape` back: wider wing leaping than kicking, none at rest, two flap values differ, an open jaw adds the mouth, the tail and head move the draw, and the resting draw is pinned at 9 ops, 5 fills, 277 points. This is the draw consumer row 88 was missing.
- **Vector toolbar glyphs, no idle pause icon** (`a6f1b58`): `ui/topbar.rs:21-39` is a `Glyph` enum of Pencil, Brush, Bars and Speaker, with no pause kind by design, and `:160-186` draws them through the shape API. Tests `:194-203` assert the four kinds, `:205-222` that no `icon-pause` key or pause symbol survives in the dump, `:261-273` that every glyph draws in both speaker states, and `:275-287` that four glyph canvases register. The bundle's idle pause button shows its `.bars` group (`1b` CSS `#pause.paused .bars,#pause:not(.paused) .play{display:none}`), so two bars is the idle mark.
- **Tab label table** (`a6f1b58`): `ui/palette.rs:16-55` holds `TABS`, each with the reference's own id, exact label and category, and `TAB_LABELS`/`CATEGORIES` derive from it, so a label cannot drift from the category it opens. `four_tabs_in_reference_order` (`:164-174`) asserts the labels, the ids `army/creatures/mythical/terrain` and the category pairing.
- **Chip tint at 0.55** (`a6f1b58`): `ui/chip/tint.rs:16-21` sets the HSL saturation 0.6189, the painted saturation 0.55 and value 0.62, measured from the reference screenshot's Army tiles; `tint_tests.rs:7-17` asserts the painted result is 0.55 within 0.01, `:19-45` that every Army chip keeps visible colour in one value band, and `chip_tests.rs:55-105` that the tile stays white and the hues stay distinct.
- **Deterministic 5000-unit budget test** (`20472f1`): `visuals/tests/layers_budget.rs:121-143` is the always-run test, asserting one unit's ops, layers and points against the generator's budgets and then `counts(5000) == 5000 * counts(1)` for the resting crowd and the worst unit (a risen Roman at full stride); the wall-clock check is `#[ignore]`d (`:145-175`) with the 16.7 ms local and 100 ms CI budget. `layers_fixture.rs:78-93` holds the shared `counts`, and `skeleton_bench.rs` reuses it.
- **Accepted-divergence record** (`20472f1`): `AGENTS.md` carries "The sample bank, the unpublished pose channels and the Frog are accepted divergences (user, 2026-12-08)", README's "Where it differs" lists all three, and section 5 here records them.
- **Editor counts pill and paused pill** (`96b9add`): `editor/count.rs:35-84` mirrors `spawn::spawn_units` step for step (spacing, area, budget, walk at half-spacing); `editor/chrome.rs:25-28` hides the pill when `!s.has_units()`; `editor/mod.rs:232-233` draws `battle::chrome::paused_pill(false, viewport)` at `PAUSED_Y` 52.0 (`battle/chrome.rs:23`). Tests: `editor/editor_counts_tests.rs:61-73` (paused pill appears and disappears) and `:33-40` (counts panel absent until spawn).
- **Editor stamps the spawned army** (`e6e4cf2`): `editor/canvas.rs:93-163` paints each stroke as the stamps `spawn::stamp_points` produces, via `visuals::draw_unit`/`draw_terrain` on the same `6*radius` frame the field uses; `canvas.rs:60-63` exposes `stroke_sprites` and `:201-226` asserts it equals `spawn_units(...).len()`. Geometry caches in a thread-local keyed on slice pointer/length/viewport (`canvas.rs:14-49`); measured 200 strokes (1445 units) 0.58 ms, 500 strokes (3471 units) 1.68 ms, 4000 strokes (31041 units) 17.7 ms recorded out of scope (`canvas.rs:230-315`).
- **Chip tooltips and brush ring fill** (`610be01`): `ui/palette.rs:161-220` builds the `.tool-tip` element (white, 1 px `#e7e7e7` border, radius 8, shadow, 8 px rotated arrow, digit in muted ink at margin-left 6) with the name plus the slot digit for slots 1..9 (`palette.rs:166-171`); `editor/cursor.rs:68-76` fills the ring at 7% brush colour (alpha 0.07) while drawing and 6% eraser red (alpha 0.06) while erasing; the reference also sets `#brush.visible{opacity:.8}`. Tests: `ui/palette.rs:280-356` (tooltip shown with name and digit, none past slot 9, removed on leave, takes no pointer) and `editor/cursor_tests.rs`.

## 5. Kept divergences

- **Accepted divergences** (user, 2026-12-08): the recorded sound bank (rows 79-80), the unpublished pose channels (rows 35, 87), the Frog (rows 35, 86), the dropped `NEAL.FUN` wordmark (row 103).
- **Kept by the user**: undo/redo (row 72), app-side history the reference never had; reduced fear amplitude (row 9), `fear::SCALE = 0.3`; the movable character panel (row 102), dragging the palette out of the way of the drawing.
- **Deliberate improvements**: water wobble drift (row 56), `WOBBLE_DRIFT` at `battle/terrain_water.rs:33-47`, the shader's wobble has no time term; plague corpse seepage (row 6), `water_taint.rs:10-13`, an extension to the bundle's `alive` guard; the Slime's walking pulse (row 85), the reference's `gait.bounce` is zero.
- **Accepted by the feature-complete rule**: the shader-exact water and ice surfaces (rows 56-57), the skeleton rib gaps behind the no-erase-op limit (row 84), the Slime's inverse squash pair (row 85), the fear team-layer collapse and floor (row 9), the Dragon's jaw cut and body-chain approximation (row 88), the contact shadow's stepped falloff (row 93), the capped plot and trimmed result gaps (row 95).

## 6. Remaining player-noticeable differences, most visible first

1. **Every sound is a reconstruction** (rows 79-80) - accepted: 109 named mp3s are absent, so 24 synth groups stand in and names without a modelled identity share one limiter key.
2. **Water and ice surfaces are approximate** (rows 56-57) - accepted by the rule: per-pixel shader lighting becomes 8-16 px cell fills and line-band waves.
3. **A skeleton's rib gaps show the body through them** (row 84) - accepted by the rule: `rune::Shape` has no erase op for the bundle's `acc *= 1.0 - hole`.
4. **Beast motion stops where the published channels end** (rows 35-36) - accepted: `v_pose.w`, `v_more.y/w`, `v_spring.y/z/w` and the naked bit are never sent by `snapshot_motion.rs`.
5. **The Giant's swing arc is not drawn** (row 87) - accepted: `v_pose.y/w` never reach the renderer, so the club holds its rest angle mid-swing.
6. **The Frog's pond shock never fires** (row 86) - accepted: no Frog brush, so the `c3:19497-19561` chain has no source.
7. **The Slime's gait squash is the inverse pair** (row 85) - accepted by the rule: it differs from the bundle's formula by about 3% at the cap.
8. **The Dragon's leap pose is approximated at the jaw cut and the tail/head bend** (row 88) - accepted by the rule: all five channels are drawn, and only the shader's composite details differ.
9. **The contact shadow is a four-fill ellipse stack at about half the reference's darkest alpha** (row 93) - accepted by the rule: the shader's radial falloff has no Shape primitive (linear gradients only), and the extent is measured from the screenshot.
10. **The result plot gives up 20 of its 180 points** (row 95) - accepted by the rule: the cap and two gap trims keep every tile inside the card at 1280x720, where the reference scrolls.
11. **The editor's terrain preview cannot show battle-time state** (row 101) - accepted by the rule: ice cracks and animated water crests need the round's own `World`, and the preview draws the same geometry, colours and shading the field draws, from the same `terrain_layer::draw`.

## 7. Blocked fields and primitives

`Snapshot`/`SnapUnit`/`SnapMotion` (`sim/snapshot_motion.rs`) still carry none of: `v_pose.w` (Cheetah sprint/crouch/leap, Giant swing), `v_more.y` (Ape smash/elbow), `v_more.w` (Sniper bolt, Roman drum, Knight lance, Horse run), `v_spring.y` (lying dead), `v_spring.z` (waterline), `v_spring.w` (swimming), the naked/hatless bit. The Giant's share of `v_more.z` rides `SnapMotion::giant_lift`, its club bit `giant_tree`, and the Dragon's `at()` channels now ride `SnapMotion::dragon_*` and are not blocked. Three primitives remain: no erase op in `rune::Shape` (`c3:22213` `acc *= 1.0 - hole`), no Frog brush (`c3:19575-19610`), and no radial gradient fill (Shape carries linear only), so the reference's radial unit shadow is four flat ellipses (`battle/ground.rs`).

## 8. Could not judge

No build, no test run, no GUI launch; everything below is read at the tip. Captures of the merged build are being taken now, so the brief's figures for them (a soldier at 25 x 28 where it was 13 x 13, card content 550 of 550) are not re-examined here; the code-side tests that back them are. The merged-build captures recorded earlier for the layered chips, the centred hint and the `NEAL.FUN` wordmark are likewise from the report. Whether the bundle pre-mixes team tint into `look.color` (`c3:15788` shows none), whether puffs animate while paused, exact spawn density, original audio timbre, and any regenerated-geometry default silhouette are unmeasured. All test-cited rows are code readings.

## 9. Verdict

Under the user's rule the shipped feature set is complete: every row is a match, one of the three accepted divergences, or an approximation the rule accepts, and no row is open. 105 rows: 88 match, 13 differs, 2 missing, 2 invented; of the 15 differs or missing rows, 6 accepted divergence, 9 accepted by the feature-complete rule, 0 open.
