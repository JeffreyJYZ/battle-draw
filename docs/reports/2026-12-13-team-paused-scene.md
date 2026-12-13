# 2026-12-13 — a team round that is paused can be captured

## The scene

`SnapState::TeamPaused` (`team-paused`) in `src/demo.rs`, plus
`scene_team_paused`, registered in `src/main.rs`'s scene table (one line; without
it the `--snap-state` translation to Rune's `--scene` has no scene to run, so the
capture command below could not work).

`scene_team_paused` reuses the existing `team` scene's seeded setup exactly
(`scene_team`: `team_battle = true`, `push_demo_drawing`, `start_battle`), then:

1. `start_round()` — a fresh team battle is holding (`started = false`), so this
   is what releases it, the same call the Start button makes.
2. Ticks the battle 3 seconds (180 ticks at 1/60, counting into `s.ticks`),
   stopping early if the battle finishes.
3. Sets `paused = true`.

The existing `team` scene is unchanged: it still holds before Start, with the
START button showing.

## The test

`team_paused_scene_is_mid_fight_under_the_team_pill` in `src/demo_tests.rs`.
It drives the real builder (`snap_state(SnapState::TeamPaused)`) and the real
view (`crate::ui::dump::dump`, which lays out `app::view` headless):

- `SnapState::from_str("team-paused")` round-trips.
- State is paused, mode is `Team`, the battle has started and not finished.
- Live units exist on both sides of `app::MIDLINE_X`; at least one left unit
  faces right and one right unit faces left (`facing.cos()` sign).
- The laid-out view contains the keys `paused`, `midline`, `team-red`,
  `team-blue` and `counts`; both label texts ("Red team", "Blue team") are
  drawn; the `paused` pill's rect top equals
  `crate::battle::chrome::PAUSED_TEAMS_Y` (86); and no `start` button is drawn.

## The capture

`docs/research/captures/2026-12-13/team-paused.png` (2560x1440, the 1280x720
logical canvas at 2x), taken with

```
RUNE_OPEN_INACTIVE=1 target/debug/battle-draw --snap docs/research/captures/2026-12-13/team-paused.png --settle --snap-state=team-paused
```

Frontmost app was `ghostty` before and after; no focus taken. Crops used for
reading: `crops/team-paused-top.png` (logical y 0-220, full width) and
`crops/team-paused-units.png` (logical (540,230)-(1040,610), upscaled 2x).

## Reading the picture

Reads right:

- **The pill clears the labels.** Labels sit on the y=50 line (26 pt tall, so
  their bottoms are at y=76); the pill's top is at y=86, a 10 pt gap. In the
  top crop the PAUSED pill sits cleanly below both label pills with white
  space between, and touches nothing else.
- **The pill and the midline.** The pill is centred on x=640, so it sits
  *over* the midline: the dots stop above the pill and resume below it, and
  the line is covered for the pill's height. That reads as the centred pill
  interrupting the rule, the same way START covers its segment in the `team`
  capture — not as a collision. I do not read it as a defect.
- **Both labels and the strip.** Red team at 25% and Blue team at 75%, each
  one line inside its pill. The Blue label's top (y=50) clears the strip
  buttons above it (bottom near y=48) by a couple of points — tight, as
  recorded for `team.png`, but no overlap. The strip's pause button shows the
  play triangle, so resume is named while paused.
- **Units on both sides, facing each other.** Both blocks have advanced from
  their drawn positions toward the centre without crossing it. The blue
  soldiers are upright on both sides — helmet on top, feet below, gun level —
  left-side guns pointing right, right-side guns pointing left. The
  upside-down right side from the `running-battle` capture is gone.
- **Counts panel.** Bottom left, below the trees with a clear gap: `18
  Soldier` over `17` Sniper. The panel is live (the round started with 28 and
  18; eleven soldiers have died in three seconds).

Reads wrong:

- **Several snipers still read as fallen, not standing.** In the units crop,
  some tan snipers on each side stand upright (hat above feet), but others —
  three or four per side — are stretched near-horizontal: hat at one end,
  body long and low, a detached foot blob trailing behind. They read as
  prone or knocked-flat figures next to upright comrades, not as snipers
  advancing. The soldiers' facing fix fixed the soldier pose; the sniper
  pose still leans the whole body toward horizontal when it turns. This is
  the same defect class as item 1/2 of the battle-screens report, narrowed
  to snipers.
- **The counts still total both teams together.** `18 Soldier` is Red plus
  Blue combined. With both team labels on screen, a player still has no way
  to read either team's count. Pre-existing, not introduced here, but this
  capture is the one that shows it most plainly.
- **Projectiles read as stray pixels.** Three 4 pt orange squares hang
  between the lines (left edge of the units crop). At full-screen size they
  read as specks, not bullets.
- **The wall is still a grey ruler.** The wall stroke at logical
  (380,200)-(560,212) floats left of centre with nothing connecting it to the
  ground. Pre-existing, unchanged here.
- **Team dot colours still sit over type-coloured units.** The red dot is
  over blue soldiers and tan snipers on the left half, as in `team.png`.
  Recorded in the earlier report as a clarity defect against parity design;
  this capture adds nothing new to it.

## Gate

`nice -n 20 env CARGO_BUILD_JOBS=2 bash scripts/gate.sh > /tmp/bd-scene-gate.log 2>&1`

GATE_EXIT=101

Every `test result:` line from that run:

```
test result: ok. 1237 passed; 0 failed; 17 ignored; 0 measured; 0 filtered out; finished in 190.71s
test result: ok. 1276 passed; 0 failed; 17 ignored; 0 measured; 0 filtered out; finished in 328.69s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

The new test passed in both suites
(`demo::tests::team_paused_scene_is_mid_fight_under_the_team_pill ... ok`).
`cargo fmt --check` and clippy passed (the gate reached the test stage both
times it ran; the first run stopped at fmt on this lane's new test formatting,
which was fixed and the gate re-run).

The exit 101 is the release build, after all tests passed:
`error[E0433]: cannot find 'run_keys' in the crate root` at
`src/battle/chrome.rs:198` (`crate::run_keys::step_once(s)`), compiling the
lib target. That line is another lane's uncommitted edit to
`src/battle/chrome.rs`, made while this gate ran (`git status` shows that file
modified by the battle-controls lane); it is not in this lane's files and this
lane did not touch it. Re-running to green needs that lane's `run_keys`
wiring to land first.
