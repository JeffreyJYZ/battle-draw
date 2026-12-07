# Battle Draw - feature parity audit

Reference: `research/assets/c3e6031.pretty.js` (game), `research/assets/1ba73cf.js` (page/CSS),
`research/assets/module527.txt` (the ant colony module), `research/data/*`. Ours: `src/`.

This closing pass re-read every row in the code and the bundle on 2026-12-08, in the working tree
on `feat/audio-and-undead` (head `e0926ac`), after the terrain-channel, hill-consequence, undead and
audio waves. Rows 17-23, 34-40, 49, 56-57 and 79-80 and the last-wave claims section were re-derived
from the current files; the rest were checked against the same tree, since only the files named by
those waves changed after the previous pass. It is a read-only audit: nothing was built or run, so
every test claim below is a reading of the test's code, not a green run.

Status key: **match** = behaviour agrees with the bundle; **differs** = present but the behaviour
diverges; **missing** = absent; **invented** = present here with no bundle counterpart.

Bundle paths are relative to `research/assets/`; `c3` = `c3e6031.pretty.js`, `1b` = `1ba73cf.js`,
`m527` = `module527.txt`.

## Status counts

| Status | Count |
|---|---|
| match | 74 |
| differs | 8 |
| missing | 1 |
| invented | 1 |

84 rows.

## Feature parity

