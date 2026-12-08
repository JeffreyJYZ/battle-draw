# Battle Draw - feature parity audit

Reference: `research/assets/c3e6031.pretty.js` (game), `research/assets/1ba73cf.js` (page/CSS), `research/assets/module527.txt` (ant module), `research/data/*`. Ours: `src/`, at tree `63e0c5d8` = commit `d268a09b7ade9f058fa2a21e641c3f5ca6419c16`.

`git merge-base --is-ancestor d268a09b7ade9f058fa2a21e641c3f5ca6419c16 origin/main` is true; `origin/main` was stale at `e67c440` locally, so I fetched that one ref to resolve the named SHA. The fetched commit's tree is byte-identical to this checkout's HEAD `d949777`. Read-only: no code edited, nothing built or run; every test claim below is a reading of the test's code.

Status: **match** behaviour agrees; **differs** present but divergent; **missing** absent; **invented** present here with no reference counterpart. Bundle paths relative to `research/assets/`; `c3` = `c3e6031.pretty.js`, `1b` = `1ba73cf.js`, `m527` = `module527.txt`.

## 1. Counts per status

| Status | Count |
|---|---|
| match | 76 |
| differs | 9 |
| missing | 1 |
| invented | 1 |

87 rows. The wave's 12 claims: 10 match, 2 partial, 0 differs, 0 missing.

## 2. Feature parity

