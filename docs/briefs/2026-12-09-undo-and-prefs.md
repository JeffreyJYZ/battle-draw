# Brief: undo/redo and saved preferences

## Goal

Break undo/redo and the preference store. Work in `src/editor/` and the preference store only, with no window.

## Undo and redo

- Draw, undo, redo across many strokes: state returns exactly to the previous and next snapshots, and brush and unit selection are not corrupted by an undo.
- Undo past the first stroke is a no-op, not a panic; redo after a new stroke is dropped, never applied to the wrong snapshot.
- Undo across a screen transition: draw, start a battle, come back, undo; the live battle and the restored drawing are both intact.
- Team toggle, clear and brush changes interact sanely with the history.

## Preferences

- Every persisted field round-trips through a real temporary file, not memory.
- A corrupt, truncated, empty or wrong-typed file loads defaults without panicking.
- A read-only directory does not crash the app.
- The store is always redirected to a temporary directory: the test never reads or writes the user's real preferences file, and asserts it did not open the default path.

## Scope

Fix real defects; report a UX choice rather than changing it.

New test files under `src/editor/`, wired from `src/editor/mod.rs`, owned by this lane. Fast and deterministic.

## Report

Coverage, every defect with evidence, final test counts.