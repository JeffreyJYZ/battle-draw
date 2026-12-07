# Battle Draw - feature parity audit

Reference: `research/assets/c3e6031.pretty.js` (game), `research/assets/1ba73cf.js` (page/CSS),
`research/assets/module527.txt` (the ant colony module), `research/data/*`. Ours: `src/`.
Every row below was re-read in the code and the bundle on 2026-12-08, in the working tree on
`feat/animation-parity` (the animation, audio, hill-visual and terrain-water waves included, some
still uncommitted), so a row describes the code as it stands, not the last commit.

Status key: **match** = behaviour agrees with the bundle; **differs** = present but the behaviour
diverges; **missing** = absent; **invented** = present here with no bundle counterpart.

Bundle paths are relative to `research/assets/`; `c3` = `c3e6031.pretty.js`, `1b` = `1ba73cf.js`,
`m527` = `module527.txt`.

## Status counts

| Status | Count |
|---|---|
| match | 69 |
| differs | 8 |
| missing | 4 |
| invented | 2 |

83 rows.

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
| 9 | Fear field and noise layer sampled into morale and the Boar alert | differs | `src/sim/fear.rs:27-174`, `step.rs:70-85`, `step.rs:121-129` | `c3:6092-6114`, `c3:13039-13125`, `c3:22582` | field, splats, decay, bilinear sample and noise→Alert are ported; amplitude is scaled 0.3 (user-kept), the zero floor is 1e-3 not 1e-4, and 27 faction layers collapse to 2 teams |
| 10 | AI: sight/alert sight/reaction/hunt/standoff | match | `src/sim/ai.rs:34-107` | `c3:6044`, `c3:6155-6200` | per-def fields consumed |
| 11 | Flock separation/cohesion steering | match | `src/sim/flock.rs:25-135`, `step_move.rs` | `c3:16902-16941` | same-cohort, per-state weights |
| 12 | Per-unit water pace | match | `src/sim/terrain_hazards.rs:25-31`, `defs.rs` waterPace | `c3:12127-12142` | declares-pace-first, size fallback agree |
| 13 | Per-unit water armour | match | `src/sim/damage.rs:110-115` | `c3:11000` | only a declared value applies (Alligator 0.5) |
| 14 | Colony loop: hatch, food→eggs, soldier share, caps | match | `src/sim/colony_hatch.rs:19-49`, `colony_consts.rs` | `c3:4579-4589`, `m527:262-355` | 1.5 food per egg, 3 s hatch, 0.2 soldier share from 16 indoors |
| 15 | Colony only where an ant hill was drawn | match | `src/sim/colony_hill.rs`, `colony_seed.rs:54` | `m527:127-153`, `c3:4488-4509` | a colony exists per cluster of drawn ants, its hill on the first ant |
| 16 | Ant hill as a real prop unit (stats, no brain, shootable, burnable) | match | `src/sim/hill.rs:55-100`, `defs_table.rs:43-52` | `m527:407-467`, `c3:4501-4509`, `c3:6740`, `c3:3871` | radius 7, hp 150, mass 1e3, flammability 0.35, burnTime 8, prop/unpaintable; AI skips it (`combat.rs:20`) |
| 17 | Hill death releases the colony | differs | `src/sim/hill.rs:141-162` | `c3:4520-4562`, `m527:455-466` | ours clears the reserve and frees owned ants and claims; the bundle also spills every indoor ant as a live body round the hill (soldiers first, radial velocity 80) and emits four Dust puffs, neither of which we spawn |
| 18 | Corpse feeding banks `3*mass` (burning half) | match | `src/sim/colony_carry.rs:78-99`, `colony_hatch.rs:64-67` | `c3:4419-4428`, `m527:12-14`, `m527:74` | the first hauler banks `Yt.g = 3` × mass × (burning ? 0.5 : 1) and marks the body eaten; one hauler per corpse where the bundle wants `min(8, ceil(2*sqrt(mass)))` (`c3:4414-4418`) |
| 19 | Corpse feeding side effects (plague, ignition) | missing | `src/sim/colony_carry.rs:78-88` | `c3:4426-4427` | a burning corpse ignites the ant and a sick one writes `col.plague = 20`; our bank writes neither and `Colony` has no plague field |
| 20 | Alarm pour (5 s window, 0.08 s burst) | match | `src/sim/colony_pour.rs:59-84`, `colony.rs:180-183` | `c3:4639-4659` | a single-tick hill loss over 0.5 hp arms 5 s; while open it pours `aimY` defenders every 0.08 s under the live cap |
| 21 | Alarm foe record and foe-directed defence | differs | `src/sim/colony.rs:64-65`, `hill.rs:127-135` | `m527:445-452`, `c3:182` | the bundle's `onDamaged` records the attacker and the ants defend against it; our `on_damaged` has no caller, `foe` is never set, and defence is a 400 px proximity test |
| 22 | Necromancer role gate, corpse choice, hop, raise, shock | match | `src/sim/necromancer.rs:57-162`, `necromancer_raise.rs:18-145`, `necromancer_seek.rs:35-129` | `c3:18413-18536`, `c3:18596-18668` | 8 s/1.5 s role gate, nearest unclaimed corpse, 28 px hop on the caster's side once per 6 s, 1.2 s wind-up, 90 px raise, 240 px shock |
| 23 | Necromancer enemy-evade hop | missing | `src/sim/necromancer.rs:33-35` (admitted) | `c3:18376-18395` | the short hop away from a close enemy is not ported |
| 24 | Height axis: z/vz, toss, gravity, land, fall damage | match | `src/sim/toss.rs:53-102`, `step.rs:30-43` | `c3:11267-11351`, `c3:17029-17034` | gravity 900, heavy shove, 8·v/400 agree |
| 25 | Airborne bodies excluded from ground hits | match | `src/sim/attack.rs:16-19`, `combat.rs:99-105`, `terrain_hazards.rs` | `c3:11322` `Et` guards | airborne skipped by melee, projectiles, terrain |
| 26 | Holding gate + red Start pill | match | `src/app.rs:81-107`, `battle/chrome.rs:46-69` | `c3:10410-10446` | team mode only (`b.started = !teams`, `app.rs:94`); test `a_normal_battle_ticks_on_the_first_frame_with_no_pill` |
| 27 | Fixed 60 Hz clock, dt cap, 4-tick catch-up | match | `src/sim/clock.rs:17-37` | `c3` loop `h.a` | 1/60, 0.25 cap, 4 max |
| 28 | Movement: accel/decel/turn/speed/mass | match | `src/sim/motion.rs:67-146` | `c3:17100-17175`, `c3:11327` | sqrt(mass) accel scaling |
| 29 | Team split by midline | match | `src/app_geometry.rs` `split_at_midline`, `app.rs:124` | `c3:9581`, `c3:9684` | centroid x vs mid |
| 30 | Normal and team battle modes | match | `src/sim/battle.rs` `Mode`, `battle_setup.rs:78-82` | `c3:10410` | toggle routed |
| 31 | Team midline + Red/Blue labels + paused pill | match | `src/battle/chrome.rs:71-129` | `1b` `#midline`, `#team-labels`, `#paused` | labels "Red team"/"Blue team" at 50 pt, paused 52/86 |
| 32 | 29 distinct SDF silhouettes | match | `assets/data/unit-geometry.json`, `src/visuals/store.rs:78-148` | `c3:22213` shader branches | 29 base contours with 29 distinct areas and comp keys; `every_brush_matches_its_reference_sdf` holds each within 1% |
| 33 | Pose silhouettes (jaw, prone, hang, agape, romanV) | match | `src/sim/pose.rs:74-94`, `snapshot_rebuild.rs:51`, `battle/field_unit_tests.rs:88` | `c3:22213` branch states | every pose resolves from sim state and reaches the renderer through `SnapUnit.pose` |
| 34 | Beast eyes and undead eye variants | match | `assets/data/unit-geometry.json`, `src/visuals/draw.rs:131-139`, `motion.rs:29-42`, `giant_eye.rs` | `c3:22213` | every beast now carries eye layers (Boar/Ape brow+pupil, Giant/Dragon disc+pupil, Gator iris); a risen body draws the milky eye, the Boar's small pupil and the Giant's 0.07 |
| 35 | Risen body extras (ribs, naked mix) | missing | none | `c3:22213` (`if (undead)` blocks in `boarBean`/`ratBean`/`alligatorBean`/`beanBody`) | the bundle paints ribs through a risen beast's body and mixes naked skin; we change only the eye |
| 36 | Walking legs | differs | `src/visuals/walk.rs:21-76`, `legs.rs` | `c3:22213` `footStep` | a bean picks one of two generated foot states from its phase and a beast leg is a continuous hip-to-ankle taper; the shader runs one continuous cycle for every brush |
| 37 | Sway spring | match | `src/sim/sway.rs:32-97`, `visuals/motion.rs:19-121` | `c3:26178-26198`, `c3:25163-25168` | stiffness 90, damping 6, ±0.9 clamp, 8 sub-steps; the gait target is adapted to speed/walk speed because no gait table exists here |
| 38 | Giant chomp | match | `src/visuals/giant.rs:29-104` | `c3:22213` | gape, eating ramp, four bites from the raw meal, maw and teeth |
| 39 | Giant eye dart | match | `src/visuals/giant_eye.rs:56-114` | `c3:2299-2306`, `c3:2427-2433` | beat, snap, range, eating slide/shrink/disc growth, undead pupil |
| 40 | Ear flop and gut jiggle | missing | `src/visuals/motion.rs:15-17` (admitted) | `c3:22213` (`EAR_FLOP`, `GUT_JIGGLE`) | a Boar's ear and a Giant's gut are inside one body loop, and a layer cannot move them yet |
| 41 | Per-unit draw scale from radius | match | `src/battle/field.rs:106` `3.0 * u.radius` | `c3:27693` `3*y*M*D` | quad is `3 * radius`; `two_radii_draw_at_two_sizes` |
| 42 | Per-unit body colour | match | `src/battle/field.rs:77`, `snapshot_rebuild.rs:66` | `c3:15788` `n.look.color` | tinted from the brush's own colour; `colour_comes_from_the_unit_not_the_team` |
| 43 | Wounded units keep their size | match | `src/battle/field.rs:106` | `c3:27693` | no health term; `a_wounded_unit_keeps_its_size` |
| 44 | Falling/lying corpse body for 0–1.1 s | match | `src/battle/effects/body.rs`, `effects/draw.rs:118-129` | `c3:27206`, `c3:27634-27636` | 0.75 s hold then 0.35 s fade; `the_body_is_drawn_before_the_ghost_starts`, `the_body_is_gone_after_its_window` |
| 45 | Death ghost sprite (hat, highlight, span) | match | `src/battle/effects/ghost.rs`, `effects/mod.rs:47-78` | `c3:22209` `v_shape==16`, `c3:27198-27246` | the hat is the brush's own headgear, the highlight is drawn and turned, and the ghost runs to 1.55 s |
| 46 | Corpse and ghost colour | match | `src/battle/effects/draw.rs:119-124`, `kinds.rs:82-97`, `spawn.rs:107-121` | `c3:27238`, `c3:27680` | body and ghost paint the dead unit's own `look.color`, never a team tint |
| 47 | Puff sub-quad geometry (dust 6, spray 6, trail ≤16) | match | `src/battle/effects/puffs.rs:32-127` | `c3:27818-27862`, `c3:27106-27134` | curves, counts, hashes agree |
| 48 | Puff draw primitive (Smoke sprite) | match | `src/battle/effects/draw.rs:98-117` | `c3:25013` `v_shape == 14` | 40-segment lobed contour `r = 0.675 - 0.08·sin(5a + 6φ)`, not an axis-aligned square |
| 49 | Spawn dust when a unit appears | invented | `src/battle/effects/spawn.rs:145-155` | no `puffs.add` in `spawnUnit` (`c3:6895-6942`) | bundle dusts on landing, `onDeath`, trample and peel, never on spawn |
| 50 | Hit flash (0.12 s, 0.4 blocked / 1.0 clean, lum gate) | match | `src/battle/effects/state.rs:88-90`, `draw.rs:16-39` | `c3:6158`, `c3:11004`, `c3:22213` | decay and luminance gate identical |
| 51 | No screen shake, frost puffs or impact marks | match | removed; `src/battle/view.rs` asserts it | bundle has none | prior inventions are gone |
| 52 | Terrain hazards: wall box, water, ice, mines, banana, barrel, tree solid | match | `src/sim/terrain_hazards.rs`, `blasts.rs` | `c3:11099`, `c3:18086-18143` | radii/falloff/blast agree |
| 53 | Tree as sniper perch (climb, hang, query) | match | `src/sim/stance_perch.rs`, `sim/pose.rs:90` | `c3:17806-17811` | a sniper or ape takes a live tree, climbs and hangs (pose 5) |
| 54 | Perch canopy cutaway | match | `src/battle/canopy_front.rs:27-94`, `src/battle/perch.rs:20-146` | `c3:22213` (`PERCH_HEIGHT`, `PERCH_LEAF_*`, `APE_HANG_LEAF`) | a front canopy pass fills even-odd with the climber's rows cut out and inks the scalloped edge; approximation: the pass runs after all units rather than y-sorted with them, and rows are sampled a px apart |
| 55 | Wall shading (face, top, courses, flagstones, cracks, chips) | match | `src/battle/terrain_wall.rs:60-194` | `c3:22228` `walls.frag` | face/top offsets, blocks 13, flags 18, cracks 11 and chips are drawn; approximations: one flat face colour instead of the foot-darkening ramp, Voronoi joints clipped by sampling |
<<<<<<< HEAD
| 56 | Water shading (depth ramp, shore, waves, crests) | differs | `src/battle/terrain_water.rs:52-117` | `c3:22220` `water.frag` | the depth ramp is five inset steps of the mask even though the snapshot now publishes the per-cell depth, and the wave bands are drawn at `u_time` 0 so they never drift |
| 57 | Ice shading (frost, lake tint, sheen, cracks) | differs | `src/battle/terrain_ice.rs:43-90` | `c3:22224` `ice.frag` | the crack level is a fixed 0.6 even though the sheet publishes its crack level, and the lake tint is a smaller sheet rather than the published water underlay |
=======
| 56 | Water shading (depth ramp, shore, waves, crests) | differs | `src/battle/terrain_water.rs:52-117` | `c3:22220` `water.frag` | the depth ramp is five inset steps of the mask because the sim carries no per-cell depth channel, and the wave bands are drawn at `u_time` 0 so they never drift |
| 57 | Ice shading (frost, lake tint, sheen, cracks) | differs | `src/battle/terrain_ice.rs:43-90` | `c3:22224` `ice.frag` | the crack level is a fixed 0.6 (no damage channel) and the lake tint is a smaller sheet (no water underlay) |
>>>>>>> origin/main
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
| 77 | Fonts and theme | differs | `src/ui/theme.rs:63-74` | `1b` Luckiest Guy + Roboto, `#fff` canvas | heading face bundled and correct; body is Switzer/General Sans/Inter, not Roboto, and the palette is measured rather than exact |
| 78 | Determinism + 5000×600 bench | match | `src/sim/battle_tests_sim.rs` `determinism_1000`, `bench_5000` | `REPORT.md` targets | 1000-tick determinism holds; bench under budget |
| 79 | Audio mixer (20 voices, priority eviction, gates, demand thinning, attenuation, pan, 8500 Hz lowpass, compressor, mute) | match | `src/audio/mixer.rs:104-189`, `mixer/{mix,pan}.rs`, `master.rs:38-88`, `gates.rs` | `c3:7905-7923`, `c3:8150-8548` | pool policy, equal-power pan, lowpass, attenuation and compressor all ported; the compressor knee is the one approximation (hard knee vs 20 dB) |
| 80 | Audio sound set | differs | `src/audio/presets.rs`, `synth.rs`, `catalog.rs` | `c3:7205-7356` sample bank | 19 synthesised preset groups with 4 takes stand in for 109 named sample-bank sounds; the original mp3s are not shipped and this repo bundles no original assets |
| 81 | Kill ring 50 000 | match | `src/sim/kill_log.rs:16-24`, `136-167` | `c3:14307` | FIFO ring, oldest overwritten, allocation deferred to the first record |
| 82 | Layer geometry cache | match | `src/visuals/store.rs:19-25`, `97-169`, `tests/layers_walk.rs:69-92`, `tests/layers_budget.rs:74-132` | renderer detail (`c3:22209` header: precompiled per-shape programs) | parsed once behind a `OnceLock`, every lookup a static slice, zero allocation per draw after it; the per-frame cost is the Shape op list, measured under the 16.7 ms budget for 5000 units |
| 83 | Hill sprite (mound with size, top hole, cap, grains, entrances turned by wander, charred when burning) | match | `src/visuals/hill.rs:91-184`, `hill_mound.rs`, `hill_shade.rs` | `m527:468-478` (`K`), `c3:22213` `antHillBean`, `c3:26339` | height `0.1 + 0.72*s` with `s = aimX/3`, spread 0.62, `PI/2 + wander`; approximations: vector fills with hard AA edges, a capped grain budget, and the wander angle from a per-index hash rather than the shared rng stream (so a cosmetic roll cannot shift the battle's rng) |

## Kept divergences (user decisions)

Two divergences are deliberate and were kept by the user. They are listed so a later lane does
not "fix" them:

- **Undo/redo** (row 72, invented): app-side history the reference never had. Kept.
- **Reduced fear amplitude** (row 9): `fear::SCALE = 0.3` on every splat and every per-unit fear
  weight, so a pile of bodies moves morale without routing an army. The half-lives and the
  extracted weights are untouched. Kept.

One invented feature is not kept and should be removed for parity: **spawn dust** (row 49,
`src/battle/effects/spawn.rs:145-155`). `spawnUnit` (`c3:6895-6942`) emits no puff; the bundle's
dust comes from landing, `onDeath`, trample and peel.

## Remaining gaps

### Closable from the bundle

- **Hill death spill and dust** (row 17): the bundle's `re` (`c3:4520-4562`) spawns every indoor
  ant round the hill, soldiers first, with radial velocity 80, and `AntHill.onDeath`
  (`m527:455-466`) adds four Dust puffs. Both symbols are in the bundle; the port has the hill
  body and the reserve already.
- **Alarm foe record** (row 21): `AntHill.onDamaged` (`m527:445-452`) sets `col.alarmUntil` and
  `col.foe`, and the ant brain (`c3:182`) defends against that foe. Our `hill::on_damaged` is
  written but never called, and `Colony::foe` is never read.
- **Corpse side effects** (row 19): `se` (`c3:4419-4428`) writes `col.plague = 20` for a sick
  corpse and calls `B.m` to ignite the ant from a burning one. Needs a colony plague field plus
  the ignition call in `colony_carry::bank`.
- **Necromancer evade hop** (row 23): `c3:18376-18395`, the short hop away from a close enemy.
- **Risen body extras** (row 35): the `if (undead)` rib overlays and naked-skin mix in
  `boarBean`/`ratBean`/`alligatorBean`/`beanBody` (`c3:22213`).
- **Ear flop and gut jiggle** (row 40): `EAR_FLOP` and `GUT_JIGGLE` (`c3:22213`) are documented
  formulas, but the geometry file carries neither part as a movable layer, so closing it needs
  new generated geometry, not just wiring.
- **Continuous walk cycle** (row 36): `footStep` (`c3:22213`) evaluated at the live phase; the
  phase already exists on every unit, so the curve can replace the two pregenerated states.
- **Water drift** (row 56): `water.frag` (`c3:22220`) takes `u_time`; the draw call has no clock
<<<<<<< HEAD
  yet. The per-cell depth now reaches the snapshot (`SnapTerrain.water`, `src/sim/terrain_mask.rs`,
  from `WaterField.shelve` at `c3:12101-12130`), so consuming it is a render change.
- **Ice crack level and lake tint** (row 57): `ice.frag` (`c3:22224`) reads the mask's damage
  channel and the water under it; both now reach the snapshot (`SnapTerrain.ice`,
  `src/sim/terrain_ice.rs`), so drawing them is a render change.
=======
  yet. The depth ramp needs a per-cell depth channel the sim does not produce, which is a sim
  change, not a render one.
- **Ice crack level and lake tint** (row 57): `ice.frag` (`c3:22224`) reads the mask's damage
  channel and the water under it; neither field reaches the snapshot today.
>>>>>>> origin/main
- **Roboto body face** (row 77): the page's CSS names it (`1b`), and Roboto is Apache-2.0 like
  the Luckiest Guy already bundled, so it can be shipped.

### Inherently absent

- **Audio sound set** (row 80): the reference plays 109 named sounds from a bank of 255 mp3s
  fetched at runtime (`c3:7205-7356`, `c3:7927-7958`). The files are the original author's
  assets, this repo ships no original assets, and the index exposes only file names, so even
  the durations are unavailable without the bytes. The 19 synthesised presets are the honest
  reconstruction; timbre is the residual.

## Top five remaining visible gaps

1. **Terrain shading is still approximate** (rows 56, 57): the water's depth ramp is five insets
   and its waves never drift, and ice has one fixed crack level. The battlefield floor is the
   largest surface on screen.
2. **The walk is two frozen states for beans** (row 36): every moving bean steps between two
   generated poses instead of the shader's continuous cycle.
3. **Risen bodies lack their ribs** (row 35): after a Necromancer works, the undead read as their
   living brushes with a milky eye.
4. **The body face is not Roboto** (row 77): every label and paragraph is set in Switzer/Inter.
5. **A dying hill vanishes without spilling its ants or dusting** (row 17): the bundle releases
   the colony's reserve as a scatter of live ants, which is the visible end of a nest.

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