| # | Behaviour | Status | Ours | Bundle | Delta |
|---|---|---|---|---|---|
| 1 | 29-brush catalogue (8/8/6/7) | match | `src/data.rs:5-242` | `c3:10500-10754` | names and counts agree |
| 2 | Per-unit base stats | match | `unit-stats.json` → `sim/defs.rs`, `defs_table.rs` | `c3:1470-15934` | hp/speed/mass/radius read through |
| 3 | Per-def projectile block | match | `sim/projectile_def.rs:1-193`, `attack_fire.rs:21-109` | `c3:11437-11495`, `:12333-12349` | optional keys, no invented stat |
| 4 | Projectile hit resolution and causes | match | `sim/projectile_step.rs:37-167`, `projectile_hit.rs:9-57` | `c3:3542-3920`, `:6322-6389` | Blow vs Blast, penetration, dead-owner credit |
| 5 | Shield arc block | match | `sim/damage.rs:49-65` | `c3:11028-11040` | identical dot-vs-facing test |
| 6 | Plague carrier, 4 s onset, 0.7 mult | match | `sim/plague.rs:20-160`, `damage.rs:102-109` | `c3:10990`, `:12488-12530` | onset, penalty, burn clears plague |
| 7 | Morale formula, break/rally | match | `sim/morale.rs:36-75`, `morale_table.rs` | `c3:6105-6144` | all terms agree |
| 8 | Cohort casualty ratio | match | `sim/world.rs`, `step.rs:69` | `c3:2867`, `:6107` | one cohort, `1 - size/joined` |
| 9 | Fear field and noise layer | differs | `sim/fear.rs:27-174`, `step.rs:70-85` | `c3:6092-6114`, `:13039-13125` | field and weights ported; amplitude scaled 0.3 (kept by user), floor 1e-3 not 1e-4, 27 layers collapse to 2 |
| 10 | AI sight/alert/reaction/hunt/standoff | match | `sim/ai.rs:34-107` | `c3:6044`, `:6155-6200` | per-def fields consumed |
| 11 | Flock steering | match | `sim/flock.rs:25-135` | `c3:16902-16941` | same-cohort, per-state weights |
| 12 | Per-unit water pace | match | `sim/terrain_hazards.rs:29-50`, `:132-153` | `c3:12131-12142` | hopper/airborne, depth, declared pace, swim clamp, formula; the wake still uses `depthAt`, not the bundle's `wetAt` aquatic/climb gate (`c3:12250-12256`, row 56) |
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
| 26 | Holding gate + red Start pill | match | `app.rs:81-107`, `battle/chrome.rs:46-69` | `c3:10410-10446` | team mode only |
| 27 | 60 Hz clock, dt cap, catch-up | match | `sim/clock.rs:17-37` | `c3` loop `h.a` | 1/60, 0.25, 4 |
| 28 | Movement accel/decel/turn/mass | match | `sim/motion.rs:67-146` | `c3:17100-17175` | sqrt(mass) scaling |
| 29 | Team split at midline | match | `app_geometry.rs`, `app.rs:124` | `c3:9581`, `:9684` | centroid x vs mid |
| 30 | Normal and team modes | match | `sim/battle.rs`, `battle_setup.rs:78-82` | `c3:10410` | toggle routed |
| 31 | Midline, team labels, paused pill | match | `battle/chrome.rs:71-129` | `1b` `#midline`, `#paused` | labels and sizes agree |
| 32 | 29 distinct SDF silhouettes | match | `unit-geometry.json`, `visuals/store.rs:78-148` | `c3:22213` | area/comp-key test under 1% |
| 33 | Pose silhouettes | match | `sim/pose.rs:74-94`, `battle/field_unit_tests.rs:88` | `c3:22213` | coarse id set over continuous `v_pose` |
| 34 | Beast and undead eyes | match | `unit-geometry.json`, `visuals/draw.rs:43-61`, `giant_eye.rs` | `c3:22213` | every beast has eye layers; risen eye variants |
| 35 | Risen body extras | differs | `tools/geom/undead.ts:38-120`, `visuals/draw.rs:112-115` | `c3:22213` (`undead` blocks) | ribs/rot/risen arm drawn; Frog rot unreachable (no Frog brush), naked mix never drawn |
| 36 | Walking legs | match | `visuals/walk.rs:22-49`, `legs.rs:88-124` | `c3:22213` (`footStep`) | own-phase cycle, tapered limb; crouch/gallop tuck and Ape elbow omitted |
| 37 | Sway spring | match | `sim/sway.rs:32-97`, `visuals/motion.rs:19-121` | `c3:26178-26198` | 90/6/±0.9, 8 substeps; gait target adapted |
| 38 | Giant chomp | match | `visuals/giant.rs:29-104` | `c3:22213` | gape, ramp, four bites, teeth |
| 39 | Giant eye dart | match | `visuals/giant_eye.rs:56-114` | `c3:2299-2306`, `:2427-2433` | beat, snap, undead pupil |
| 40 | Ear flop and gut jiggle | match | `visuals/motion.rs:115-163` | `c3:22213` | anisotropic gut exact; ear tip shift approximates per-ear motion |
| 41 | Draw scale from radius | match | `battle/field.rs:106` | `c3:27693` | quad `3*radius` |
| 42 | Body colour per unit | match | `battle/field.rs:77` | `c3:15788` | own `look.color`, not team tint |
| 43 | Wounded units keep size | match | `battle/field.rs:106` | `c3:27693` | no health term |
| 44 | Falling corpse 0–1.1 s | match | `battle/effects/body.rs` | `c3:27206`, `:27634` | 0.75 s hold, 0.35 s fade |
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
| 56 | Water shading and ripples | differs | `battle/terrain_water.rs:37-47`, `terrain_water_taint.rs:39-78`, `sim/water_taint.rs:28-54`, `sim/terrain_peel.rs:16-32`, `sim/attack.rs:80-90`, `sim/water_fx.rs:58-76`, `sim/dragon_landing.rs` | `c3:22220`, `:24503-24626`, `:52-65`, `:5352-5364`, `:907-911`, `:11180-11204`, `:28009-28048` | taint producer, all four ripple sources and the kind-3 ring are now present, the Dragon leap landing included; still differs: invented time-drifted shore wobble, line-band waves, cell-quantised fills, aquatic/climb wake gate |
| 57 | Ice shading | differs | `battle/terrain_ice.rs:43-109`, `terrain_ice_sheen.rs:14-72` | `c3:22224`, `:24629-24727` | sheen banded to 3 alphas at 8 px, separate lake tint, rim not `smoothstep` |
| 58 | Grenadier death-drop | match | `sim/specials_apply.rs:133-163` | `c3:5092-5100` | 25%, fuse, blast 125 |
| 59 | Zombie bite infects and raises | match | `sim/specials_apply.rs:31-70` | `c3:15320`, `:11049` | timers and raise agree |
| 60 | Slime split, 3 generations | match | `sim/specials_apply.rs` `split_slime` | `c3:18998-19030` | halving and cap |
| 61 | Boar/Cavalry toss, slow, heal | match | `sim/trample.rs:100-169`, `sim/specials_apply.rs:52-85` | `c3:307-364`, `:893-906`, `:341-350` | full radial sweep, `brace*j` recoil on `T<1`, heal gated by `0.05<=depth<0.75`, frozen excluded, 30-tick 0.6 Dust puff |
| 62 | Win conditions and grace | match | `sim/battle_watch.rs:27-64` | `c3:10446-10457` | 1.2 s grace, draw |
| 63 | Outcome bands | match | `sim/battle_watch.rs:70-79` | `c3` `jt()` | sub line `<band> in <time>` |
| 64 | Result wording | match | `ui/result_copy.rs:10-30` | `1b` `_={left:…}` | verbatim |
| 65 | Report card and tiles | match | `ui/result_card.rs`, `result_highlights.rs` | `1b` `report-card`, `c3:8993-9398` | 15 tile kinds from the kill ring |
| 66 | Result-in animation | match | `ui/result.rs:137-152` | `1b` `@keyframes result-in` | duration, curve, scale |
| 67 | Speed controls | match | none | none | both pause-only |
| 68 | Period steps one tick | match | `run_keys.rs:59-65` | `1b` `"Period"===t.code` | no banking |
| 69 | Digit slots and Backquote | match | `editor/keys.rs:25-31`, `ui/stats.rs` | `1b` `Digit[1-9]` | nth chip, three stat lines |
| 70 | Mute persisted | match | `prefs.rs:32-77`, `app.rs:141-175` | `c3:7780`, `:7880` | same key and values |
| 71 | Save/load drawing | match | none | bundle: mute only | both absent |
| 72 | Undo/redo strokes | invented | `editor/history.rs`, `keys.rs:44-53` | zero `undo`/`ctrlKey` in `c3` | kept by user |
| 73 | Draw/erase/wheel/C/Tab | match | `editor/pointer.rs`, `keys.rs:19-56` | `1b` hint, `c3:6959-6969` | bindings agree |
| 74 | Erase as field sweep | match | `run_keys.rs:138-160`, `editor/sweep.rs:37-90` | `c3:6959-6969` | circle walk, cohort recount |
| 75 | Brush cursor ring | match | `editor/cursor.rs`, `theme.rs:59-61` | `1b` `#brush`, `.erasing` | dashed erase ring |
| 76 | Start pill style | match | `battle/chrome.rs:20-69` | `1b` `#start`, `.big-button` | fill/ink/type agree |
| 77 | Fonts and theme | match | `ui/theme.rs:63-88` | `1b` Luckiest Guy + Roboto | fonts bundled, palette asserted |
| 78 | Determinism and 5000×600 | match | `sim/battle_tests_sim.rs` | `REPORT.md` | code read, not run |
| 79 | Audio mixer and gates | differs | `audio/mixer/play.rs:83-95`, `gates.rs:143-159`, `names.rs:22-36` | `c3:7205-7356`, `:7704-7729`, `:8150-8242` | 0.1 s window now keyed by voice/event/preset name; names without a modelled identity still share a key, and only 24 preset rows exist |
| 80 | Audio sound set | differs | `audio/presets.rs`, `synth.rs`, `catalog.rs` | `c3:7205-7356` | 24 synth groups with 4 takes for 109 named mp3s; unshippable originals |
| 81 | Kill ring 50 000 | match | `sim/kill_log.rs:16-24` | `c3:14307` | FIFO, deferred allocation |
| 82 | Layer geometry cache | match | `visuals/store.rs:19-169`, `tests/layers_budget.rs` | `c3:22209` | OnceLock, static slices, under 16.7 ms |
| 83 | Hill sprite | match | `visuals/hill.rs:91-184`, `hill_mound.rs` | `m527:468-478`, `c3:26339` | height/spread/wander exact; capped grain budget |
| 84 | Skeleton rib cage and eye | differs | `visuals/skeleton.rs:22-25`, `:86-90`, `:103-125`, `draw.rs:139` | `c3:22213` (`SKELETON_*`), `:18439`, `:26286` | pinprick pupil exact (`rr*0.28` at `rr*0.15`); gaps still show the body under them (no erase op) |
| 85 | Slime leap and squash | differs | `sim/slime.rs:93-192`, `effects/squash.rs:30-41`, `visuals/frame.rs:64-89` | `c3:18747-18924`, `:24102-24108`, `:26205-26227` | arc, jelly and whole-body hop squash now drawn; `gt` gait bounce and the `(1±vt)` coil still absent |
| 86 | Pond electric shock (Frog) | missing | none | `c3:19497-19561` | no Frog prop or water-shock chain; WaterShock arm has no emitter |
| 87 | Giant attacks | differs | `sim/giant_attack.rs`, `giant_start.rs`, `giant_tree.rs`, `giant_throw.rs`, `giant_hurl.rs`, `giant_swing.rs`, `sim/dragon.rs`, `dragon_leap.rs`, `dragon_flight.rs`, `dragon_landing.rs`, `dragon_kick.rs`, `toss.rs`, `water_fx.rs:58-76`, `battle/effects/blasts.rs:45-64`, `visuals/giant_hoist.rs`, `giant_club.rs` | `c3:21467-21973`, `:11392-11422`, `:11198`, `:27863-27888`, `:22213`, `:1555-2069` | stomp, swing, hurl, tree carry/hoist and the throw now present; the hoist/throw arm and the carried tree are drawn from `SnapMotion::giant_lift`/`giant_tree`, the club stays at its rest angle during a swing (`v_pose` unpublished); the Dragon's leap and rear kick now emit their Tramples and the leap's blast, but no drawn leap pose reads `SnapMotion::dragon_*` yet |

