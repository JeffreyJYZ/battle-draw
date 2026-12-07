# Battle Draw — feature parity audit

Reference: `research/assets/c3e6031.pretty.js` (game), `research/assets/1ba73cf.js` (page/CSS),
`research/data/*`, `research/REPORT.md`. Ours: `src/`. Every row below was re-read in the code and
the bundle on 2026-12-07 after the post-wave landing (plague, morale cohorts, AI fields, per-unit
water, colony loop, height axis, holding, SDF visuals, poses, layer masks, Start pill, removals).

Status key: **match** = behaviour agrees with the bundle; **differs** = present but the behaviour
diverges; **missing** = absent; **invented** = present here with no bundle counterpart.

Bundle paths are relative to `research/assets/`; `c3` = `c3e6031.pretty.js`, `1b` = `1ba73cf.js`.

## Status counts

| Status | Count |
|---|---|
| match | 48 |
| differs | 10 |
| missing | 0 |
| invented | 2 |

60 rows.

## Feature parity

| # | Behaviour | Status | Ours | Bundle | Delta |
|---|---|---|---|---|---|
| 1 | 29-brush catalogue (8/8/6/7) | match | `src/data.rs:5-242` | `c3:10500-10754`, `research/data/unit_*.js` | names, categories, counts agree |
| 2 | Per-unit base stats from the data table | match | `assets/data/unit-stats.json` → `src/sim/defs.rs`, `defs_table.rs` | `c3:1470-15934` def objects | hp/speed/mass/radius read straight through |
| 3 | Projectile stats (speed, spread, magazine, reload) | differs | `src/sim/attack.rs:107-129` fixed 400 px/s, ±6 damage, no magazine | `c3` def `projectile` block (Soldier speed 760, mag 8, reload 2.4, spread 0.16) | per-def projectile block is not read; one hardcoded arrow |
| 4 | Shield arc block | match | `src/sim/damage.rs:51-67` | `c3:11028-11040` | dot-vs-facing arc test identical |
| 5 | Plague carrier, 4 s onset, 0.7 damage mult | match | `src/sim/plague.rs:20-104`, `damage.rs:96-98` | `c3:10990` `d.e`/`d.c`, `c3:12488-12530` | onset, mult and burn-clears-plague agree |
| 6 | Morale formula, break/rally, per-unit table | match | `src/sim/morale.rs:36-75`, `morale_table.rs` | `c3:6105-6144` | baseline/odds/wound/breakAt/rallyAt match |
| 7 | Cohort casualty ratio feeding morale | match | `src/sim/world.rs:44-112`, `step.rs:58` | `c3:2867`, `c3:6107` | one cohort per team, `1 - size/joined` |
| 8 | Fear field sampled into morale | differs | `src/sim/unit.rs:42` `fear` always 0, `spawn.rs:165` | `c3:6092` `u.fear[i] = field.sample(...)` | no fear field is simulated, so `fearWeight` reads 0 |
| 9 | AI: sight/alert sight/reaction/hunt/standoff | match | `src/sim/ai.rs:34-107` | `c3:6044`, `c3:6155-6200` | per-def fields consumed |
| 10 | Flock separation/cohesion steering | match | `src/sim/flock.rs:25-135`, wired `step_move.rs:28` | `c3:16902-16941` | same-cohort, per-state weights |
| 11 | Per-unit water pace | match | `src/sim/terrain_hazards.rs:25-31`, `defs.rs` waterPace | `c3:12127-12142` | declares-pace-first, size fallback agree |
| 12 | Per-unit water armour | match | `src/sim/damage.rs:99-104` | `c3:11000` | only a declared value applies (Alligator 0.5) |
| 13 | Colony loop: hatch, food→eggs, soldier share, caps | match | `src/sim/colony.rs`, `colony_forage.rs`, `colony_consts.rs` | `c3:4577-4589`, `c3:4660-4680`, `module527.txt:262-355` | foragers walk out, linger 1.4 s, return and bank 0.3 each; food→eggs 1.5, 3 s hatch, 0.2 soldier share from 16 indoors |
| 14 | Colony only where an ant hill was drawn | match | `src/sim/colony_hill.rs`, `colony.rs seed_world` | `module527.txt:127-153`, `c3:4488-4509`, `c3:17181` | a colony exists per cluster of drawn ants, its hill on the first ant; no ant drawn means no colony |
| 15 | Height axis: z/vz, toss, gravity, land, fall damage | match | `src/sim/toss.rs:53-102`, `step.rs:20` | `c3:11267-11351`, `c3:17029-17034` | gravity 900, heavy shove, 8·v/400 agree |
| 16 | Airborne bodies excluded from ground hits | match | `src/sim/attack.rs:18`, `combat.rs:99-105`, `terrain_hazards.rs:43-99` | `c3:11322` `Et` guards | airborne skipped by melee, projectiles, terrain |
| 17 | Holding gate + red Start pill | match | `src/app.rs:81-107`, `run.rs`, `battle/chrome.rs:46-69` | `c3:10410-10435`, `c3:10446` | the hold is team-mode only (`b.started = !teams`, `app.rs:92`), so a normal round fights at once and draws no Start pill; test `a_normal_battle_ticks_on_the_first_frame_with_no_pill` |
| 18 | Fixed 60 Hz clock, dt cap, 4-tick catch-up | match | `src/sim/clock.rs` | `c3` loop `h.a` | 1/60, 0.25 cap, 4 max |
| 19 | Movement: accel/decel/turn/speed/mass | match | `src/sim/motion.rs:67-146` | `c3:17100-17175`, `c3:11327` | sqrt(mass) accel scaling |
| 20 | Team split by midline | match | `src/app_geometry.rs split_at_midline`, `app.rs:124` | `c3:9581`, `c3:9684` | centroid x vs mid |
| 21 | Normal and team battle modes | match | `src/sim/battle.rs` `Mode`, `battle_setup.rs:78-82` | `c3:10410` | toggle routed |
| 22 | Team midline + Red/Blue labels + paused pill | match | `src/battle/chrome.rs:72-129` | `1b` `#midline`, `#team-labels`, `#paused` | labels "Red team"/"Blue team" at 50 pt, paused 52/86 |
| 23 | 29 distinct SDF silhouettes | match | `assets/data/unit-geometry.json`, `src/visuals/store.rs:78-148` | `c3:22213` shader branches | 29 base contours with 29 distinct areas (0.368–5.215 r²) and 29 distinct comp keys; test `every_brush_matches_its_reference_sdf` holds each within 1% of its SDF |
| 24 | Pose silhouettes (jaw, prone, hang, agape, romanV) | match | `src/sim/pose.rs:74-94`, `snapshot.rs:123`, `visuals/mod.rs:54-163`, `tests/pose.rs` | `c3:22213` branch states | every pose is resolved from sim state and reaches the renderer through `SnapUnit.pose`; `field_unit_tests every_pose_reaches_the_renderer` holds each id changing the ink |
| 25 | Layer masks (wall ridge, water band, ice sheet) | differs | `draw_terrain` `visuals/draw.rs:122-164` grey fill | `c3:22228` walls.frag, water.frag, ice.frag | drawn as one flat grey silhouette; no wall face/cracks, no water depth band, no ice cracks |
| 26 | Per-unit draw scale from radius | match | `src/battle/field.rs:57` `3.0 * u.radius`, `snapshot.rs:114` carries it | `c3:27693` `3*y*M*D` | the quad is `3 * radius`, so a Giant and a Rat draw at their own sizes; test `two_radii_draw_at_two_sizes` |
| 27 | Per-unit body colour | match | `src/battle/field.rs:52` `flashed_tint(u.color, …)`, `snapshot.rs:12-16` reads `look.color` | `c3:15788` `n.look.color` per unit | the body is tinted from the brush's own catalogue colour, not the team; test `colour_comes_from_the_unit_not_the_team` (the team still shows in the midline, the labels and the corpse/ghost tint) |
| 28 | Wounded units shrink | match | `src/battle/field.rs:57` `3.0 * u.radius`, no health term | — | body size is fixed while alive and scales only by radius, as the bundle does; test `a_wounded_unit_keeps_its_size` |
| 29 | Death ghost sprite (sheet, eyes, mouth, hat) | differs | `src/battle/effects/ghost.rs:32-173` | `c3:22209` `v_shape==16`, `c3:27198-27246` | see items 1–4 below: no corpse body, clipped span, team tint, generic dome hat, no highlight |
| 30 | Falling/lying corpse body for 0–1.1 s | match | `src/battle/effects/body.rs`, `draw.rs:129-132` | `c3:27603-27779` `writeBody`, call `c3:27212` | the body is drawn from death for its full `1.1 s` window, then the ghost from `0.35 s`; tests `the_body_is_drawn_before_the_ghost_starts`, `the_body_is_gone_after_its_window` |
| 31 | Puff sub-quad geometry (dust 6, spray 6, trail ≤16) | match | `src/battle/effects/puffs.rs:32-127` | `c3:27818-27862`, `c3:27106-27134` | curves, counts, hashes agree |
| 32 | Puff draw primitive (smoke sprite vs square) | match | `src/battle/effects/draw.rs:62-117` `smoke(...)` | `c3` `v_shape == 14` soft lumpy disc | every puff quad fills a 40-segment lobed contour `r = 0.675 - 0.08·sin(5a + 6φ)` (`puffs::smoke_radius`), not an axis-aligned square |
| 33 | Spawn dust when a unit appears | invented | `src/battle/effects/spawn.rs:145-155`, `terrain.rs:49-52` | no `puffs.add` in `spawnUnit` (`c3:6895-6942`) | bundle dusts on landing, `onDeath`, trample and peel, never on spawn |
| 34 | Hit flash (0.12 s, 0.4 blocked / 1.0 clean, lum gate) | match | `src/battle/effects/state.rs:88-90`, `draw.rs:11-33` | `c3:6158`, `c3:11004`, `c3:22213` | decay and luminance gate identical |
| 35 | No screen shake, frost puffs or impact marks | match | removed; `battle/view.rs:166-181` asserts it | bundle has none | prior inventions are gone |
| 36 | Terrain hazards: wall box, water, ice, mines, banana, barrel, tree solid | match | `src/sim/terrain_hazards.rs`, `blasts.rs` | `c3:11099`, `c3:18086-18143` | radii/falloff/blast agree |
| 37 | Tree as sniper perch | differs | `src/sim/stance_perch.rs` (perch/climb/query 170 sn, 150 ape), `sim/pose.rs:90` hang, `stance_tests` | `c3:17806-17811` perch/`climb`, `c3:22213` perch cutaway | the perch itself is shipped: a sniper or ape takes a live tree, climbs `climb_s`, hangs (pose 5) and gives it up; only the shader's canopy cutaway (`PERCH_HEIGHT/PERCH_LEAF_*`) is absent, so a perched unit is not masked by leaves |
| 38 | Grenadier death-drop grenade (25 %, fuse, blast 125) | match | `src/sim/specials_apply.rs:133-163`, `battle.rs:147-149` | `c3:5092-5100`, `c3:4881-4892` | lob, fuse jitter and falloff agree |
| 39 | Zombie bite infects and raises | match | `src/sim/specials_apply.rs:31-70`, `attack.rs:28-34` | `c3:15320`, `c3:11049` | infection timers and raise agree |
| 40 | Slime split below half, 3 generations | match | `src/sim/specials_apply.rs split_slime`, `battle.rs:129` | `c3:18998-19030` | halving and generation cap |
| 41 | Boar/Cavalry toss + slow (+ Boar water heal) | match | `src/sim/attack.rs:35-77`, `specials_apply.rs water_heal` | `c3:22447-22459`, `c3:15574-15585` | tossUp/Speed, stun, slow, heal gate |
| 42 | Necromancer summon | differs | `src/sim/attack.rs:81-88` spawns a Zombie at the target every 0.5 s | `c3:18484-18520`, `c3:18631-18650` | bundle raises a nearby corpse with a role/limit; here it conjures a fresh Zombie anywhere, unbounded |
| 43 | Win: fielded both sides, 1.2 s grace, draw | match | `src/sim/battle_watch.rs:27-64` | `c3:10446-10457` | fielded flags and 1.2 s grace agree |
| 44 | Outcome bands decisive/pyrrhic | match | `src/ui/result_state.rs:198-215` | `c3` `jt()` ratio bands | `Band` is computed in `battle_watch.rs` and drawn as the card's sub line, `"<band> in <time>"` |
| 45 | Result banner wording | match | `src/ui/result_copy.rs:10-30` | `1b` `_={left:"Red team wins!",…}` | the banner and the card's own title case are ported verbatim |
| 46 | Result report card: per-unit table, badges, highlights, chart | differs | `src/ui/result_card.rs`, `result_teams.rs`, `chart.rs` | `1b` `report-card`/`report-chart`/`report-units`, `c3` `record.summary` | card, rows, `Winner` badge, band, legend, both axes and end dots are ported; the highlight tiles (`gt()`, `:8993-9398`) are not |
| 47 | Result-in animation (0.35 s, cubic(.3,1.6,.6,1), scale .6) | match | `src/ui/result.rs:106-118` | `1b` `@keyframes result-in` | duration, curve, start scale |
| 48 | Speed controls | match | none | bundle has none | both are pause-only |
| 49 | Step-one-tick while paused (Period) | match | `src/run_keys.rs step_once`, `run.rs:58-62` | `1b` `"Period"===t.code&&e.paused&&e.stepOnce()`, `c3:10398`, `:8749` | `Period` while paused runs exactly one fixed tick and banks nothing in the clock; test `period_steps_one_tick_only_while_paused` |
| 50 | Digit 1–9 slot pick / Backquote debug stats | match | `src/editor/keys.rs` `select_slot`, `editor/brush_pick.rs`, `ui/stats.rs` | `1b` `Digit[1-9]`→`selectSlot`, `Backquote`→`toggleStats` | `1–9` select the nth chip of the **open tab** (`members(tab)[slot]`, out of range is a no-op); `Backquote` toggles `#stats` at 14/56, printing the three lines this port can measure (the sim's shot/hit counters are not recorded here, so those two lines are omitted rather than zeroed) |
| 51 | Mute persisted under `battle-draw:muted` | differs | `src/prefs.rs:32-77`, `app.rs:171-175` | `c3:7780`, `c3:7880`, `c3:7985` | **declared "not persisted" is refuted**: it persists now, but to `prefs.json` via `rune::prefs`, not `localStorage`; key and "1"/"0" value match |
| 52 | Save/load drawing | match | none: `src/editor/library.rs` and the picker were removed | bundle: memory + `localStorage` mute only (`REPORT.md` §1) | both have no save/load now; recorded so an old "persistence" row is not read as a live feature |
| 53 | Undo/redo strokes (app-side) | invented | `src/editor/history.rs`, `keys.rs:36-45` | zero `undo`/`ctrlKey`/`metaKey` in `c3` | app-side only, as before |
| 54 | Freehand draw / right-drag erase / wheel res/metres / C clear / Tab cycle | match | `src/editor/pointer.rs`, `keys.rs`, `mod.rs` | `1b` hint + `c3:6959-6969` | bindings agree |
| 55 | Erase is a swept circle over the field | match | `src/editor/sweep.rs`, `run_keys.rs erase_field`, `editor/pointer.rs` | `c3:6959-6969` `eraseCircle`, `c3:9663-9681` | the drag is walked in `max(1, ceil(len / max(2, radius/2)))` circles; each cuts the ink and frees every live unit whose **centre** is inside it, so a held round Starts with exactly the survivors. Field sweep is held-only (a started round's units have left the drawing) |
| 56 | Brush cursor ring, red dashed while erasing | match | `src/editor/cursor.rs`, `theme.rs:59-61` | `1b` `#brush`, `.erasing` `#d04a3a` | ring diameter = brush, dashed erase |
| 57 | Start pill style (red, 2.5 ink, 999 radius, Luckiest Guy 24) | match | `src/battle/chrome.rs:20-69` | `1b` `#start`, `.big-button` | fill/ink/border/lift/type match the capture |
| 58 | Fonts and theme | differs | `src/ui/theme.rs:70-74` title face Luckiest Guy; body Switzer/Inter | `1b` Luckiest Guy + Roboto, `#fff` canvas | heading face now bundled and correct; body face and exact palette are not Roboto |
| 59 | Determinism + 5000×600 bench | match | `src/sim/battle_tests_sim.rs determinism_1000`, `bench_5000` | `REPORT.md` targets | 1000-tick determinism holds; bench under budget |
| 60 | Audio SFX set, gates, mute → engine | differs | `src/audio/*` synthesised 7 SFX | `c3:7205-7356` sample bank, rate caps | behaviour (gates, caps, mute) matches; the samples are reconstructed, not the original files |

## Declared approximations, re-verified

1. **Falling body sprite — REFUTED (shipped).** `src/battle/effects/body.rs` draws the corpse for its
   full `POP_TTL = 1.1 s` window (`effects/draw.rs:129-132`), and the ghost follows from `0.35 s`, as
   the bundle hands one to the other (`c3:27212-27221`). `body_tests::the_body_is_drawn_before_the_ghost_starts`
   and `the_body_is_gone_after_its_window` pin both ends.
2. **Ghost hat is one generic dome — REFUTED (shipped).** `ghost.rs` takes the brush's own headgear
   through `headgear::kind_of` (`beanHeadgear(kind & 63, …)`, `c3:22209`); `ghost_tests::the_ghost_wears_the_hat_it_died_in`
   holds a soldier and a grenadier to different hats.
3. **Highlight ellipse omitted — REFUTED (shipped).** `ghost_tests::the_highlight_is_present_and_rotated`
   reads the specular ellipse at `(-0.45, -0.62)` turned `0.3`, inside the sheet (`c3:22209`).
4. **Ghost span clipped at 1.1 s — REFUTED (shipped).** The body's window and the ghost's are now two
   windows: `POP_TTL = 1.1` ends the corpse, and the ghost's `w = (h-0.35)/1.2` reaches `1` at
   `1.55 s` (`effects/mod.rs:51-62`, `ghost.rs:39-42`), so `ghost_tests::the_ghost_outlives_the_body_and_fades_to_one`
   sees it alive at 1.2 s.
5. **Puffs are axis-aligned quads — REFUTED (shipped).** `effects/draw.rs:100-117` fills a 40-segment
   lobed contour of `puffs::smoke_radius` (`r = 0.675 - 0.08·sin(5a + 6φ)`, `puffs.rs:59-62`), the
   `Smoke` sprite's half-alpha contour (`c3:22213` `v_shape == 14`). No `rect(...)` remains in the pass.
6. **Spawn dust cadence is app-side — CONFIRMED as invented.** `spawn.rs:145-155` dusts every newly
   seen live unit with `radius/8.63`. `spawnUnit` (`c3:6895-6942`) emits no puff; the bundle's dust
   comes from landing (`c3:11384-11390`), `onDeath` (`c3:15091-15098`), trample (`c3:21502`), peel and
   cavalry swaps. There is no "unit appears" dust in the reference.
7. **Mute not persisted — REFUTED.** `src/prefs.rs:33` uses key `battle-draw:muted`, `store` writes
   `"1"`/`"0"` (`prefs.rs:74-77`), `AppState::toggle_mute` writes on every toggle (`app.rs:171-175`),
   and `launch` reads before the engine is built (`app.rs:63-69`). The reference's line numbers
   (`c3:7780` key, `c3:7880` read, `c3:7985` write) are matched in shape; the only residual delta is
   the medium (`prefs.json` via `rune::prefs` rather than `localStorage`).

## Invented since the last audit

Two rows carry no bundle counterpart:

- **Spawn dust on unit appearance** (`spawn.rs:145-155`): see item 6. Nothing in `spawnUnit`
  (`c3:6895-6942`) emits a puff.
- **App-side undo/redo** (`editor/history.rs`, `editor/keys.rs`): pre-existing, still no reference
  counterpart (`c3` has zero `undo`/`ctrlKey`/`metaKey`).

Three further divergences are *differs*, not inventions: the corpse and ghost are still team-tinted
(`effects/draw.rs:121-125` where the bundle uses `look.color`), the body face is Switzer/Inter rather
than Roboto (row 58), and the shader's tree-canopy cutaway for a perched unit is absent even though the
perch state itself is simulated (row 37).

## Top five remaining gaps

1. **A perched unit is not masked by leaves** (`sim/stance_perch.rs` ships the perch and
   `sim/pose.rs:90` the hang pose, but nothing draws the shader's `PERCH_HEIGHT/PERCH_LEAF_*` cutaway,
   `c3:22213`), so a sniper up a tree reads as hovering over it.
2. **Result highlights are still missing** (row 46): the card's `gt()` tiles (`1b:8993-9398`) are the
   one part of the report card never ported.
3. **Necromancy conjures rather than raises** (row 42): a fresh Zombie every 0.5 s instead of the
   bundle's nearby corpse with a role and a limit (`c3:18484-18520`).
4. **Projectile blocks are not per-def** (row 3): one hardcoded 400 px/s arrow instead of each def's
   speed/magazine/reload/spread (`c3` def `projectile` block).
5. **No fear field** (row 8): `fearWeight` reads a constant 0 because nothing samples a fear field
   (`c3:6092`).

## Could not judge

- Whether the bundle pre-mixes a team tint into a unit's `look.color`; it passes `look.color`
  (`c3:15788`) and no team-mix path was located, so row 27 is scored on the per-unit colour alone.
- Whether the bundle animates puffs while paused; `poll` skips effects when not started but pause
  handling for the effects pass was not traced.
- Exact spawn density beyond the area/spacing rule; the reconstructed `brushSpacing` values are used.
- Audio timbre: the reference's sample files are not shipped, so the SFX are reconstructions of the
  extracted volume/priority/rate numbers only.
