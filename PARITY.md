# Battle Draw - feature parity audit

Reference: `research/assets/c3e6031.pretty.js` (game), `research/assets/1ba73cf.js` (page/CSS), `research/assets/module527.txt` (the ant colony module), `research/data/*`. Ours: `src/`.

This closing pass re-read every row in the code and the bundle on 2026-12-08, against the committed tree at `2d64eec` (`feat/audio-and-undead`), after the water-field, ripple, per-cell ice, skeleton, WaterShock, slime-leap, undead and audio waves. The wave touched only the files listed by `git diff --name-only e0926ac 2d64eec`; every row whose files it touched was re-derived from the current files, and the rows in files it did not touch are carried from the same-tree pass, since those files are byte-identical. It is a read-only audit: nothing was built or run, so every test claim below is a reading of the test's code, not a green run.

Status key: **match** = behaviour agrees with the bundle; **differs** = present but the behaviour diverges; **missing** = absent; **invented** = present here with no bundle counterpart.

Bundle paths are relative to `research/assets/`; `c3` = `c3e6031.pretty.js`, `1b` = `1ba73cf.js`, `m527` = `module527.txt`.

## Status counts

| Status | Count |
|---|---|
| match | 73 |
| differs | 11 |
| missing | 2 |
| invented | 1 |

87 rows.

## Feature parity

