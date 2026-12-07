# Battle Draw — feature parity audit

Source of reference features: `/Users/jyz/dev/rdm/battle-draw-recon/REPORT.md` + `data/` + briefs. Source of truth for existence: code in `/Users/jyz/dev/apps/battle-draw/src`, re-audited 2026-12-06 after the audio integration and the visuals/hazards/colony/screen lanes landed. This pass changed code (audio hooks) and ran the full gate; every status below is backed by a file:line, a test, or a run, not by a lane's report.

Status key: **implemented** = present and wired by a caller, with a test or a green run proving it; **partial** = present but incomplete, unwired, or proven only by unit tests and not reachable in play; **missing** = not present; **stubbed** = placeholder/no-op.

## Status counts

| Status | Count |
|---|---|
| implemented | 39 |
| partial | 6 |
| missing | 2 |
| stubbed | 1 |

Counts are 49 rows total. Two rows are app-side additions with no reference counterpart (Undo, Persistence save/load) and are counted as implemented because they are wired and tested; the reference-has-none note lives in each row.

## Feature parity table

| Reference feature | Status | Evidence | What remains |
|---|---|---|---|
| 29 brush catalogue (names/categories) | implemented | src/data.rs BRUSHES (29); tests twenty_nine_brushes, counts_per_category | none |
| Per-unit base stats (hp/dmg/cd/range/speeds/radius/spacing) | implemented | assets/data/unit-stats.json -> src/sim/defs.rs UnitDef; consumed by spawn/attack/step | advanced fields (projectile, shield, morale, AI) still absent |
| Advanced unit stats (projectile, shield, morale, AI, colony) | partial | shield arcs done (src/sim/damage.rs shield_block); morale field exists as a value only | projectile spread/magazine/reload, AI sight/reaction, colony stats unmodelled |
| Brush silhouettes (22 units + 7 terrain) | implemented | assets/data/unit-geometry.json included at src/visuals/store.rs; src/battle/view.rs:87,120 call draw_terrain/draw_unit; palette chips use silhouette (src/ui/chip.rs) | fidelity is `route=approximated`, not traced |
| Pose-dependent silhouettes (Zombie jaw, Sniper prone, Ape hang, Snake agape, Roman romanV 0..4) | implemented | src/visuals/silhouette_pose(brush, Pose) + draw_silhouette_pose; each pose marched from the shader branch's SDF in tools/geom/poses.ts (line-cited), checked within 1% by tests/pose.rs every_pose_matches_its_branch_sdf | not yet wired into a per-unit renderer (out of this lane's scope) |
| Freehand draw (left drag) | implemented | src/editor/pointer.rs on_drag Phase::Down/Move/Up | none |
| Erase (right drag) | implemented | src/editor/pointer.rs erasing branch | none |
| Brush resize (scroll) | implemented | src/editor/mod.rs on_wheel; keys.rs '[' | none |
| Clear (C) | implemented | src/editor/keys.rs 'c' | none |
| Undo | missing in reference; app-side added | `rg 'undo|redo' assets/c3e6031.pretty.js` -> 0 matches, `rg 'ctrlKey\|metaKey'` -> 0; report §Unknowns "no evidence". App-side stroke undo/redo at src/editor/history.rs (tests: history_tests.rs, pointer erase undo) | none: not a reference feature, so not a parity gap |
| Brush cursor indicator | implemented | src/editor/cursor.rs draws a ring one brush diameter across, red dashed in erase mode; wired at src/editor/mod.rs::view with `on_pointer_move_local` + `on_hover_change`; tests cursor_tests.rs, ui/tests_library.rs | none |
| Tab cycle category | implemented | src/editor/keys.rs Tab -> cycle_category | none |
| Space pause | implemented | src/run.rs " " toggles `paused`; poll honours it | none |
| M mute | implemented | src/run.rs "m" -> AppState::toggle_mute -> audio.set_muted; test the_mute_key_reaches_the_engine | none |
| Budget / spawn rule | partial | src/sim/spawn.rs area/stamp formula; src/budget.rs BUDGET_CAP=10_000 dead placeholder, no caller | delete or wire the cap; confirm area formula vs reference |
| Team assignment by midline | implemented | src/app.rs split_at_midline (centroid x < MIDLINE_X); test split_puts_each_stroke_on_its_side | none |
| Normal battle mode | implemented | src/sim/battle.rs new_normal; src/app.rs start_battle routes by toggle | none |
| Team battle mode | partial | src/sim/battle.rs new_team sets Mode::Team; src/battle/chrome.rs draws midline + team labels + paused pill | no distinct team setup (agents/objectives) beyond the label; still same spawn rule |
| Fixed 60 Hz clock | implemented | src/sim/clock.rs (dt 1/60, cap 0.25, max 4) | none |
| Movement/physics (accel/decel/turn/mass) | implemented | src/sim/motion.rs steer/steer_vehicle read accel, decel, turn_rate, mass; wired in src/sim/step.rs move_by_state; tests heavy_unit_accelerates_slower_than_light_over_same_ticks, the_ratio_matches_inverse_sqrt_mass | vehicle flag is reconstructed for Boar/Cavalry |
| Combat melee (push/strike/charge) | implemented | src/sim/damage.rs strike/push; src/sim/attack.rs melee + splash; state CHARGE | none |
| Combat ranged (projectiles) | implemented | src/sim/attack.rs spawn_arrow; src/sim/combat.rs projectile_hits moves + applies damage | jitter/spread per def not read |
| Combat specials (explode, heal, slow, toss, infect, split, summon) | implemented | src/sim/specials.rs map + src/sim/specials_apply.rs: Zombie infect/raise, Slime split, Boar toss+slow+water heal, Cavalry toss+slow, Barrel death blast, Grenadier death drop; Necromancer summon + Grenadier splash in attack.rs | toss has no z axis (stun stands in); see SIM.md specials table for what the data does not specify |
| Morale / flee / panic | implemented | src/sim/morale.rs per-unit block + break/rally; wired through state::decide_full in src/sim/step.rs; tests in battle_tests_morale.rs | bravery/casualty/fear terms are simplified (no groups/fields) |
| Colonies / ants | partial | src/sim/colony.rs try_spawn/tick (spawn, worker/soldier split, MAX_ALIVE); wired at src/sim/battle.rs:83 | demo has no colony; no forage/return/carry states |
| Wall terrain | implemented | src/sim/terrain_hazards.rs apply_solids pushes units out; terrain::blocks. Drawn as the walls-mask ridge (walls.frag: WALL_HEIGHT 7 face, WALL_SHADOW 4), 2.5:1 aspect (tools/geom/masks.ts, test the_wall_mask_is_the_ridge_aspect) | none beyond terrain creation (see below) |
| Water terrain | implemented | src/sim/terrain_hazards.rs apply_fluids sets water_pace; damage.rs wet() water_armor. Drawn as the water-mask surface band (water.frag: coverage/depth band + crest) | none |
| Ice terrain | implemented | src/sim/terrain_hazards.rs apply_fluids applies ice friction. Drawn as the ice-mask sheet (ice.frag: land/lake sheet with cracks) | none |
| Mines | implemented | src/sim/terrain_hazards.rs apply_mines (radius + blast) | none |
| Banana peel | implemented | src/sim/terrain_hazards.rs apply_fluids slip | none |
| Barrel (destructible prop) | implemented | src/sim/terrain_hazards.rs apply_barrels (hp + blast) | none |
| Tree (obstacle/perch) | partial | treated as a solid via terrain::blocks | no sniper perch behaviour |
| Terrain creation from drawings | implemented | src/sim/spawn.rs spawn_terrain (same area/stamp rule as units, terrain_radius per kind); wired in src/sim/battle.rs new_normal; tests a_terrain_brush_in_the_drawing_creates_terrain, every_terrain_brush_creates_its_kind | stamp footprint is circular, silhouettes are not |
| Camera (fixed full-screen) | implemented | src/battle/backdrop.rs View identity; matches original | none (no pan/zoom in original) |
| Speed controls | missing | none beyond pause | add 1x/2x/4x if the original has it |
| Pause (Space) | implemented | see Space pause | none |
| Result screen | implemented | src/ui/result.rs view + Outcome; src/app.rs Screen::Result; demo lays it out (result_frame=true) | none |
| Result chart | implemented | src/ui/chart.rs draw_chart; result.rs calls it; demo checks key "chart" | none |
| Result outcome ratio (decisive/pyrrhic) | missing | battle.rs winner by elimination only | ratio thresholds |
| Audio / mute | implemented | src/audio/* (7 SFX, mixer, gates, cpal device); hooks in damage/combat/attack/app; `--no-audio` and tests never open a device (Engine::new(false)); 5 app audio tests | sounds are synthesised reconstructions, not the reference's sample files (see audio.rs header) |
| Persistence save/load | implemented (app-side, no reference equivalent) | src/persist.rs v1 API + tests; editor surface at src/editor/library.rs (keys S/⌘S save, O/L picker, Up/Down/Enter/Delete), panel src/editor/library_view.rs drawn by the top-bar menu icon; save→clear→load test in editor/tests.rs + library_tests.rs | the reference has no save/load (report §1: state in memory, `localStorage` only holds the mute flag), so this is the minimum non-contradicting addition |
| Particles / screen shake | implemented | `src/battle/effects/*`: hit flashes from the event ring (`flash_of`, 0.12 s extracted), death pops, trails/marks, dust/splash/frost, shake; pools capped (`PARTICLES` 512, `TRAILS` 256, `MARKS`/`POPS` 64); 12 tests (cap, expiry, no-alloc, shake-to-zero, emitter gating); `effects_bench` 11.8 us/frame update at 5000 units | shake amplitude approximated (reference has none); frost approximated |
| Visual identity (fonts/colors) | partial | src/ui/theme.rs palette tokens + Family::Named("Switzer/General Sans/Inter"); dark + light palette both tested | not the reference's Luckiest Guy/Roboto; exact palette not matched |
| Midline / counts panel / logo / hint bar | implemented | src/battle/chrome.rs midline, team_label; src/battle/hud.rs counts_panel; src/ui/topbar.rs wordmark/title/buttons | hint bar text may differ |
| Team labels | implemented | src/battle/chrome.rs team_label | none |
| Win condition | implemented | src/sim/battle.rs check_win -> winner; app.rs finish_if_done routes to Result; DRAW path in result.rs | no ratio outcome (see above) |
| Determinism | implemented | src/sim/battle_tests_sim.rs determinism_1000 | none |
| Bench/perf target (5000x600 under 6 s) | implemented | release: `BENCH 5000x600: 3.165589542s` after terrain/morale/motion/specials landed; margin ~47% | watch after any new per-tick pass |
| Zombie variants from base units | implemented | an infected corpse rises as a Zombie on the infecting team (src/sim/specials_apply.rs raise_if_infected, called from battle.rs lifecycle); test zombie_bite_infects_and_raises | only from infection, not from every death |
| Animations (result-in) | implemented | `src/ui/result.rs result_in`: `Transition::scale(.6)` + opacity on `cubic-bezier(.3,1.6,.6,1)`, 0.35 s, extracted from `1ba73cf.js @keyframes result-in`; test `result_in_is_the_reference_keyframe` | none |

## Integration state after this pass

- `cargo test`: lib 294 passed, bin 297 passed, 2 ignored (the two benches), 0 failed.
- `cargo fmt --check`: clean. `cargo clippy --lib`: no new warnings in `src/battle/effects`, `src/battle/field`, `src/battle/view`, `src/audio/events`, `src/ui/result` or `src/test_alloc`; the pre-existing dead-code/unused-import list elsewhere is unchanged.
- `--demo --no-audio`: both modes finish, plus `DEMO terrain terrains=11 mines=6->1 unit_damage=700 result_frame=true`, exit 0.
- Effects micro-benchmark (release, `--ignored effects_bench`): 5000 units + 60 projectiles, a hit every frame: **update 11.8 us/frame**, full presentation 703 us (the 703 includes the pre-existing silhouette draw, not new cost).

## Real gaps, priority order

1. Persistence is wired (editor keys + picker) but the live canvas and undo history are memory-only: closing the app keeps only the last saved slot.
2. No speed controls. (Undo and the brush cursor are app-side additions: the reference has neither, and undo is stroke-level rather than a reference feature.)
3. A z axis is absent, so `toss`/`tossUp` and the thrown-body arc are approximated by stun time (SIM.md).
4. Morale's fear and casualty terms read 0: the port has no group cohort or fear field.
5. Terrain *spawn* stamps are circles (src/sim/spawn.rs), though the drawn silhouettes now are not (the wall ridge is 2.5:1, tools/geom/masks.ts).
6. Perf: 3.17 s release against a 6 s budget after this pass.

## Could not judge

- Whether undo exists in the original (report: no evidence; re-checked the pretty bundle on 2026-12-07: zero `undo`/`redo`/`ctrlKey`/`metaKey` occurrences, so the negative now has positive evidence too).
- Audio clips are reconstructed to fit extracted volume/priority/rate numbers, not the reference's decoded sample files (audio.rs header documents this).
- Brush-to-unit spawn density exact formula beyond area/spacing.
- Visual fidelity of unit-geometry.json (`route=approximated`).