| # | Behaviour | Status | Ours | Bundle | Delta |
|---|---|---|---|---|---|
| 1 | 29-brush catalogue (8/8/6/7) | match | `src/data.rs:5-242` | `c3:10500-10754`, `research/data/unit_*.js` | names, categories, counts agree |
| 2 | Per-unit base stats from the data table | match | `assets/data/unit-stats.json` → `src/sim/defs.rs`, `defs_table.rs` | `c3:1470-15934` def objects | hp/speed/mass/radius read straight through |
| 3 | Per-def projectile block (speed, damage, spread, magazine, reload, penetration, tracer, aim gate) | match | `src/sim/projectile_def.rs:1-193`, `attack_fire.rs:21-100` | `c3:11437-11495`, `c3:12333-12349`, `c3:12939-12958` | every key is optional and a missing one falls to a documented constant (the Archer's arrow uses `distance/(0.45+distance/520)`); no invented stat |
| 4 | Projectile hit resolution and causes (penetration, shield density, blast, owner credit) | match | `src/sim/projectile_step.rs:37-167`, `projectile_hit.rs:9-57` | `c3:3542-3543`, `c3:3565-3920`, `c3:6322-6389` | body hit is Blow, burst is Blast; penetration spends `(pen-density)/pen`; a grenade from a dead owner credits nobody |
| 5 | Shield arc block | match | `src/sim/damage.rs:49-65` | `c3:11028-11040` | dot-vs-facing arc test identical |
| 6 | Plague carrier, 4 s onset, 0.7 damage mult | match | `src/sim/plague.rs:20-160`, `damage.rs:102-109` | `c3:10990`, `c3:12488-12530` | onset, penalty and burn-clears-plague agree |
| 7 | Morale formula, break/rally, per-unit table | match | `src/sim/morale.rs:36-75`, `morale_table.rs` | `c3:6105-6144` | baseline/odds/wound/breakAt/rallyAt match |
| 8 | Cohort casualty ratio feeding morale | match | `src/sim/world.rs`, `step.rs:69` | `c3:2867`, `c3:6107` | one cohort per team, `1 - size/joined` |
| 9 | Fear field and noise layer sampled into morale and the Boar alert | differs | `src/sim/fear.rs:27-174`, `step.rs:70-85`, `step.rs:121-129` | `c3:6092-6114`, `c3:13039-13125`, `c3:22582` | field, splats, decay, bilinear sample and noise→Alert are ported; amplitude is scaled 0.3 (kept by the user), the zero floor is 1e-3 not 1e-4, and 27 faction layers collapse to 2 teams |
| 10 | AI: sight/alert sight/reaction/hunt/standoff | match | `src/sim/ai.rs:34-107` | `c3:6044`, `c3:6155-6200` | per-def fields consumed |
| 11 | Flock separation/cohesion steering | match | `src/sim/flock.rs:25-135`, `step_move.rs` | `c3:16902-16941` | same-cohort, per-state weights |
| 12 | Per-unit water pace | match | `src/sim/terrain_hazards.rs:25-31`, `defs.rs` waterPace | `c3:12127-12142` | declares-pace-first, size fallback agree |
| 13 | Per-unit water armour | match | `src/sim/damage.rs:110-115` | `c3:11000` | only a declared value applies (Alligator 0.5) |
| 14 | Colony loop: hatch, food→eggs, soldier share, caps | match | `src/sim/colony_hatch.rs:19-49`, `colony_consts.rs` | `c3:4579-4589`, `m527:262-355` | 1.5 food per egg, 3 s hatch, 0.2 soldier share from 16 indoors |
| 15 | Colony only where an ant hill was drawn | match | `src/sim/colony_hill.rs`, `colony_seed.rs:54` | `m527:127-153`, `c3:4488-4509` | a colony exists per cluster of drawn ants, its hill on the first ant |
| 16 | Ant hill as a real prop unit (stats, no brain, shootable, burnable) | match | `src/sim/hill.rs:55-100`, `defs_table.rs:43-52` | `m527:407-467`, `c3:4501-4509`, `c3:6740`, `c3:3871` | radius 7, hp 150, mass 1e3, flammability 0.35, burnTime 8, prop/unpaintable; AI skips it (`combat.rs:20`) |
| 17 | Hill death releases the colony | differs | `src/sim/hill_death.rs:29-113` | `c3:4520-4562`, `m527:455-466` | the reserve spills as live ants, soldiers first, radial velocity 80, and four 0.9 Dust puffs are added; the spill radius is the hill body radius, where the bundle spreads on `Yt.n(size) = (7 + 5*size)·scale` (`m527:402-404`, read at `c3:4531`) |
| 18 | Corpse feeding banks `3*mass` (burning half) | match | `src/sim/colony_carry.rs:78-100`, `colony_hatch.rs:64-67` | `c3:4419-4428`, `m527:12-14`, `m527:74` | the first hauler banks `Yt.g = 3` × mass × (burning ? 0.5 : 1) and marks the body eaten; the bundle also caps haulers at `min(8, ceil(2*sqrt(mass)))` (`c3:4414-4418`), not ported (see Closable) |
| 19 | Corpse feeding side effects (plague, ignition) | match | `src/sim/colony_carry.rs:83-100` | `c3:4426-4427` | a burning corpse kindles the hauler for 4 s and a sick one sets `col.plague = 20`; both now written |
| 20 | Alarm pour (5 s window, 0.08 s burst) | match | `src/sim/colony_pour.rs:59-84`, `colony.rs:180-183` | `c3:4639-4659` | a single-tick hill loss over 0.5 hp arms 5 s; while open it pours `aimY` defenders every 0.08 s under the live cap |
| 21 | Alarm foe record and foe-directed defence | differs | `src/sim/hill.rs:97-108`, `:130-162`, `colony.rs:109-122` | `m527:445-452`, `c3:14810-14815`, `c3:14818-14830` | the foe is recorded from the attacker, dropped past 450 px and aimed at by defenders; the arming test is a 400 px hill proximity, where the bundle arms at `M + (settled ? hill radius : 40)` with `M = 110` (`m527:63`) |
| 22 | Necromancer role gate, corpse choice, hop, raise, shock | match | `src/sim/necromancer.rs:57-162`, `necromancer_raise.rs:18-145`, `necromancer_seek.rs:35-129` | `c3:18413-18536`, `c3:18596-18668` | 8 s/1.5 s role gate, nearest unclaimed corpse, 28 px hop on the caster's side once per 6 s, 1.2 s wind-up, 90 px raise, 240 px shock |
| 23 | Necromancer enemy-evade hop | match | `src/sim/necromancer.rs:100-115`, `necromancer_seek.rs:45-83` | `c3:18376-18395` | ten directions 260 px away, 120 px clearance, radius + 30 pad, shared 6 s hopStart; the teleport puffs and Teleport sound (`c3:18611-18630`) are not emitted |
| 24 | Height axis: z/vz, toss, gravity, land, fall damage | match | `src/sim/toss.rs:53-102`, `step.rs:30-43` | `c3:11267-11351`, `c3:17029-17034` | gravity 900, heavy shove, 8·v/400 agree |
| 25 | Airborne bodies excluded from ground hits | match | `src/sim/attack.rs:16-19`, `combat.rs:99-105`, `terrain_hazards.rs` | `c3:11322` `Et` guards | airborne skipped by melee, projectiles, terrain |
| 26 | Holding gate + red Start pill | match | `src/app.rs:81-107`, `battle/chrome.rs:46-69` | `c3:10410-10446` | team mode only (`b.started = !teams`, `app.rs:94`); test `a_normal_battle_ticks_on_the_first_frame_with_no_pill` |
| 27 | Fixed 60 Hz clock, dt cap, 4-tick catch-up | match | `src/sim/clock.rs:17-37` | `c3` loop `h.a` | 1/60, 0.25 cap, 4 max |
| 28 | Movement: accel/decel/turn/speed/mass | match | `src/sim/motion.rs:67-146` | `c3:17100-17175`, `c3:11327` | sqrt(mass) accel scaling |
| 29 | Team split by midline | match | `src/app_geometry.rs` `split_at_midline`, `app.rs:124` | `c3:9581`, `c3:9684` | centroid x vs mid |
| 30 | Normal and team battle modes | match | `src/sim/battle.rs` `Mode`, `battle_setup.rs:78-82` | `c3:10410` | toggle routed |
| 31 | Team midline + Red/Blue labels + paused pill | match | `src/battle/chrome.rs:71-129` | `1b` `#midline`, `#team-labels`, `#paused` | labels "Red team"/"Blue team" at 50 pt, paused 52/86 |
| 32 | 29 distinct SDF silhouettes | match | `assets/data/unit-geometry.json`, `src/visuals/store.rs:78-148` | `c3:22213` shader branches | 29 base contours with 29 distinct areas and comp keys; `every_brush_matches_its_reference_sdf` holds each within 1% |
| 33 | Pose silhouettes (jaw, prone, hang, agape, romanV) | match | `src/sim/pose.rs:74-94`, `snapshot_rebuild.rs:51`, `battle/field_unit_tests.rs:88` | `c3:22213` branch states | every pose resolves from sim state and reaches the renderer through `SnapUnit.pose`; it is a coarse id set over the shader's continuous `v_pose` |
| 34 | Beast eyes and undead eye variants | match | `assets/data/unit-geometry.json`, `src/visuals/draw.rs:43-61`, `150-158`, `motion.rs:33-51`, `giant_eye.rs` | `c3:22213` | every beast carries eye layers (Boar/Ape brow+pupil, Giant/Dragon disc+pupil, Gator iris); a risen body draws the milky eye, the Boar's small pupil and the Giant's 0.07 |
| 35 | Risen body extras (ribs, rot, risen arm, naked mix) | differs | `tools/geom/undead.ts`, `src/visuals/draw.rs:119-122`, `shade.rs:86-98` | `c3:22213` (`if (undead)` in `boarBean`/`ratBean`/`alligatorBean`/`cheetahBean`/`frogBean`/`giantBean`/`beanBody`) | Boar/Rat/Alligator/Cheetah ribs, a bean's rot, and a Giant's rot and risen arm are generated as overlays and drawn only for a risen unit; the rot is clipped at the widest ink (`OL_MAX`), so it never exceeds the inked body at any radius. The Frog's rot is transcribed but unreachable (no Frog brush in this port), and the naked mix never draws because no naked flag is published |
| 36 | Walking legs | match | `src/visuals/walk.rs:22-30`, `legs.rs:88-124`, `legs_joint.rs:39-130`, `draw.rs:33-41` | `c3:22213` `footStep` | the shader's continuous cycle is read at the unit's own phase for every brush, and a beast's leg is redrawn as a hip-to-ankle taper with a Cheetah knee and Ape elbow; approximations: the joint omits the crouch/gallop tuck (`pose.w`), limb widths come from the baked outline rather than the shader's taper radii, and the Ape arm elbow (`more.y`) is not drawn |
| 37 | Sway spring | match | `src/sim/sway.rs:32-97`, `visuals/motion.rs:19-121` | `c3:26178-26198`, `c3:25163-25168` | stiffness 90, damping 6, ±0.9 clamp, 8 sub-steps; the gait target is adapted to speed/walk speed because no gait table exists here |
| 38 | Giant chomp | match | `src/visuals/giant.rs:29-104` | `c3:22213` | gape, eating ramp, four bites from the raw meal, maw and teeth |
| 39 | Giant eye dart | match | `src/visuals/giant_eye.rs:56-114` | `c3:2299-2306`, `c3:2427-2433` | beat, snap, range, eating slide/shrink/disc growth, undead pupil |
| 40 | Ear flop and gut jiggle | match | `src/visuals/motion.rs:115-162` | `c3:22213` (`EAR_FLOP`, `GUT_JIGGLE`) | an ear gets the tip shift plus a turn about its base, and a gut shifts and scales anisotropically from `GUT_JIGGLE * sin(2φ - 0.6) * stride`: x by `1 + 0.5j`, y by `1 - j` |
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
| 52 | Terrain hazards: wall box, water, ice, mines, banana, barrel, tree solid | match | `src/sim/terrain_hazards.rs`, `blasts.rs` | `c3:11099`, `c3:18086-18143` | radii/falloff/blast agree |
| 53 | Tree as sniper perch (climb, hang, query) | match | `src/sim/stance_perch.rs`, `sim/pose.rs:90` | `c3:17806-17811` | a sniper or ape takes a live tree, climbs and hangs (pose 5) |
| 54 | Perch canopy cutaway | match | `src/battle/canopy_front.rs:27-94`, `src/battle/perch.rs:20-146` | `c3:22213` (`PERCH_HEIGHT`, `PERCH_LEAF_*`, `APE_HANG_LEAF`) | a front canopy pass fills even-odd with the climber's rows cut out and inks the scalloped edge; approximation: the pass runs after all units rather than y-sorted with them, and rows are sampled a px apart |
| 55 | Wall shading (face, top, courses, flagstones, cracks, chips) | match | `src/battle/terrain_wall.rs:60-194` | `c3:22228` `walls.frag` | face/top offsets, blocks 13, flags 18, cracks 11 and chips are drawn; approximations: one flat face colour instead of the foot-darkening ramp, Voronoi joints clipped by sampling |
| 56 | Water shading (depth ramp, shore, waves, crests) | differs | `src/battle/terrain_water.rs:62-177`, `terrain_cells.rs:131-136`, `src/sim/terrain_mask.rs:56-92` | `c3:22220` `water.frag`, `c3:12101-12130` `shelve` | the real per-cell level drives the ramp and the shore, waves and crests now drift on the battle clock; but the ramp is keyed to raw `level` in 16 bands instead of the shader's softened green `m.g`, each footprint builds its own field where the bundle has one global `WaterField`, and the plague taint and ripple layers are not drawn |
| 57 | Ice shading (frost, lake tint, sheen, cracks) | differs | `src/battle/terrain_ice.rs:35-94`, `src/sim/terrain_ice.rs:24-69` | `c3:22224` `ice.frag`, `c3:1276-1388`, `c3:24706-24723` | the Voronoi net is exact and each cell's hash roll gates its edges against the sheet's crack level; but the crack is one hp for the whole footprint (the bundle is per cell) and the lake tint is a boolean inset sheet, not the softened deep-water mask under it |
| 58 | Grenadier death-drop grenade (25 %, fuse, blast 125) | match | `src/sim/specials_apply.rs:133-163`, `battle.rs:147-149` | `c3:5092-5100`, `c3:4881-4892` | lob, fuse jitter and falloff agree |
| 59 | Zombie bite infects and raises | match | `src/sim/specials_apply.rs:31-70`, `attack.rs:28-34` | `c3:15320`, `c3:11049` | infection timers and raise agree |
| 60 | Slime split below half, 3 generations | match | `src/sim/specials_apply.rs` `split_slime`, `battle.rs:129` | `c3:18998-19030` | halving and generation cap |
| 61 | Boar/Cavalry toss + slow (+ Boar water heal) | match | `src/sim/attack.rs:35-77`, `specials_apply.rs` `water_heal` | `c3:22447-22459`, `c3:15574-15585` | tossUp/Speed, stun, slow, heal gate |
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
| 78 | Determinism + 5000×600 bench | match | `src/sim/battle_tests_sim.rs` `determinism_1000`, `bench_5000` | `REPORT.md` targets | 1000-tick determinism holds; bench under budget |
| 79 | Audio mixer (20 voices, priority eviction, gates, demand thinning, attenuation, pan, 8500 Hz lowpass, compressor, mute) | differs | `src/audio/mixer.rs:104-189`, `mixer/{mix,pan,play}.rs`, `master.rs:38-176`, `gates.rs:31-83`, `route.rs:25-128`, `events.rs:65-106` | `c3:7905-7923`, `c3:8150-8548`, `c3:7452-7698`, `c3:8201-8237` | pool policy, equal-power pan, lowpass, attenuation, the 20 dB-knee compressor, mute and the seeded per-event draw are ported, and one event now starts every named layer; the per-voice `perSecond` budget and the `burst`/`always` exemptions are not, each layer's own gain/rate/delay is dropped, and demand is read from live voices instead of the smoothed request count |
| 80 | Audio sound set | differs | `src/audio/presets.rs`, `synth.rs`, `catalog.rs` | `c3:7205-7356` sample bank | 24 synthesised preset rows with 4 takes stand in for 109 named sample-bank sounds; the original mp3s are not shipped and this repo bundles no original assets |
| 81 | Kill ring 50 000 | match | `src/sim/kill_log.rs:16-24`, `136-167` | `c3:14307` | FIFO ring, oldest overwritten, allocation deferred to the first record |
| 82 | Layer geometry cache | match | `src/visuals/store.rs:19-25`, `97-169`, `src/visuals/tests/layers_walk.rs:69-92`, `src/visuals/tests/layers_budget.rs:74-132` | renderer detail (`c3:22209` header: precompiled per-shape programs) | parsed once behind a `OnceLock`, every lookup a static slice, zero allocation per draw after it; the per-frame cost is the Shape op list, measured under the 16.7 ms budget for 5000 units |
| 83 | Hill sprite (mound with size, top hole, cap, grains, entrances turned by wander, charred when burning) | match | `src/visuals/hill.rs:91-184`, `hill_mound.rs`, `hill_shade.rs` | `m527:468-478` (`K`), `c3:22213` `antHillBean`, `c3:26339` | height `0.1 + 0.72*s` with `s = aimX/3`, spread 0.62, `PI/2 + wander`; approximations: vector fills with hard AA edges, a capped grain budget, and the wander angle from a per-index hash rather than the shared rng stream (so a cosmetic roll cannot shift the battle's rng) |
| 84 | Skeleton rib cage over a raised body | missing | none | `c3:22213` `SKELETON_*` block, `c3:18439` `u.skeleton[f]=1`, `c3:26286` `v_shape` bit 262144 | every raised body is a skeleton in the bundle: its eye sockets get a pinprick and a see-through rib cage is cut out of its kit; we draw the living brush with a milky eye. The sim must publish `SnapMotion.skeletal: bool` (the row parallel to `units`, beside `undead`), and the cage's erase needs a mask `rune::Shape` does not have |

## Last-wave claims, re-verified

Each claim from the recent waves, scored against the tree at `e0926ac`. "partial" means part of
the claim is in the code and the rest is not.

| Claim | Verdict | Evidence |
|---|---|---|
| Water depth ramp | partial | the real per-cell level drives the ramp (`terrain_water.rs:86-105`), but it is keyed to raw `level` in 16 bands rather than the shader's softened `m.g` (`c3:22220`) |
| Water surface drift | match | `time` reaches `shore`/`waves`/`crests` from `snap.motion[0].time` (`field.rs:25-28`, `terrain_layer.rs:35-50`) and the shader's `u_time` terms are reproduced (`terrain_water.rs:39-48`, `129-177`) |
| Per-cell ice cracks | partial | the Voronoi net is exact and per-cell rolled (`terrain_ice.rs:83-90`), but the crack level is one hp per footprint (`src/sim/terrain_ice.rs:41-47`) where the bundle keeps hp per cell (`c3:1276-1388`, `c3:24712-24719`) |
| Ice lake tint | partial | a lake flag draws an inset blue sheet (`terrain_ice.rs:47-60`); the bundle mixes by the softened deep-water mask under each cell (`c3:24708`, `ice.frag` `t.b`) |
| Layered audio voices | match | one event starts every named voice, up to four (`route.rs:25-128`, `mixer/play.rs:56-61`), tested in `audio/tests/route.rs:14-51` |
| Seeded gates | partial | the ring's routing stream is seeded from the battle seed (`events.rs:65-74`, `world.rs:77`) and the 8/frame + 0.1 s windows are ported (`gates.rs`); the `perSecond` budget and `burst`/`always` exemptions are not (`c3:8201-8237`) |
| Flame emission site | differs | the Dragon emits Flame at size 3 from its attack branch (`c3:1639`, `c3:1855`) and the Flamethrower size 1 beside its projectile (`c3:4868`); we emit size 1 for both beside the projectile (`attack_fire.rs:102-105`) |
| Hop emission site | differs | the Slime emits Hop when a leap lands (`c3:18760-18766`); we emit it on the footfall phase because the port has no leap state (`step_sound.rs:62-78`) |
| Cough emission site | match | past onset, 0.8 s wait, 0.22/s roll, person-only routing (`plague_cough.rs:18-32`, `c3:12510-12520`, `c3:7489-7490`) |
| Rib lenses | match | Boar/Rat/Alligator/Cheetah rib stripes are the exact band∩lens polygon (`tools/geom/ribs.ts`) and draw only when risen (`draw.rs:119-122`); a Giant's rot and its risen arm draw too, and the Frog's rot is transcribed but has no Frog brush to draw on |
| Rot clip | match | a risen body's rot is clipped to its inked body at the widest ink a unit can carry (`OL_MAX`, `tools/geom/ink.ts`), so it stays inside the runtime rim `OL_BASE · INKW` at every radius |
| Boar four legs | match | the bundle draws four tapered legs (`for k < 4`, `c3:22213`) and the test reads four six-point legs back, each hip fixed across the cycle (`src/visuals/tests/legs.rs:128-174`) |
| Cheetah knee | partial | the knee is drawn at the limb's middle offset `fore ? -0.08 : 0.12` (`legs_joint.rs:44-52`); the crouch drop and gallop tuck need `pose.w` (`c3:22213` `sprint`/`crouch`/`tuck`) and cannot be drawn |
| Ape elbow | partial | the leg's `apeLimbD(..., 0.12, ...)` bend is drawn (`legs_joint.rs:53-60`); the arm's `APE_ELBOW` bend rides `more.y`, which is not published |
| Stomp curve | partial | `giant_stomp_raise` is the shader's `raised` curve exactly (`legs_joint.rs:65-84`, tested at `tests/legs.rs:97-111`), but nothing publishes `more.z` 3..4, so no draw reaches it |
| Effect dust on landing and trample | match | landing emits Dust/Splash at the extracted sizes (`toss.rs:99-105`, `c3:11376-11391`) and trample one Dust 1.6 ahead of the body (`attack.rs:95-97`, `c3:21502`); the landing wet test is any water footprint, not `depthAt >= d && !frozenAt` |
| Hill death spill and foe | partial | the spill, the four dust puffs and the foe record/aim are in (`hill_death.rs:61-113`, `hill.rs:97-108`, `:130-162`, `battle_tests_hill_death.rs`, `battle_tests_foe.rs`); the spill radius and the 400 px arming radius differ from the bundle |
| Plague corpse | match | a sick corpse sets `col.plague = 20` and a burning one kindles the hauler (`colony_carry.rs:83-100`, `c3:4426-4427`, `battle_tests_plague_corpse.rs`) |
| Evade hop | match | ten directions, 260 px, 120 px clear, pad 30, shared hopStart (`necromancer_seek.rs:45-83`, `c3:18376-18395`); the teleport puffs and sound are missing |
| Effects bench | match | `effects_bench` measures the update and the full presentation at 5000 units and asserts 250 µs / 10 ms (`battle/effects/bench.rs:20-100`); not run in this read-only pass |

## Kept divergences (user decisions)

Two divergences are deliberate and were kept by the user. They are listed so a later lane does
not "fix" them:

- **Undo/redo** (row 72, invented): app-side history the reference never had. Kept by the user.
- **Reduced fear amplitude** (row 9): `fear::SCALE = 0.3` on every splat and every per-unit fear
  weight, so a pile of bodies moves morale without routing an army. The half-lives and the
  extracted weights are untouched. Kept by the user.

One earlier invention was not kept and is gone: **spawn dust** (row 49). `spawnUnit`
(`c3:6895-6942`) emits no puff, and `src/battle/effects/spawn.rs` no longer emits one either.

## Invented behaviour and who asked for it

| Behaviour | Row | Who asked | State |
|---|---|---|---|
| Undo/redo strokes | 72 | the user, who kept it | present |
| Reduced fear amplitude | 9 | the user, who kept it | present (a scaled port, so the row is `differs`, not `invented`) |

No other invented behaviour remains in the scored rows.

## Closable from the bundle

The bundle names the value or symbol and our code has not used it yet. Each names the file it
would touch.

- **Water ramp mapping**: the shader mixes `band→deep` by `m.g`, the softened deep mask
  (`c3:22220`). `WaterCells.deep` is already published, but `key_of` reads raw `level_at`
  (`src/battle/terrain_cells.rs:131-136`, `src/battle/terrain_water.rs:86-105`).
- **One global water field**: the bundle has a single `WaterField` grid over the world
  (`c3:11965-12209`, `shelve` at `c3:12101-12130`); ours builds one grid per footprint, so two
  overlapping dabs do not share a shore distance (`src/sim/terrain_mask.rs:56-92`).
- **Water ripples**: `u_ripple` is a height field lit by its slope (`c3:24508-24512`, `c3:24790`,
  `c3:25387`); we draw crest arcs instead (`src/battle/terrain_water.rs:161-177`).
- **Ice lake tint**: the blue channel is the softened deep-water mask under the ice
  (`c3:24708`); ours is a boolean over an inset sheet (`src/sim/terrain_ice.rs:37-52`,
  `src/battle/terrain_ice.rs:47-60`). The water field it needs is already in the snapshot.
- **Ice crack per cell**: the green channel is `(0.8 - hp)/0.8 + (hp < 1 ? 0.05 : 0)` from a
  per-cell hp grid (`c3:1276-1388`, `c3:24712-24719`); we keep one hp per footprint
  (`src/sim/terrain_ice.rs:41-47`).
- **Risen Frog overlays**: the Frog's rot is transcribed in `UNDEAD_PAINTS` (`tools/geom/undead.ts`)
  but nothing draws it: the reference's Frog is an unpaintable prop (`faction: Props`) and this
  port has no Frog brush, so adding one is a new brush, not a paint.
- **Audio `perSecond` and `burst`/`always`**: the sound table carries them (`c3:7205-7356`, read
  at `c3:8201-8237`); `Spec` has only `max_window` (`src/audio/presets.rs:77-98`,
  `src/audio/mixer/play.rs:64-124`).
- **Per-layer gain, rate and delay**: `L()` returns voices that each carry their own
  (`c3:7452-7698`, e.g. trample `Math.min(1.4, 0.5 + 0.5n)` at `c3:7622-7632`); `Route` keeps only
  the preset list (`src/audio/route.rs:25-128`).
- **Dragon Flame**: the bundle emits `Flame` at size 3 from the Dragon's attack branch
  (`c3:1639`, `c3:1855`); the Flamethrower's is size 1 beside its projectile (`c3:4868`). We emit
  size 1 for both beside the projectile (`src/sim/attack_fire.rs:45-47`, `102-105`).
- **Trample sound size**: the bundle emits `Trample` at size 1.6 (`c3:21505`); we pass 1.0
  (`src/sim/attack.rs:88-94`).
- **Slime Hop trigger**: the bundle emits it when a leap lands (`c3:18760-18766`); we emit it on
  the footfall phase (`src/sim/step_sound.rs:62-78`).
- **Necromancer teleport puffs**: `I()` adds six puffs of size 0.7 at the landing
  (`c3:18611-18630`); `teleport` adds none (`src/sim/necromancer_seek.rs:70-83`).
- **Teleport and Raise sounds**: the bundle emits both (`c3:18611-18630` for the teleport,
  `c3:18551-18557` at the raise start); `Sfx` has neither variant (`src/audio/sfx.rs:8-44`).
- **Hill spill radius**: `Yt.n(size) = (7 + 5*size) · scale` (`m527:402-404`, read at
  `c3:4531`); we spill on the hill's own radius (`src/sim/hill_death.rs:61-97`).
- **Corpse hauler cap**: `ae` is `mass < 0.7 ? 1 : min(8, ceil(2*sqrt(mass)))` (`c3:4414-4418`);
  we allow one hauler per corpse (`src/sim/colony_carry.rs`, the claim scan in `colony_hatch.rs`).
- **Ant defence arming radius**: `M + (settled ? hill radius : 40)` with `M = 110`
  (`m527:63`, `c3:14818-14830`); ours is a 400 px hill proximity (`src/sim/colony_forage.rs:160-169`).
- **Landing wet test**: the bundle tests `depthAt >= d && !frozenAt` (`c3:11370-11391`); ours
  tests whether any water footprint contains the point (`src/sim/toss.rs:101-105`).
- **Skeleton rib cage**: every raise sets `u.skeleton[f] = 1` (`c3:18439`), the renderer packs it
  as `v_shape` bit 262144 (`c3:26286`) and the shader paints the see-through cage (`c3:22213`,
  `SKELETON_*`). The sim must publish it as `SnapMotion.skeletal: bool`, on the motion row beside
  `undead`; `SnapUnit`'s field set is frozen by exhaustive literals in `src/battle` and `src/ui`.
  The cage also erases what was painted under it (`acc *= 1.0 - hole`), which `rune::Shape`'s
  fill/stroke ops cannot express, so the renderer needs a mask path as well.

## Blocked on unpublished state

Behaviour that needs a field the snapshot does not publish. `Snapshot`/`SnapUnit`/`SnapMotion`
carry the animation channels listed in `src/sim/snapshot_motion.rs`; these fields are not among
them.

| Field | What it blocks | Where the reference reads it |
|---|---|---|
| `v_pose.w` (signature move) | a Cheetah's sprint/crouch/leap, a Giant's club swing | `c3:22213` (`sprint = clamp(pose.w)`, `crouch = max(-pose.w)`, `leaping = pose.w > 1`) |
| `v_more.y` | an Ape's arm smash and its elbow bend `APE_ELBOW * (1 - up)` | `c3:22213` `apeBean` (`float up`, `float a = more.y`) |
| `v_more.z` | a Giant's stomp lift (3..4), its hoist and throw (0..2) | `c3:22213` `giantBean` (`stompT = more.z - 3`, `lift = more.z`) |
| `v_more.w` | a Sniper's bolt, a Roman's shield drum, a Knight's lance thrust, a Cheetah's pant, a Giant's burning club, a Horse's run phase | `c3:22213` (`bolt = sin(PI * clamp(more.w))`, `pant = more.w`, the club's `more.w`) |
| `v_spring.y` | lying dead: the body drop and folded legs of a Boar, Cheetah, Ape, Giant | `c3:22213` (`lying = v_spring.y`, `BOAR_LIE_DROP`, `CHEETAH_LIE_DROP`, `APE_LIE_DROP`) |
| `v_spring.z` | the waterline drawn across a standing unit, and the ripple where it meets it | `c3:22213` (`waterG = v_spring.z / v_radius`, the in-water block) |
| `v_spring.w` | a unit's swimming pose | `c3:22213` (`swimming = v_spring.w`) |
| the naked / hatless bit | a Boar's or Cheetah's burnt-fur skin mix `mix(NAKED_SKIN, base, undead ? 0.45 : 0)`; `Motion.naked` is hard false | `c3:22213` `boarBean`/`cheetahBean` |
| `SnapMotion.skeletal` (the skeleton bit, `v_shape & 262144`) | a raised body's see-through rib cage and its socket eyes; it belongs on the motion row beside `undead`, never `SnapUnit` | `c3:26286` (packed from `u.skeleton[i]`), `c3:22213` (`SKELETON_*`), set at `c3:18439` |
| the water taint channel `t.b` | the plague's murk in water, its swirling edge | `c3:22220` `water.frag` (`t.b`), fed by `WaterField.taintAt` (`c3:12191+`) |

## Inherently absent

- **Audio sound set** (row 80): the reference plays 109 named sounds from a bank of 255 mp3s
  fetched at runtime (`c3:7205-7356`, `c3:7927-7958`). The files are the original author's
  assets, this repo ships no original assets, and the index exposes only file names, so even
  the durations are unavailable without the bytes. The 24 synthesised preset rows are the honest
  reconstruction; timbre is the residual.

## Top five remaining visible gaps

1. **Water and ice shading are still approximate** (rows 56-57): the ramp is keyed to the wrong
   channel, water is per-dab instead of one field, ice has one crack level per sheet, and the lake
   tint is a boolean inset.
2. **Risen bodies are only partly undead** (rows 35, 84): no skeleton cage (the sim publishes no
   skeleton bit and the cage needs an erasing draw), the Frog's overlays are unreachable (no Frog
   brush), and the naked mix has no published flag.
3. **Beast joint motion stops at the base pose** (row 36): the Cheetah's crouch, the Ape's arm
   smash and the Giant's stomp are correct formulas nobody can reach.
4. **The audio gate set is incomplete** (row 79): no `perSecond` budget, no `burst`/`always`
   exemption, and layers share one gain/rate instead of each carrying its own.
5. **A dying hill spills on the wrong radius and the colony arms defence too widely** (rows 17,
   21): `Yt.n(size)` and `M + 40` are in the bundle and not in the port.

## Could not judge

- Whether the bundle pre-mixes a team tint into a unit's `look.color`; it passes `look.color`
  (`c3:15788`) and no team-mix path was located, so rows 42 and 46 are scored on the per-unit
  colour alone.
- Whether the bundle animates puffs while paused; pause handling for the effects pass was not
  traced.
- Exact spawn density beyond the area/spacing rule; the reconstructed `brushSpacing` values are
  used.
- Audio timbre: the reference's sample files are not shipped, so the SFX are reconstructions of
  the extracted volume/priority/rate numbers only.
- The two benches (`effects_bench`, `field_bench`) and every test-cited row: this pass read their
  code, and did not build or run them.