| # | Behaviour | Status | Ours | Bundle | Delta |
|---|---|---|---|---|---|
| 1 | 29-brush catalogue (8/8/6/7) | match | `src/data.rs:5-242` | `c3:10500-10754`, `research/data/unit_*.js` | names, categories, counts agree |
| 2 | Per-unit base stats from the data table | match | `assets/data/unit-stats.json` → `src/sim/defs.rs`, `defs_table.rs` | `c3:1470-15934` def objects | hp/speed/mass/radius read straight through |
| 3 | Per-def projectile block (speed, damage, spread, magazine, reload, penetration, tracer, aim gate) | match | `src/sim/projectile_def.rs:1-193`, `attack_fire.rs:21-109` | `c3:11437-11495`, `c3:12333-12349`, `c3:12939-12958` | every key is optional and a missing one falls to a documented constant (the Archer's arrow uses `distance/(0.45+distance/520)`); no invented stat |
| 4 | Projectile hit resolution and causes (penetration, shield density, blast, owner credit) | match | `src/sim/projectile_step.rs:37-167`, `projectile_hit.rs:9-57` | `c3:3542-3543`, `c3:3565-3920`, `c3:6322-6389` | body hit is Blow, burst is Blast; penetration spends `(pen-density)/pen`; a grenade from a dead owner credits nobody |
| 5 | Shield arc block | match | `src/sim/damage.rs:49-65` | `c3:11028-11040` | dot-vs-facing arc test identical |
| 6 | Plague carrier, 4 s onset, 0.7 damage mult | match | `src/sim/plague.rs:20-160`, `damage.rs:102-109` | `c3:10990`, `c3:12488-12530` | onset, penalty and burn-clears-plague agree |
| 7 | Morale formula, break/rally, per-unit table | match | `src/sim/morale.rs:36-75`, `morale_table.rs` | `c3:6105-6144` | baseline/odds/wound/breakAt/rallyAt match |
| 8 | Cohort casualty ratio feeding morale | match | `src/sim/world.rs`, `step.rs:69` | `c3:2867`, `c3:6107` | one cohort per team, `1 - size/joined` |
| 9 | Fear field and noise layer sampled into morale and the Boar alert | differs | `src/sim/fear.rs:27-174`, `step.rs:70-85`, `step.rs:121-129` | `c3:6092-6114`, `c3:13039-13125`, `c3:22582` | field, splats, decay, bilinear sample and noise→Alert are ported; amplitude is scaled 0.3 (kept by the user), the zero floor is 1e-3 not 1e-4, and 27 faction layers collapse to 2 teams |
| 10 | AI: sight/alert sight/reaction/hunt/standoff | match | `src/sim/ai.rs:34-107` | `c3:6044`, `c3:6155-6200` | per-def fields consumed |
| 11 | Flock separation/cohesion steering | match | `src/sim/flock.rs:25-135`, `step_move.rs` | `c3:16902-16941` | same-cohort, per-state weights |
| 12 | Per-unit water pace | differs | `src/sim/terrain_hazards.rs:25-31`, `:118-139`, `defs.rs` waterPace | `c3:12131-12142` | the declared `waterPace` is used first, but the fallback wades at a constant `SWIM_DEPTH` (0.5) instead of the cell's `depthAt`, and the `swims` depth clamp is applied to every unit with no declared pace; 8 of 22 defs declare one, so 14 brushes wade at the wrong depth (deep water too fast, shallow too slow), and a body on the dry rim still wades |
| 13 | Per-unit water armour | match | `src/sim/damage.rs:110-115` | `c3:11000` | only a declared value applies (Alligator 0.5) |
| 14 | Colony loop: hatch, food→eggs, soldier share, caps | match | `src/sim/colony_hatch.rs:19-49`, `colony_consts.rs` | `c3:4579-4589`, `m527:262-355` | 1.5 food per egg, 3 s hatch, 0.2 soldier share from 16 indoors |
| 15 | Colony only where an ant hill was drawn | match | `src/sim/colony_hill.rs`, `colony_seed.rs:54` | `m527:127-153`, `c3:4488-4509` | a colony exists per cluster of drawn ants, its hill on the first ant |
| 16 | Ant hill as a real prop unit (stats, no brain, shootable, burnable) | match | `src/sim/hill.rs:55-100`, `defs_table.rs:43-52` | `m527:407-467`, `c3:4501-4509`, `c3:6740`, `c3:3871` | radius 7, hp 150, mass 1e3, flammability 0.35, burnTime 8, prop/unpaintable; AI skips it (`combat.rs:20`) |
| 17 | Hill death releases the colony | match | `src/sim/hill_death.rs:19-129` | `c3:4520-4562`, `m527:455-466` | reserve spills as live ants, soldiers first, radial velocity 80, spread `r*0.6` by `r*0.4` on `Yt.n(size) = (7 + 5*size)*1.1` (`m527:402-404`, `c3:4531`, `:4540-4541`), and four 0.9 Dust puffs are added |
| 18 | Corpse feeding banks `3*mass` (burning half) | differs | `src/sim/colony_carry.rs:29-57`, `:83-132`, `colony_haul.rs:1-38` | `c3:4419-4428`, `c3:4612-4621`, `m527:12-14`, `m527:74` | the bank is `3 × mass × (burning ? 0.5 : 1)` and the hauler count `ae` is now poured, but the bundle banks only once `Ut[q] >= h`, i.e. after every wanted hauler has arrived within 14 px (`:4621-4628`); ours banks on the first arrival and sends the rest home (`colony_carry.rs:41-50`) |
| 19 | Corpse feeding side effects (plague, ignition) | match | `src/sim/colony_carry.rs:83-109` | `c3:4426-4427` | a burning corpse kindles the hauler for 4 s and a sick one sets `col.plague = 20`; both written |
| 20 | Alarm pour (5 s window, 0.08 s burst) | match | `src/sim/colony_pour.rs:85-131`, `colony.rs:180-183` | `c3:4639-4659` | a single-tick hill loss over 0.5 hp arms 5 s; while open it pours `aimY` defenders every 0.08 s under the live cap |
| 21 | Alarm foe record and foe-directed defence | differs | `src/sim/hill.rs:97-108`, `:130-162`, `colony.rs:109-122`, `colony_forage.rs:158-177` | `m527:445-452`, `m527:181`, `c3:14810-14830` | the foe is recorded from the attacker, dropped past 450 px and aimed at by defenders, and the arming radius is now `110 + hill radius` (`M + (settled ? radius : 40)`); the bundle also arms on a foe within 30 px of an ant and on the remembered foe itself (`c3:14820-14825`), which the port does not test |
| 22 | Necromancer role gate, corpse choice, hop, raise, shock | match | `src/sim/necromancer.rs:57-180`, `necromancer_raise.rs:18-148`, `necromancer_seek.rs:35-129` | `c3:18413-18536`, `c3:18596-18668` | 8 s/1.5 s role gate, nearest unclaimed corpse, 28 px hop on the caster's side once per 6 s, 1.2 s wind-up, 90 px raise, 240 px shock |
| 23 | Necromancer enemy-evade hop | match | `src/sim/necromancer.rs:100-115`, `necromancer_seek.rs:45-100` | `c3:18376-18395`, `c3:18611-18634` | ten directions 260 px away, 120 px clearance, radius + 30 pad, shared 6 s hopStart; both hop ends now raise the six-puff ring and the landing plays Teleport, as the bundle does |
| 24 | Height axis: z/vz, toss, gravity, land, fall damage | match | `src/sim/toss.rs:53-121`, `step.rs:30-43` | `c3:11267-11351`, `c3:17029-17034` | gravity 900, heavy shove, 8·v/400 agree; the landing puff's wet test is now `depthAt >= d && !frozenAt` (`:11361-11391`) |
| 25 | Airborne bodies excluded from ground hits | match | `src/sim/attack.rs:16-19`, `combat.rs:99-105`, `terrain_hazards.rs` | `c3:11322` `Et` guards | airborne skipped by melee, projectiles, terrain |
| 26 | Holding gate + red Start pill | match | `src/app.rs:81-107`, `battle/chrome.rs:46-69` | `c3:10410-10446` | team mode only (`b.started = !teams`, `app.rs:94`); test `a_normal_battle_ticks_on_the_first_frame_with_no_pill` |
| 27 | Fixed 60 Hz clock, dt cap, 4-tick catch-up | match | `src/sim/clock.rs:17-37` | `c3` loop `h.a` | 1/60, 0.25 cap, 4 max |
| 28 | Movement: accel/decel/turn/speed/mass | match | `src/sim/motion.rs:67-146` | `c3:17100-17175`, `c3:11327` | sqrt(mass) accel scaling |
| 29 | Team split by midline | match | `src/app_geometry.rs` `split_at_midline`, `app.rs:124` | `c3:9581`, `c3:9684` | centroid x vs mid |
| 30 | Normal and team battle modes | match | `src/sim/battle.rs` `Mode`, `battle_setup.rs:78-82` | `c3:10410` | toggle routed |
| 31 | Team midline + Red/Blue labels + paused pill | match | `src/battle/chrome.rs:71-129` | `1b` `#midline`, `#team-labels`, `#paused` | labels "Red team"/"Blue team" at 50 pt, paused 52/86 |
| 32 | 29 distinct SDF silhouettes | match | `assets/data/unit-geometry.json`, `src/visuals/store.rs:78-148` | `c3:22213` shader branches | 29 brushes with 29 distinct areas and comp keys (the regenerated file still holds 29); `every_brush_matches_its_reference_sdf` holds each within 1% |
| 33 | Pose silhouettes (jaw, prone, hang, agape, romanV) | match | `src/sim/pose.rs:74-94`, `snapshot_rebuild.rs:51`, `battle/field_unit_tests.rs:88` | `c3:22213` branch states | every pose resolves from sim state and reaches the renderer through `SnapUnit.pose`; a coarse id set over the shader's continuous `v_pose` |
| 34 | Beast eyes and undead eye variants | match | `assets/data/unit-geometry.json`, `src/visuals/draw.rs:43-61`, `150-158`, `motion.rs:33-51`, `giant_eye.rs` | `c3:22213` | every beast carries eye layers (Boar/Ape brow+pupil, Giant/Dragon disc+pupil, Gator iris); a risen body draws the milky eye, the Boar's small pupil and the Giant's 0.07 |
| 35 | Risen body extras (ribs, rot, risen arm, naked mix) | differs | `tools/geom/undead.ts:38-120`, `src/visuals/draw.rs:112-115`, `shade.rs:86-98` | `c3:22213` (`if (undead)` in `boarBean`/`ratBean`/`alligatorBean`/`cheetahBean`/`frogBean`/`giantBean`/`beanBody`) | Boar/Rat/Alligator/Cheetah ribs, a bean's rot, and a Giant's rot and risen arm are generated as overlays and drawn only for a risen unit; the rot is clipped at the widest ink (`OL_MAX`), so it never exceeds the inked body at any radius. The Frog's rot is transcribed but unreachable (no Frog brush in this port), and the naked mix never draws because no naked flag is published |
| 36 | Walking legs | match | `src/visuals/walk.rs:22-49`, `legs.rs:88-124`, `legs_joint.rs:39-130`, `draw.rs:33-41` | `c3:22213` `footStep` | the shader's continuous cycle is now read at the unit's own phase for every brush (`limb_shift`), and a beast's leg is redrawn as a hip-to-ankle taper with a Cheetah knee and Ape elbow; approximations: the joint omits the crouch/gallop tuck (`pose.w`), limb widths come from the baked outline rather than the shader's taper radii, and the Ape arm elbow (`more.y`) is not drawn |
| 37 | Sway spring | match | `src/sim/sway.rs:32-97`, `visuals/motion.rs:19-121` | `c3:26178-26198`, `c3:25163-25168` | stiffness 90, damping 6, ±0.9 clamp, 8 sub-steps; the gait target is adapted to speed/walk speed because no gait table exists here |
| 38 | Giant chomp | match | `src/visuals/giant.rs:29-104` | `c3:22213` | gape, eating ramp, four bites from the raw meal, maw and teeth |
| 39 | Giant eye dart | match | `src/visuals/giant_eye.rs:56-114` | `c3:2299-2306`, `c3:2427-2433` | beat, snap, range, eating slide/shrink/disc growth, undead pupil |
| 40 | Ear flop and gut jiggle | match | `src/visuals/motion.rs:115-163` | `c3:22213` (`EAR_FLOP`, `GUT_JIGGLE`) | the gut is now the shader's anisotropic pair: centre `(-0.06 sway, 0.05 j)`, radii `(1 + 0.5j, 1 - j)` with `j = GUT_JIGGLE sin(2φ - 0.6) min(stride,1)`. An ear is an approximation: a tip shift plus a turn about its base, where the shader moves each ear's own tip |
| 41 | Per-unit draw scale from radius | match | `src/battle/field.rs:106` `3.0 * u.radius` | `c3:27693` `3*y*M*D` | quad is `3 * radius`; `two_radii_draw_at_two_sizes` |
| 42 | Per-unit body colour | match | `src/battle/field.rs:77`, `snapshot_rebuild.rs:66` | `c3:15788` `n.look.color` | tinted from the brush's own colour; `colour_comes_from_the_unit_not_the_team` |
| 43 | Wounded units keep their size | match | `src/battle/field.rs:106` | `c3:27693` | no health term; `a_wounded_unit_keeps_its_size` |
| 44 | Falling/lying corpse body for 0–1.1 s | match | `src/battle/effects/body.rs`, `effects/draw.rs:118-129` | `c3:27206`, `c3:27634-27636` | 0.75 s hold then 0.35 s fade; `the_body_is_drawn_before_the_ghost_starts`, `the_body_is_gone_after_its_window` |
| 45 | Death ghost sprite (hat, highlight, span) | match | `src/battle/effects/ghost.rs`, `effects/mod.rs:47-78` | `c3:22209` `v_shape==16`, `c3:27198-27246` | the hat is the brush's own headgear, the highlight is drawn and turned, and the ghost runs to 1.55 s |
| 46 | Corpse and ghost colour | match | `src/battle/effects/draw.rs:119-124`, `kinds.rs:82-97`, `spawn.rs:107-121` | `c3:27238`, `c3:27680` | body and ghost paint the dead unit's own `look.color`, never a team tint |
| 47 | Puff sub-quad geometry (dust 6, spray 6, trail ≤16) | match | `src/battle/effects/puffs.rs:32-127` | `c3:27818-27862`, `c3:27106-27134` | curves, counts, hashes agree |
| 48 | Puff draw primitive (Smoke sprite) | match | `src/battle/effects/draw.rs:98-117` | `c3:25013` `v_shape == 14` | 40-segment lobed contour `r = 0.675 - 0.08·sin(5a + 6φ)`, not an axis-aligned square |
| 49 | Spawn dust when a unit appears | match | none | no `puffs.add` in `spawnUnit` (`c3:6895-6942`) | the earlier invention was removed; neither side emits a puff on spawn |
| 50 | Hit flash (0.12 s, 0.4 blocked / 1.0 clean, lum gate) | match | `src/battle/effects/state.rs:88-90`, `draw.rs:16-39` | `c3:6158`, `c3:11004`, `c3:22213` | decay and luminance gate identical |
| 51 | No screen shake, frost puffs or impact marks | match | removed; `src/battle/view.rs` asserts it | bundle has none | prior inventions are gone |
| 52 | Terrain hazards: wall box, water, ice, mines, banana, barrel, tree solid | match | `src/sim/terrain_hazards.rs`, `blasts.rs` | `c3:11099`, `c3:18086-18143` | radii/falloff/blast agree; the fluid tests are footprint membership where the bundle reads `depthAt`/`frozenAt`, scored in rows 12 and 57 and listed under Closable |
| 53 | Tree as sniper perch (climb, hang, query) | match | `src/sim/stance_perch.rs`, `sim/pose.rs:90` | `c3:17806-17811` | a sniper or ape takes a live tree, climbs and hangs (pose 5) |
| 54 | Perch canopy cutaway | match | `src/battle/canopy_front.rs:27-94`, `src/battle/perch.rs:20-146` | `c3:22213` (`PERCH_HEIGHT`, `PERCH_LEAF_*`, `APE_HANG_LEAF`) | a front canopy pass fills even-odd with the climber's rows cut out and inks the scalloped edge; approximation: the pass runs after all units rather than y-sorted with them, and rows are sampled a px apart |
| 55 | Wall shading (face, top, courses, flagstones, cracks, chips) | match | `src/battle/terrain_wall.rs:60-194` | `c3:22228` `walls.frag` | face/top offsets, blocks 13, flags 18, cracks 11 and chips are drawn; approximations: one flat face colour instead of the foot-darkening ramp, Voronoi joints clipped by sampling |
| 56 | Water shading (depth ramp, shore, waves, crests) | differs | `src/battle/terrain_water.rs:63-186`, `terrain_cells.rs:136-140`, `src/sim/terrain_mask.rs:45-148` | `c3:22220` `water.frag`, `c3:24503-24516`, `c3:12101-12130` | the ramp now mixes band→deep by the softened deep channel and the surface drifts on the battle clock, but the water is still drawn once per footprint (each at alpha 0.92, so an overlap double-paints) where the bundle draws the one global field once; the shader's static wobble is drifted along x by time (an invented animation, `WOBBLE_DRIFT`), `t.r += 0.1` is not applied, the taint layer `t.b` is not drawn, and the ripple is drawn as iso-lines at ±0.1 instead of the shader's two-band crest mix |
| 57 | Ice shading (frost, lake tint, sheen, cracks) | differs | `src/battle/terrain_ice.rs:37-133`, `src/sim/terrain_ice.rs:30-80`, `terrain_ice_field.rs:32-187` | `c3:22224` `ice.frag`, `c3:1276-1388`, `c3:24706-24723` | the Voronoi net is exact and the sim now keeps per-cell hp with a real blast `harm`; but the renderer is handed the footprint mean crack (`IceSheet`), so local cracks do not show, the lake tint falls back to a boolean inset because no ice row carries the water window, and the sheen is clipped lines over a sampled field rather than the shader's per-pixel mix |
| 58 | Grenadier death-drop grenade (25 %, fuse, blast 125) | match | `src/sim/specials_apply.rs:133-163`, `battle.rs:164-166` | `c3:5092-5100`, `c3:4881-4892` | lob, fuse jitter and falloff agree |
| 59 | Zombie bite infects and raises | match | `src/sim/specials_apply.rs:31-70`, `attack.rs:28-34` | `c3:15320`, `c3:11049` | infection timers and raise agree |
| 60 | Slime split below half, 3 generations | match | `src/sim/specials_apply.rs` `split_slime`, `battle.rs:147` | `c3:18998-19030` | halving and generation cap |
| 61 | Boar/Cavalry toss + slow (+ Boar water heal) | match | `src/sim/attack.rs:40-100`, `specials_apply.rs` `water_heal` | `c3:22447-22459`, `c3:15574-15585` | tossUp/Speed, stun, slow, heal gate agree; the Trample size passed here is the Giant stomp's 1.6, which is listed below |
| 62 | Win: fielded both sides, 1.2 s grace, draw | match | `src/sim/battle_watch.rs:27-64` | `c3:10446-10457` | fielded flags and 1.2 s grace agree |
| 63 | Outcome bands decisive/pyrrhic | match | `src/sim/battle_watch.rs:70-79`, `src/ui/result_state.rs:198-215` | `c3` `jt()` ratio bands | the card's sub line is `"<band> in <time>"` |
| 64 | Result banner wording | match | `src/ui/result_copy.rs:10-30` | `1b` `_={left:"Red team wins!",…}` | ported verbatim |
| 65 | Result report card + highlight tiles | match | `src/ui/result_card.rs`, `result_highlights.rs`, `result_highlight_{kills,series,moment,falls,select,view}.rs` | `1b` `report-card`/`report-chart`/`report-units`, `c3:8993-9398`, `c3:14298-14322` | all 15 tile kinds (Deadliest … Wipeout) computed from the real kill ring and drawn as a tile row; killer identity is brush + spawn id because the ring stores no unit index |
| 66 | Result-in animation (0.35 s, cubic(.3,1.6,.6,1), scale .6) | match | `src/ui/result.rs:137-152` | `1b` `@keyframes result-in` | duration, curve, start scale |
| 67 | Speed controls | match | none | bundle has none | both are pause-only |
| 68 | Step-one-tick while paused (Period) | match | `src/run_keys.rs:59-65`, `run.rs:58-62` | `1b` `"Period"===t.code&&e.paused&&e.stepOnce()`, `c3:10398`, `c3:8749` | exactly one fixed tick, nothing banked; `period_steps_one_tick_only_while_paused` |
| 69 | Digit 1–9 slot pick / Backquote debug stats | match | `src/editor/keys.rs:25-31`, `run_keys.rs:66-71`, `ui/stats.rs` | `1b` `Digit[1-9]`→`selectSlot`, `Backquote`→`toggleStats` | nth chip of the open tab; stats prints the three lines this port can measure |
| 70 | Mute persisted | match | `src/prefs.rs:32-77`, `app.rs:141-175` | `c3:7780`, `c3:7880`, `c3:7985` | same key `battle-draw:muted` and `"1"`/`"0"` value; the medium is app `prefs.json`, not `localStorage` |
| 71 | Save/load drawing | match | none: `src/editor/library.rs` and the picker were removed | bundle: memory + `localStorage` mute only (`REPORT.md` §1) | both have no save/load now |
| 72 | Undo/redo strokes | invented | `src/editor/history.rs`, `keys.rs:44-53` | zero `undo`/`ctrlKey`/`metaKey` in `c3` | app-side only; the user explicitly kept it |
| 73 | Freehand draw / right-drag erase / wheel res/metres / C clear / Tab cycle | match | `src/editor/pointer.rs`, `keys.rs:19-56`, `mod.rs` | `1b` hint + `c3:6959-6969` | bindings agree |
| 74 | Erase as a field sweep | match | `src/run_keys.rs:138-160`, `src/editor/sweep.rs:37-90` | `c3:6959-6969` `eraseCircle`, `c3:9663-9681` | the drag walks circles; each cuts the ink and frees every live unit whose centre is inside, and cohorts are recounted; held-only, since a started round's units have left the drawing |
| 75 | Brush cursor ring, red dashed while erasing | match | `src/editor/cursor.rs`, `theme.rs:59-61` | `1b` `#brush`, `.erasing` `#d04a3a` | ring diameter = brush, dashed erase |
| 76 | Start pill style (red, 2.5 ink, 999 radius, Luckiest Guy 24) | match | `src/battle/chrome.rs:20-69` | `1b` `#start`, `.big-button` | fill/ink/border/lift/type match the capture |
| 77 | Fonts and theme | match | `src/ui/theme.rs:63-88`, `src/ui/theme/palette.rs` | `1b` Luckiest Guy + Roboto, `#fff` canvas | Luckiest Guy and Roboto Regular/Medium/Bold are bundled and registered first in their families, and the palette asserts the reference bytes; the remaining layout deltas are measured in `research/VISUAL-PARITY.md` |
| 78 | Determinism + 5000×600 bench | match | `src/sim/battle_tests_sim.rs` `determinism_1000`, `bench_5000` | `REPORT.md` targets | 1000-tick determinism holds; bench under budget (read, not run, in this pass) |
| 79 | Audio mixer (20 voices, priority eviction, gates, demand thinning, attenuation, pan, 8500 Hz lowpass, compressor, mute) | differs | `src/audio/mixer.rs:103-114`, `mixer/{mix,pan,play}.rs`, `master.rs:38-176`, `gates.rs:41-109`, `route.rs:135-172`, `events.rs:96-114` | `c3:7905-7923`, `c3:8150-8548`, `c3:7452-7698`, `c3:8201-8242` | pool policy, equal-power pan, lowpass, attenuation, the 20 dB-knee compressor, mute, the seeded per-event draw, the per-second budget and the 8-per-frame cap with its `always`/`burst` exemptions are ported; still missing: voices are started in route order instead of rank order (`c3:8164-8177`, `:8214`), demand is the live voice count instead of the smoothed request count (`c3:8198-8199`), and the per-name budgets/flags collapse onto presets (see the Closable list) |
| 80 | Audio sound set | differs | `src/audio/presets.rs`, `synth.rs`, `catalog.rs` | `c3:7205-7356` sample bank | 24 synthesised preset rows with 4 takes stand in for 109 named sample-bank sounds; each preset is one group of names carrying only its representative's volume/max/priority/jitter, so e.g. WaterShock layers use `spell`'s row instead of `lightning-water`'s; the original mp3s are not shipped and this repo bundles no original assets |
| 81 | Kill ring 50 000 | match | `src/sim/kill_log.rs:16-24`, `136-167` | `c3:14307` | FIFO ring, oldest overwritten, allocation deferred to the first record |
| 82 | Layer geometry cache | match | `src/visuals/store.rs:19-25`, `97-169`, `src/visuals/tests/layers_walk.rs:69-92`, `src/visuals/tests/layers_budget.rs:74-132` | renderer detail (`c3:22209` header: precompiled per-shape programs) | parsed once behind a `OnceLock`, every lookup a static slice, zero allocation per draw after it; the per-frame cost is the Shape op list, measured under the 16.7 ms budget for 5000 units |
| 83 | Hill sprite (mound with size, top hole, cap, grains, entrances turned by wander, charred when burning) | match | `src/visuals/hill.rs:91-184`, `hill_mound.rs`, `hill_shade.rs` | `m527:468-478` (`K`), `c3:22213` `antHillBean`, `c3:26339` | height `0.1 + 0.72*s` with `s = aimX/3`, spread 0.62, `PI/2 + wander`; approximations: vector fills with hard AA edges, a capped grain budget, and the wander angle from a per-index hash rather than the shared rng stream (so a cosmetic roll cannot shift the battle's rng) |
| 84 | Skeleton rib cage over a raised body | differs | `src/visuals/skeleton.rs:1-45`, `draw.rs:95-158`, `tools/geom/skeleton.ts:1-160`, `src/visuals/tests/skeleton.rs` | `c3:22213` `SKELETON_*` block, `c3:18439` `u.skeleton[f]=1`, `c3:26286` `v_shape` bit 262144 | the sim raises a skeleton and publishes the bit, and the renderer draws the shader's two regions: the body with the rib gaps as even-odd holes and the 0.05 ink band beside each. The documented limit is real: the shader erases what is under the gap (`acc *= 1.0 - hole`) and `rune::Shape` has no erase op, so a gap shows what is under the body. The eye is still the milky risen one, not a socket with a pinprick |
| 85 | Slime leap (takeoff, arc, landing and Hop) | differs | `src/sim/slime.rs:93-192`, `step_move.rs:15-22`, `snapshot_motion.rs:46-49` | `c3:18747-18924`, `c3:24300-24305`, `c3:24102-24108`, `c3:26043` | the leap is exact: takeoff hold `R(0.85+0.15L)/O`, O 0.32, lift `4·0.9·r·n(1-n)`, rest `(0.38+0.35r)(0.6+0.4L)`, and Hop at `radius/def radius` on landing. The drawn arc is not: `SnapMotion::hop_lift` is published but no renderer reads it, and the airborne squash (`gt *= 1 - 0.12 sin(πe)`) is absent |
| 86 | Pond electric shock (Frog) | missing | none: no Frog prop, and no water-shock chain in `src/sim` | `c3:19497-19561` | the bundle's Frog tongue shocks every wet body in its pond (stun `0.6*h`, 22·max(0.35, 1-d/320) damage, Spark puffs, bolts) and emits WaterShock with `h = min(40, max(6, round(pond cells/24)))`; the WaterShock audio arm therefore has no emitter here |
| 87 | Giant stomp (frontal AoE) | missing | none: the Giant only melees (`attack.rs:32-124`) | `c3:21350-21506` | the bundle's Giant stomp hits within `0.6·radius` for 55 (90 on a hill), adds a 27.2-radius blast and a 120 push, one 1.6 Dust puff and Trample 1.6 (`:21474-21506`); our Trample 1.6 sits on the Boar/Cavalry toss instead |

## Wave claims, re-verified

Each claim from the newest wave, scored against the tree at `2d64eec`. "partial" means part of the claim is in the code and the rest is not.

| Claim | Verdict | Evidence |
|---|---|---|
| One global WaterField with a shared shore distance | match | the world owns one field (`src/sim/world.rs:20-26`, `world_lattices.rs:37-45`, built at `battle_setup.rs:33-38`) and each water row is a window onto it (`terrain_mask_field_query.rs:79-102`); two overlapping dabs share one grid, test `terrain_mask_field_tests.rs:27-66`; bundle `c3:11982-12130` |
| Deep-channel band mix | match | `key_of` reads the softened deep channel (`src/battle/terrain_cells.rs:136-140`) and `draw_depth` mixes band→deep by it (`terrain_water.rs:91-110`); bundle `mix(band, deep, m.g)` at `c3:22220`. 16 bands quantise a continuous channel |
| Ripple field at construction, with wake splats | partial | attached at setup (`battle_setup.rs:38`), stepped on the battle clock (`battle.rs:123-126`), and the unit wake is the bundle's `max(3, 0.6r)` / `-min(0.12, 0.0012·speed)` at speed 12 (`terrain_hazards.rs:125-136` vs `c3:28038-28048`). Splash-puff and bolt splats are absent (`c3:28020-28035`), and the shader's two-band crest draw is approximated by ±0.1 iso-lines (`src/battle/terrain_contour.rs:14-75`) |
| Per-cell ice hp with local cracks | partial | `IceField::harm` is the bundle's per-cell `harm` (`src/sim/terrain_ice_field.rs:73-111`, `c3:1348-1376`), with hp per cell; but the renderer is handed the footprint mean (`terrain_ice_field.rs:155-167`, `IceSheet` at `src/sim/terrain_ice.rs:33-38`) and the net shows by that one level (`src/battle/terrain_ice.rs:91-97`) where the shader reads `t.g` per texel (`c3:22224`) |
| Deep-mask lake tint | partial | `IceField::under` computes the per-cell blue underlay (`terrain_ice_field.rs:171-181`, `c3:24706-24710`), but `SnapTerrain.water` is `None` on an ice row (`snapshot_rebuild.rs:104-107`), so `lake_tint` (`src/battle/terrain_ice.rs:108-133`) runs only from a hand-built test row (`terrain_ice_tests.rs:84-123`); live ice draws the boolean inset (`terrain_ice.rs:47-60`) |
| Skeleton cage as even-odd holes, documented limit | partial | the cage and its ink band are the shader's two regions (`tools/geom/skeleton.ts:97-160`, `src/visuals/draw.rs:95-158`); the erase (`acc *= 1.0 - hole`, `c3:22213`) is the documented limit, and the skeletal eye is not yet a socket with a pinprick (`draw.rs:138-146`) |
| WaterShock 3-8 layers, documented deviation | partial | the Park–Miller stream, gain `0.6+0.4r`, rate `0.85+0.35r` and delay `0.35r` after the first are exact (`src/audio/route/shock.rs:41-57`, `c3:7467-7482`); the count comes from the ring draw, not `n` (`shock.rs:44-46`), each layer uses the Spell preset's row instead of `lightning-water`'s (`presets.rs:159-169` vs `c3:7239-7243`), and no sim path emits WaterShock (row 86) |
| Slime leap with hop on landing | partial | takeoff, held velocity, airtime, lift and the landing Hop are exact (`src/sim/slime.rs:93-192`, `c3:18747-18924`); the published `hop_lift` is never read, so the drawn arc and squash (`c3:24102-24108`, `:26043`) are absent (row 85) |
| Audio per-sound budgets | partial | the mechanism is the bundle's (`src/audio/gates.rs:41-109`, `c3:8198-8237`), but only splash's 6/s is wired, pooled on the Splash preset (`presets.rs:149-152`), against eight budgets on eight names (`c3:7225-7280`) |
| Per-layer gain/rate/delay | match | `Layer` carries all three and the mixer applies them (`src/audio/route/layer.rs:10-63`, `mixer/play.rs:98-142`, `c3:7422-7438`, `c3:8531-8550`); WaterShock's draw sequence is exact |
| Undead overlays | partial | Boar/Rat/Alligator/Cheetah ribs, Giant rot + risen arm and bean rot are exact and draw only risen (`tools/geom/undead.ts:38-120`, `src/visuals/draw.rs:112-115`, `c3:22213`); the Frog's rot has no Frog to draw on, and the naked mix has no published flag |
| Anisotropic gut | match | `[1 + 0.5j, 1 - j]` about the gut's middle plus a `(-0.06 sway, 0.05 j)` shift is the shader's ellipse (`src/visuals/motion.rs:152-161`, `c3:22213`) |
| Combat details from the last audit | partial | fixed: landing wet test (`toss.rs:99-117`), teleport puffs + Teleport (`necromancer_seek.rs:70-100`), Raise (`necromancer.rs:91-101`), spill radius (`hill_death.rs:19-26`, `76-79`), foe arming radius (`colony_forage.rs:158-177`). Wrong or short: Flamethrower Flame is now 3 where the bundle has 1 (`attack_fire.rs:45-47`, `102-107` vs `c3:4868`); Trample 1.6 is the Giant stomp's size on the Boar/Cavalry trample (`attack.rs:80-99` vs `c3:333`, `:21505`); the corpse bank still fires on the first hauler (`colony_carry.rs:41-50` vs `c3:4621`); the 30 px adjacency arm is not tested (`c3:14821-14825`) |

## Kept divergences (user decisions)

Two divergences are deliberate and were kept by the user. They are listed so a later lane does not "fix" them:

- **Undo/redo** (row 72, invented): app-side history the reference never had. Kept by the user.
- **Reduced fear amplitude** (row 9): `fear::SCALE = 0.3` on every splat and every per-unit fear weight, so a pile of bodies moves morale without routing an army. The half-lives and the extracted weights are untouched. Kept by the user.

One earlier invention was not kept and is gone: **spawn dust** (row 49). `spawnUnit` (`c3:6895-6942`) emits no puff, and `src/battle/effects/spawn.rs` no longer emits one either.

## Invented behaviour and who asked for it

| Behaviour | Row | Who asked | State |
|---|---|---|---|
| Undo/redo strokes | 72 | the user, who kept it | present |
| Reduced fear amplitude | 9 | the user, who kept it | present (a scaled port, so the row is `differs`, not `invented`) |
| Wobble drift on the water shore | 56 | the port, not the bundle | present (`WOBBLE_DRIFT`, `src/battle/terrain_water.rs:29-43`); the shader's wobble has no time term |

## Closable from the bundle

The bundle names the value or symbol and our code has not used it yet. Each names the file it would touch.

- **Water taint**: `taintAt` / `spreadTaint` / `taintedAt` (`c3:12140-12190`) and the shader's `t.b` murk (`c3:22220`). `WaterField` keeps no taint grid (`src/sim/terrain_mask_field.rs`) and `WaterCells` no taint channel (`src/sim/terrain_mask.rs:42-66`).
- **`depthAt`'s ice gate**: `depthAt` returns 0 over a live ice cell (`c3:12002-12010`). Our `WaterField::depth_at` ignores `IceField` (`src/sim/terrain_mask_field_query.rs:37-45`), so a body on frozen water still wades and still drags a wake.
- **Per-cell ice crack to the renderer**: the green is `(0.8-hp)/0.8 + (hp<1 ? 0.05 : 0)` per cell (`c3:24712-24719`). `IceField::crack_at` exists (`src/sim/terrain_ice_field.rs:148-150`) but `IceSheet::crack` is the footprint mean (`:155-167`) and the net uses that one value (`src/battle/terrain_ice.rs:91-97`).
- **Per-cell ice underlay**: the blue is the softened `level >= d` under each ice cell (`c3:24706-24710`). `IceField::under` exists (`src/sim/terrain_ice_field.rs:171-181`) and is unused; `SnapTerrain.water` is `None` for ice rows (`src/sim/snapshot_rebuild.rs:104-107`).
- **Splash and bolt ripple splats**: `n.splat` for bolts (`c3:28020-28026`) and splash puffs (`c3:28031-28035`). We splat only unit wakes (`src/sim/terrain_hazards.rs:125-136`).
- **WaterShock count from the magnitude**: `min(8, 3 + floor(n/8))` (`c3:7468`). Ours draws 3..=8 from the ring (`src/audio/route/shock.rs:43-46`).
- **`lightning-water`'s own row**: 0.2 / max 12 / priority 7 / jitter 0.15, `burst` (`c3:7239-7243`). WaterShock layers use the Spell preset's row 0.3 / max 1 / priority 5 (`src/audio/presets.rs:159-169`, `src/audio/route/shock.rs:48`).
- **The other seven per-sound budgets**: steam 3, slime-hop 9, slime-split 6, giant-hit 1, cough 4, gator-hiss 0.3, piranha-bite 2 (`c3:7225-7280`). Only splash 6 is wired, pooled on the Splash preset (`src/audio/presets.rs:149-152`).
- **Name-level `burst` / `always`**: only `lightning-water` is `burst` and only the two Roman charges are `always` (`c3:7239-7251`). Our flags sit on the Spell and Charge presets (`src/audio/presets.rs:161-176`), so raise/teleport get burst and gator-hiss gets always.
- **Rank-sorted starts**: `rank = 10*priority + min(9, size*gain*3)`, sorted down before the pool (`c3:8164-8177`, `:8214`). Our mixer starts layers in route order (`src/audio/mixer/play.rs:64-66`).
- **Smoothed demand**: `demand = demand·exp(-dt) + audible`, feeding `r = clamp((demand-8)/22)` (`c3:8150`, `:8198-8199`). Ours uses the live voice count (`src/audio/mixer/play.rs:52-56`).
- **Slime hop lift and squash**: `this.lift = nt(...)` and `gt *= 1 - 0.12 sin(πe)`, applied at `c3:26043`. `SnapMotion::hop_lift` is published (`src/sim/snapshot_rebuild.rs:81`) but never read: `Motion` has no lift and `src/battle/field.rs:85-111` drops it.
- **Flamethrower Flame size**: 1 beside its projectile (`c3:4868`). Ours emits 3 for both flame brushes (`src/sim/attack_fire.rs:45-47`, `:102-107`).
- **Boar/Cavalry Trample size**: the speed fraction `j` (`c3:331-333`), 3 (`:1695`) and 2.5 (`:1738`). Ours passes the Giant stomp's 1.6 (`src/sim/attack.rs:80-99`).
- **The Giant's stomp**: 55 damage, 27.2 blast, 120 push, a 1.6 Dust puff and Trample 1.6 (`c3:21474-21506`). No port code uses any of it; row 87.
- **Landing sound**: Splash / Land / Flop at `min(2, e/vt)·(radius/v.b)` (`c3:11362-11374`). Our landing emits the puff only (`src/sim/toss.rs:99-117`); `Sfx` has none of the three.
- **Skeleton eye socket**: a dark socket with a pinprick of `NECRO_EYE` (`c3:22213`). Ours draws the milky risen eye (`src/visuals/draw.rs:138-146`).
- **The water mask's edge offset**: `t.r += 0.1` before the half-way cut (`c3:22220`). Our outline cuts at 0.5 of the raw wet channel (`src/battle/terrain_cells.rs:83-104`).

## Blocked on unpublished state

Behaviour that needs a field the snapshot does not publish. `Snapshot`/`SnapUnit`/`SnapMotion` carry the animation channels listed in `src/sim/snapshot_motion.rs`; these fields are not among them.

| Field | What it blocks | Where the reference reads it |
|---|---|---|
| `v_pose.w` (signature move) | a Cheetah's sprint/crouch/leap, a Giant's club swing | `c3:22213` (`sprint = clamp(pose.w)`, `crouch = max(-pose.w)`, `leaping = pose.w > 1`) |
| `v_more.y` | an Ape's arm smash and its elbow bend `APE_ELBOW * (1 - up)` | `c3:22213` `apeBean` (`float up`, `float a = more.y`) |
| `v_more.z` | a Giant's stomp lift (3..4), its hoist and throw (0..2) | `c3:22213` `giantBean` (`stompT = more.z - 3`, `lift = more.z`) |
| `v_more.w` | a Sniper's bolt, a Roman's shield drum, a Knight's lance thrust, a Cheetah's pant, a Giant's burning club, a Horse's run phase | `c3:22213` (`bolt = sin(PI * clamp(more.w))`, `pant = more.w`, the club's `more.w`) |
| `v_spring.y` | lying dead: the body drop and folded legs of a Boar, Cheetah, Ape, Giant | `c3:22213` (`lying = v_spring.y`, `BOAR_LIE_DROP`, `CHEETAH_LIE_DROP`, `APE_LIE_DROP`) |
| `v_spring.z` | the waterline drawn across a standing unit, and the ripple where it meets it | `c3:22213` (`waterG = v_spring.z / v_radius`, the in-water block) |
| `v_spring.w` | a unit's swimming pose | `c3:22213` (`swimming = v_spring.w`) |
| the naked / hatless bit | a Boar's or Cheetah's burnt-fur skin mix `mix(NAKED_SKIN, base, undead ? 0.45 : 0)`; `Motion.naked` is hard false | `c3:22213` `boarBean`/`cheetahBean`, `v_shape & 64` |

Two more are blocked on a primitive or an asset, not a field:

- **The skeleton's see-through gaps**: `rune::Shape` has no erase or mask op, so the shader's `acc *= 1.0 - hole` (`c3:22213`) cannot be drawn; the cage is the same region as even-odd holes and the difference is documented in `src/visuals/skeleton.rs:1-8`.
- **A Frog brush**: the reference's Frog is a prop (`faction: Props`, `unpaintable`, `c3:19575-19610`), and this port has none. That blocks the Frog's rot overlay (row 35) and the pond-shock emitter (row 86).

## Inherently absent

- **Audio sound set** (row 80): the reference plays 109 named sounds from a bank of 255 mp3s fetched at runtime (`c3:7205-7356`, `c3:7927-7958`). The files are the original author's assets, this repo ships no original assets, and the index exposes only file names, so even the durations are unavailable without the bytes. The 24 synthesised preset rows are the honest reconstruction; timbre is the residual.

## Top remaining visible gaps

1. **Water and ice shading are still approximate** (rows 56-57): the water draws per footprint instead of once, the taint layer is absent, ice shows one crack level per sheet, and the lake underlay never reaches a live ice row.
2. **Risen bodies are only partly undead** (rows 35, 84): the cage draws with holes but cannot erase what is under it (no mask path), the eye is not yet a socket with a pinprick, the Frog's overlays are unreachable (no Frog brush), and the naked mix has no published flag.
3. **Beast joint motion stops at the base pose** (row 36): the Cheetah's crouch, the Ape's arm smash and the Giant's stomp are correct formulas nobody can reach.
4. **The audio table is coarser than the reference** (rows 79-80): one spec per preset group instead of per name, one sample per group, and no rank order.
5. **Two bundle behaviours have no port at all**: the Frog's pond shock (row 86, with the WaterShock emitter) and the Giant's stomp (row 87).

## Could not judge

- Whether the bundle pre-mixes a team tint into a unit's `look.color`; it passes `look.color` (`c3:15788`) and no team-mix path was located, so rows 42 and 46 are scored on the per-unit colour alone.
- Whether the bundle animates puffs while paused; pause handling for the effects pass was not traced.
- Exact spawn density beyond the area/spacing rule; the reconstructed `brushSpacing` values are used.
- Audio timbre: the reference's sample files are not shipped, so the SFX are reconstructions of the extracted volume/priority/rate numbers only.
- Whether the regenerated geometry changed any default silhouette: the SDF test was read, not run, and this pass builds nothing.
- The two benches (`effects_bench`, `field_bench`) and every test-cited row: this pass read their code, and did not build or run them.

## Verdict

Of 87 scored behaviours, 73 match, 11 differ, 2 are missing and 1 is invented, and beyond the unshippable sample bank and the unpublished shader channels the only hard blocker is that `rune::Shape` has no erase or mask op for the skeleton's see-through gaps; every other residual is a named closable detail or a missing behaviour whose reference is already located (the Frog's pond shock, the Giant's stomp).
