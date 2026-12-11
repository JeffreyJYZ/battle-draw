# Battle Draw

A from-scratch Rust reimplementation of the browser game at
[neal.fun/battle-draw](https://neal.fun/battle-draw/): draw armies on a
canvas, then watch them fight.

It is a desktop app drawn with Rune's canvas (Metal on macOS), and a fan
reimplementation. It is not affiliated with, endorsed by, or connected to
Neal Agarwal.

## What it is

### Editor

- Freehand drawing on a white canvas, one stroke per drag, with 29 brushes
  across four tabs: Army (8), Animals (8), Mythical (6) and Terrain (7).
- Palette panel with silhouette chips, category tabs, `1` to `9` for the open
  tab's chips, and `Tab` to cycle tabs.
- Radius erase: right-drag, or `E` then left-drag, sweeps the brush circle along
  the drag, splits the strokes it crosses and frees the units of a held round
  inside it.
- Scroll wheel resizes the brush (4 to 60). The brush ring follows the pointer
  and turns red and dashed while erasing.
- Stroke-level undo and redo, 128 steps, covering draw, erase and clear.
- Live unit-count pill, computed with the simulation's own spawn rule.
- `Team battle` toggle. Switching it on clears the canvas, as the reference does.
- `Enter` builds the battle from the drawing.

### Simulation

- Fixed 60 Hz clock with a 0.25 s frame cap and at most four catch-up ticks per
  frame, plus a deterministic SplitMix64 RNG.
- 22 unit brushes and 7 terrain brushes, with stats and interaction tables read
  from JSON.
- Normal mode, where the whole drawing fights, and team mode, which splits the
  drawing at the midline and holds the round until Start.
- Unit state machine (Idle, Advance, Engage, Alert, Charge, Flee), morale with
  break and rally, a fear field and per-side cohorts.
- Steering with acceleration, deceleration, turn rate and mass, flocking, and
  target acquisition with sight, alert and reaction delays.
- Melee pushes, projectiles with per-definition blocks, shield arcs, water
  armour and damage.
- Height axis with tosses, gravity, landing damage, and airborne bodies
  excluded from ground hits.
- Terrain hazards: walls, water with per-unit pace and armour, ice friction,
  mines, banana peels, barrels and trees.
- Specials: zombie infection and raise, slime split, boar and cavalry tosses,
  grenadier death drop, necromancer raise and evade.
- Ant colonies: a real hill body, foragers, eggs and hatching, alarm pours and
  corpse hauling.
- Plague, spreading fire, water taint, and the Giant's stomp, swing and hurl.
- Win watch with a grace window, outcome bands, and a 50,000-entry kill ring
  feeding the report.
- Headless proof path: `--demo` runs a normal, a team and a terrain battle to a
  result without a window.
- `--demo-window` holds the same seeded battle open for a capture, with a wall
  and a tree in the field beside the units, so their scale is checked too. Under
  an inactive launch (`RUNE_OPEN_INACTIVE`) it renders through Rune's CPU
  painter, because a GPU surface never reaches the window server while the window
  is hidden; every other launch keeps the GPU path. A demo-window capture proves
  the scene draws, not that GPU compositing presents.

### Rendering

- Rune canvas for the field and the UI, painted as vector shapes and laid out
  against the reference's measured frame.
- A silhouette for each of the 29 brushes, generated from the reference's SDF
  definitions into `assets/data/unit-geometry.json` by `tools/geom`, with
  per-brush layers for body, feet, eye whites, pupils and kit in the brush's own
  palette and ink.
- Pose branches (zombie jaw, sniper prone, ape hang, snake agape, Roman
  variants), a stride-driven walk cycle, spring sway, ear flop and gut jiggle.
- Giant chomp and eye dart, a skeleton cage for risen bodies, Slime jelly, hop
  squash and walking pulse, death ghosts with headgear, the hill sprite and the
  tree canopy cutaway.
- Terrain layers: wall courses and chips, the water depth ramp with shore,
  waves, ripples and taint, and ice cracks and sheen.
- Effects: hit flashes, falling bodies, ghosts, smoke puffs, blast rings and
  dust.
- Battle chrome: counts panel, midline and team labels, paused pill, Start pill,
  pause and sound buttons. Result screen: banner, chart, team panels and
  highlight tiles.

### Audio

- Every sound is synthesised at startup: 24 preset groups with four takes each,
  standing in for the reference's 109 named samples, which are not shipped.
- The reference's mixer rules are kept: 20 voices, 8 starts per frame, 0.1 s
  rate windows, per-name gates where its table defines them, a compressor, pan
  by source x, an 8.5 kHz lowpass and 0.8 master gain.
- The reference's 46-event vocabulary is mapped onto the presets. Mute is `M`
  on the battle screen and persists across runs.

### Report

- Result screen with the outcome banner, the band and battle time, and an
  entry animation matching the reference's curve.
- Units-standing chart over the battle's sample series, with grid and time
  labels.
- Per-team panels listing each brush fielded and still standing, with totals.
- Up to three highlight tiles chosen from 15 reference kinds (MVP, deadliest,
  multi-kill, comeback, flawless and so on).
- `New battle` (Enter or R) and `Close` (Escape).

## Controls

### Editor

| Input | Action |
|---|---|
| Left drag | Draw with the selected brush |
| Right drag | Erase a circle out of the drawing near the pointer |
| `E` | Toggle erase mode (a left drag then erases) |
| Scroll wheel | Increase or decrease brush size |
| `Tab` | Cycle brush category |
| `1` to `9` | Select the nth chip of the open tab |
| `C` | Clear the canvas (one undo step) |
| `T` | Toggle team battle |
| `M` | Mute |
| `U`, `R` | Undo, redo |
| Cmd-Z, Shift-Cmd-Z, Cmd-Y | Undo, redo |
| Enter | Start the battle |

Palette chips, tabs and the team toggle also respond to clicks.

### Battle

| Input | Action |
|---|---|
| Enter or Start | Release a held team round |
| Space | Pause or resume |
| `.` | Step one tick while paused |
| `` ` `` or `~` | Toggle the debug stats block |
| `M` | Mute |
| Right drag, on a held round | Erase from the field (the ring follows the pointer) |
| Escape | Back to the editor |

The pause and sound buttons in the top right do the same as Space and M. On the
editor, those two buttons are drawn but not wired.

### Result

| Input | Action |
|---|---|
| Enter, `R` | New battle |
| Escape | Close, back to the editor |

## Build and run

Toolchain: Rust 2024 edition, a recent stable toolchain.

```sh
cargo run --release
```

Headless self-checks, with no window, GPU surface or focus:

```sh
cargo run --release -- --demo
cargo run --release -- --demo-play
```

`--demo` runs the seeded battles and prints their result. `--demo-play` drives
the whole UI with queued pointer and key events, from a drag through the result
and back. `--no-audio` starts without an output device. Tests and the demos
already run without one.

macOS-first: rendering goes through wgpu/Metal. Linux and Windows are
untested.

```sh
cargo test
./scripts/gate.sh
```

`scripts/gate.sh` runs what CI runs: `cargo fmt --check`, `cargo clippy`,
`cargo test` and `cargo build --release`. Rune is a pinned git dependency and
its patched crates are vendored under `vendor/`, so a clean checkout builds
without a local Rune checkout.

## Where it differs from the reference, and why

[PARITY.md](PARITY.md) is the full row-by-row audit. The player-noticeable
differences:

- **Unshippable asset:** the recorded sound bank is not included, so audio is
  synthesised and mixed with the reference's own mixer rules. Names the port
  does not model share a limiter key, and 24 preset rows stand in for 109
  samples.
- **Missing engine primitive:** Rune's `Shape` has fill and stroke only, so a
  skeleton's rib gaps show what lies beneath instead of the background.
- **Missing engine primitive:** water and ice are per-pixel shaders in the
  reference, but 8 to 16 px cell fills and line-band waves here, with ice sheen
  in three alpha bands at 8 px.
- **Unpublished channels:** beast and Giant poses stop at the state the
  simulation publishes. `v_pose.w`, `v_more.y/z/w`, `v_spring.y/z/w` and the
  naked bit are never sent.
- **Unpublished channels, and not ported:** the Giant's hurl has no hoist pose
  (`v_more.z` is not published) and no tree carry (`role > 0` has no branch).
- **Deliberate improvement:** the Slime pulses as it walks, although the
  reference's `gait.bounce` is zero.
- **Deliberate improvement:** undo and redo exist in the editor, although the
  reference has none.
- **Deliberate improvement:** fear amplitude is reduced to 0.3 of the
  reference's, by user choice.
- **Deliberate improvement:** the water shore wobbles over time. The reference
  shader's wobble has no time term.
- **Deliberate improvement:** a plague corpse still seeps into water, where the
  reference skips the dead.
- **Not ported:** the Frog prop. The pond electric shock it carries here comes
  from a plasma bolt bursting over wet water instead, sized from the pond's
  cell count the way the bundle's chain lightning is (`c3:19497-19561`).
- **Not ported:** the Dragon's leap and rear-kick Trample. The Dragon itself is
  in the catalogue and its breath is implemented.
- **Not ported:** the risen-body extras that depend on the Frog or on the naked
  bit.

## No original assets

- Unit geometry is generated from the reference's SDF definitions by
  `tools/geom`, never copied art.
- Audio is synthesised from scratch. No recorded sample ships.
- Fonts are bundled under their licences: Luckiest Guy and Roboto, both
  Apache-2.0, with the licence files in `assets/fonts/`. Body text uses the
  platform's own UI face, resolved by name, as the reference does with
  `system-ui`; Luckiest Guy draws the wordmark, the title and the result
  banner, and Roboto stays as a fallback.

## Architecture

- `src/editor`: drawing surface, brushes, erase sweep, history and keys.
- `src/sim`: battle simulation, terrain, colonies, projectile and melee combat,
  morale, specials, snapshot channels.
- `src/battle`: field painting, effects, chrome, HUD and terrain layers.
- `src/visuals`: SDF silhouettes, layered drawing, motion, hills and canopy.
- `src/audio`: synthesis, mixer, routing and per-name gates.
- `src/ui`: palette, top bar, pills, result screen and report card, theme.
- `src/data.rs` and `assets/data/`: the brush catalogue and extracted tables.
- `tools/geom`: SDF, mask and pose generation from the reference.
- `vendor/`: patched crates Rune builds against.