## 3. Wave claims, verified

| Claim | Verdict | Evidence |
|---|---|---|
| Taint producer, 30-tick spread and infection | match | `sim/water_taint.rs:20-54` is `c3:805-811`, `:819`, `:907-911`: 30-tick spread at 1.5, 30-tick per-unit stamp offset by index, 0.15/s catch, 25 s life. Deliberate extension: a plague corpse still seeps (`c3:850` skips dead) |
| Boar heal gate | match | `specials_apply.rs:55-85` applies the `0.05<=depth<0.75`, non-frozen gate and 30-tick 0.6 Dust puff of `c3:893-906` |
| Shield-brace recoil | match | `sim/defs.rs:21` + `unit-stats.json` Roman brace 40 (`c3:5549`), `trample.rs:148-155` applies `brace*j` when `T<1` (`c3:341-350`) |
| Giant hurl incl. interrupted hold | match | `giant_hurl.rs:34-57` mass<2.5, airborne/prop, 20% roll (`c3:21768-21782`); `:60-119` lift, arc, 160 heal, swallow; release at `:67-71`/`toss.rs:91-95` matches `Y` (`:21880-21888`). Base mass, not live mass, gates the grab |
| Ice friction gate | match | `terrain_ice_field.rs:186-188` is `hp>0 && level>=0.05` (`c3:12019-12026`), consumed at `terrain_hazards.rs:126`, `:157-161` |
| Peel/Boar/Piranha ripple sources | match | `terrain_peel.rs:16-32` (`c3:52-65`), `specials_apply.rs:73-84` (`:898-906`), `attack.rs:80-90` (`:5352-5364`) emit through `water_fx::splash_puff`, the bundle's 4*(0.6+size)/-1.2*size splat |
| Water-explosion kind-3 blast | match | `water_fx.rs:58-76` adds the 8 Splash puffs and kind-3 blast at 0.8 radius, with a `w.blasts` ring (`c3:11186-11198`) that `effects/blasts.rs` draws |
| Per-name audio limiter | partial | `names.rs:22-36`, `gates.rs:143-159`, `play.rs:83-95` key named voices by name (`c3:7704-7729`, `:8238-8242`); events routed only to a preset still share `Key::Event`/`Key::Preset` |
| Pinprick pupil | match | `skeleton.rs:22-25`, `:86-90`, `:103-125` draws `rr*0.28` at `(rr*0.15,0)` from each socket (`c3:22213`) |
| Squashed ring after units | match | `effects/blasts.rs:14-39`, `:45-64` is `c3:27863-27888`; `field.rs:123-125` draws it after units (`c3:25488`, `:25494`) |
| Slime squash | partial | `effects/squash.rs:30-41` reproduces the air/anticipation/landing terms (`c3:24102-24108`), `frame.rs:64-89` scales x by k and y by 1/k (`c3:26205-26227`); the wander coil and gait bounce remain |
| Deterministic skeleton budget test | match | `visuals/tests/skeleton_bench.rs:63-110` asserts one unit's ops/fills/points × 5000, plus an ignored 16.7 ms local/100 ms CI wall check |

