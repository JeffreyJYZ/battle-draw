# Battle Draw

A from-scratch Rust reimplementation of the browser game at
[neal.fun/battle-draw](https://neal.fun/battle-draw/): draw armies on a
canvas, then watch them fight.

## What it is

- A desktop app, drawn with Rune's canvas (Metal on macOS).
- A fan reimplementation. It is not affiliated with, endorsed by, or
  connected to Neal Agarwal. No original assets are copied; the numbers
  and behaviour are derived from the game's public bundle.

## What it is not

- Not a port of the original code or art.
- Not finished: the battle simulation exists in `src/sim` but is not yet
  wired to the editor screen.

## Current features

- Drawing editor on a 1280x720 canvas with a grid.
- 29 brushes across 4 categories (Army, Animals, Mythical, Terrain).
- Freehand draw, right-drag erase, scroll to resize the brush, and a circular
  brush cursor sized to the brush, red and dashed while erasing.
- Radius erase: the circle punches a hole out of the drawing, so erasing
  across a line leaves its two ends. `E` toggles erase mode.
- Stroke-level undo/redo (app-side; the original has no undo).
- Palette panel with 4 tabs and a title/HUD.
- Battle simulation modules (spawn, combat, terrain, clock, world, rng,
  snapshot) present but not yet reachable from the UI.

## Planned

- Wire `Screen::Battle` and `Screen::Result` (currently stubs).
- Connect the simulation to drawings produced in the editor.
- Screenshot in this README.

## Build and run

Toolchain: Rust 2024 edition, a recent stable toolchain.

```sh
cargo run --release
```

macOS-first: rendering goes through wgpu/Metal. Linux and Windows are
untested.

## Controls (editor)

| Input | Action |
|---|---|
| Left drag | Draw with the selected brush |
| Right drag | Erase a circle out of the drawing near the pointer |
| E | Toggle erase mode (a left drag then erases) |
| Scroll wheel | Increase/decrease brush size |
| Tab | Cycle brush category (4 tabs) |
| C | Clear the canvas (one undo step) |
| U, R | Undo, redo a stroke (app-side; the reference has no undo) |
| Cmd-Z, Shift-Cmd-Z, Cmd-Y | Undo, redo |
| Space | Pause (battle screen) |
| M | Mute |

## Architecture

- `src/editor` - canvas surface, freehand draw, radius erase, brush size, keys.
- `src/sim` - battle simulation (spawn, combat, terrain, clock, world, rng, snapshot).
- `src/ui` - palette panel, title, hint line, theme constants, result screen.
- `src/types.rs` - shared contract (`Vec2`, `Stroke`, `Brush`, `Drawing`, ...).
- `src/data.rs` - 29 brush definitions.
- `assets/data/` - JSON data tables (unit stats, terrain interactions, battle constants).
- `assets/fonts/` - Luckiest Guy (`LICENSE.txt`, Apache-2.0), the reference title face.

## Reference

Numbers and behaviour are derived from the public bundle of
[neal.fun/battle-draw](https://neal.fun/battle-draw/) by Neal Agarwal.
This project is a fan reimplementation and is not affiliated with the
original.

## Screenshot

<!-- Add a real screenshot here once the editor is presentable.
![Battle Draw editor](docs/screenshot.png)
-->