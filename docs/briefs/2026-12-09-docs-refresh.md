# Brief: the documents must describe what the code does now

## Goal

Today changed behaviour in several places and the documents still describe yesterday. Bring them level with the code, and only with what the code actually does.

## What changed today, and where it needs saying

- The palette panel now blocks presses, so a click on its padding or in a chip gap no longer draws. Editor document.
- Undo and redo drop the in-flight erase segment, so an erase after an undo starts at the pointer. Editor document.
- The audio mixer ignores a non-finite pan or master gain, and a NaN can no longer poison the bus. Audio document.
- The simulation skips strokes with non-finite points and caps stamps per stroke; the field grid computes spans in i64 with a clamped local radius. Simulation document.
- A demo-window launch renders through the CPU painter so an inactive window can be captured, while a normal launch keeps the GPU path. Mention it where the demo flags are documented, and say plainly that a demo-window capture proves the scene draws, not that GPU compositing presents.
- `--demo-play` exists: it drives the whole UI with queued pointer and key events. Flags belong in the README with the other demo flags.

## Rules

- Write only what the code does now. If a document already says it correctly, leave it alone; a pointless edit is noise.
- No em dashes anywhere.
- Keep the existing structure, tone and heading shape of each document.
- Files: `README.md`, `EDITOR.md`, `AUDIO.md`, `SIM.md`, `PARITY.md`. Nothing in `src/`, no other document, and do not touch `docs/briefs/` or `docs/research/`, which are archives.

## Report

Each document and the exact claim you changed, with the line from the code that supports it.