## Kept divergences

- **Undo/redo** (row 72): app-side history the reference never had; kept by the user.
- **Reduced fear amplitude** (row 9): `fear::SCALE = 0.3`, kept by the user; half-lives and weights untouched.
- **Water wobble drift** (row 56): `WOBBLE_DRIFT`, `battle/terrain_water.rs:33-47`, port invention; the shader's wobble has no time term.
- **Plague corpse seepage** (row 6): `water_taint.rs:10-13`, port extension to the bundle's `alive` guard.

## Remaining player-noticeable differences, most visible first

1. **Every sound is a reconstruction** (rows 79-80) - unshippable asset: 109 named mp3s are absent, so 24 synth groups stand in and names without a modelled identity share one limiter key.
2. **Water and ice surfaces are approximate** (rows 56-57) - missing engine primitive: per-pixel shader lighting becomes 8-16 px cell fills and line-band waves; the shore wobble is time-drifted (invented).
3. **A skeleton's rib gaps show the body through them** (row 84) - missing engine primitive: `rune::Shape` has no erase op for the bundle's `acc *= 1.0 - hole`.
4. **Beast motion stops where the published channels end** (rows 34-36, 85 and the blocked list) - unpublished channel: `v_pose.w`, `v_more.y/w`, `v_spring.y/z/w` and the naked bit are never sent by `snapshot_motion.rs`.
5. **The Giant's swing arc is not drawn** (row 87) - unpublished channel: `v_pose.y/w` (attack pose and signature move) never reach the renderer, so the club holds its rest angle mid-swing; the hoist/throw arm and the carried tree now follow `SnapMotion::giant_lift`/`giant_tree` (`visuals/giant_hoist.rs`, `giant_club.rs`).
6. **The Frog's pond shock never fires** (row 86) - missing reference state: no Frog brush, so the `c3:19497-19561` chain and its WaterShock emitter have no source.
7. **The Slime's gait bounce and coil scale are absent** (row 85) - unported behaviour with symbol (`visuals/frame.rs` `jelly`/`squash`, `battle/effects/squash.rs`).
8. **The rest of the reference water pass is unported** (row 56) - unported behaviour with symbol (`water_taint.rs` covers only taint/Boar): burning-unit and kindled Steam, the AntHill's 30*min(1,depth) water damage and 20-tick Splash puff, and the wake sound (`c3:856-868`, `:870-881`, `:882-892`, `:912-922`).
9. **The wake ignores aquatic and climbing bodies** (row 56) - unpublished channel: `water_fx`/`terrain_hazards` use `depthAt`, the bundle's `wetAt` reads `depthUnder` and skips `z>0 || climb>0` (`c3:12250-12256`).
10. **The Dragon's leap and kick are not drawn** (rows 56, 87) - unpublished channels: the sim now runs the leap, its landing blast/Trample and the 2.5 kick (`sim/dragon*`) and publishes the `at()` channels on `SnapMotion::dragon_*`, but no visuals consumer reads them, and the `Flap`/`Descend` sounds have no `Sfx` entry.

