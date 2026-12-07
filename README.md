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
- Stroke-level undo/redo (app-side; the original has no undo).
- Save/load/list/delete drawings through `persist`, by key and from a picker
  panel (the original keeps drawings in memory only, so there is no
  reference design to match).
- Palette panel with 4 tabs and a title/HUD.
- Budget hook (placeholder cap; real rule unknown).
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
| Right drag | Erase strokes near the pointer |
| Scroll wheel | Increase/decrease brush size |
| Tab | Cycle brush category (4 tabs) |
| C | Clear the canvas (one undo step) |
| U, R | Undo, redo a stroke (app-side; the reference has no undo) |
| Cmd-Z, Shift-Cmd-Z, Cmd-Y | Undo, redo |
| S, Cmd-S | Save the drawing to a new slot |
| O, L, or the menu icon | Open/close the saved-drawings picker |
| Up/Down, Enter, Delete, Esc | In the picker: select, load, delete, close |
| Space | Pause (battle screen) |
| M | Mute |

## Architecture

- `src/editor` - canvas surface, freehand draw, erase, brush size, keys.
- `src/sim` - battle simulation (spawn, combat, terrain, clock, world, rng, snapshot).
- `src/ui` - palette panel, title, theme constants, stub screens.
- `src/types.rs` - shared contract (`Vec2`, `Stroke`, `Brush`, `Drawing`, ...).
- `src/data.rs` - 29 brush definitions.
- `src/budget.rs` - budget check hook.
- `assets/data/` - JSON data tables (unit stats, terrain interactions, battle constants).

## Reference

Numbers and behaviour are derived from the public bundle of
[neal.fun/battle-draw](https://neal.fun/battle-draw/) by Neal Agarwal.
This project is a fan reimplementation and is not affiliated with the
original.

## Screenshot

<!-- Add a real screenshot here once the editor is presentable.
![Battle Draw editor](docs/screenshot.png)
-->