## Blocked fields and primitives

`Snapshot`/`SnapUnit`/`SnapMotion` (`sim/snapshot_motion.rs`) carry none of: `v_pose.w` (Cheetah sprint/crouch/leap, Giant swing), `v_more.y` (Ape smash/elbow), `v_more.w` (Sniper bolt, Roman drum, Knight lance, Horse run), `v_spring.y` (lying dead), `v_spring.z` (waterline), `v_spring.w` (swimming), the naked/hatless bit. The Giant's share of `v_more.z` now rides `SnapMotion::giant_lift` and its club bit `giant_tree`. Two more: no erase op in `rune::Shape` (`c3:22213` `acc *= 1.0 - hole`), and no Frog brush (`c3:19575-19610`).

## Could not judge

No build, no test run, no GUI launch. Whether the bundle pre-mixes team tint into `look.color` (`c3:15788` shows none), whether puffs animate while paused, exact spawn density, original audio timbre, and any regenerated-geometry default silhouette are unmeasured. All test-cited rows are code readings.

## Verdict

Of 87 rows, 76 match, 9 differ, 1 is missing and 1 is invented. Full parity is not reached: the original mp3 bank cannot ship, the renderer has no per-pixel or erase primitive, the snapshot omits the animation channels the bundle's beast and Giant poses read, and the Frog chain, the Dragon's breath/roar states and the remaining water-pass branches stay unported.
