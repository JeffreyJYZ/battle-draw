# Battle Draw — editor lane

## Module map

- `src/types.rs` — shared contract (see below).
- `src/data.rs` — 29 brushes (8 Army, 8 Animals, 6 Mythical, 7 Terrain) with name, category, kind, colour, sprite_ref.
- `src/budget.rs` — `check_budget` hook (placeholder cap 10_000.0; real rule unknown).
- `src/editor/mod.rs` — canvas surface, freehand draw, right-drag erase, scroll resize, keys (Tab cycle category, Space, M, C clear).
- `src/ui/theme.rs` — named constants (sizes, colours, spacings).
- `src/ui/mod.rs` — palette panel (4 tabs, 29 brushes), title, stub screens.
- `src/main.rs` — wires `Screen::Editor` start screen; Battle/Result stubs compile (in ui).

## types.rs contract (sim lane codes against this)

```rust
pub struct Vec2 { pub x: f32, pub y: f32 }
pub struct Stroke { pub points: Vec<Vec2>, pub width: f32, pub brush: u32 }
pub enum BrushKind { Unit, Terrain }
pub enum BrushCategory { Army, Animals, Mythical, Terrain }
pub struct BrushId(pub u32)
pub struct Brush { pub id: BrushId, pub name: &'static str, pub category: BrushCategory, pub kind: BrushKind, pub color: (f32,f32,f32), pub sprite_ref: Option<&'static str> }
pub struct Drawing { pub strokes: Vec<Stroke> }
pub struct BudgetCheck { pub ok: bool, pub used: f32, pub cap: f32, pub reason: Option<String> }
pub enum Screen { Editor, Battle, Result }
pub fn stroke_length(s: &Stroke) -> f32
pub fn stroke_bounds(s: &Stroke) -> (f32,f32,f32,f32)
```

Coordinates: canvas device pixels (0..1280, 0..720).

## Budget hook

Placeholder: `used = sum of stroke areas` (circle area for first point + 2*d*distance per segment), `cap = 10_000.0`, `ok = used <= cap`. Real per-pixel cost unknown (REPORT.md Unknowns). Later lane replaces `BUDGET_CAP` and possibly the area formula.
## Save / load and undo (app-side additions)

The reference has no save/load (report §1: state in memory, `localStorage` only holds
`battle-draw:muted`) and no undo (0 `undo`/`redo`/`ctrlKey`/`metaKey` occurrences in
`c3e6031.pretty.js`). Both are app-side, added only because the lane brief asked for a
reachable `persist` API and a decision on undo.

- `src/editor/library.rs` — `Library` holds the slot names, selection, the temp-dir override
  used by tests, and the last one-line note. Save writes a new slot; an overwrite writes the
  selected one. `load_selected` replaces the drawing and resets history.
- `src/editor/library_view.rs` — the picker panel, on the drawing area's top-left margin,
  opened by the top bar's `menu` icon (the reference has the button but no documented
  behaviour) or `O`/`L`.
- `src/editor/history.rs` — `History` is a capped (`UNDO_LIMIT`) stack of `Change::{Push,
  Remove, Clear}`. Clear is one step; an erase sweep records each removed stroke.
- `src/editor/cursor.rs` — the brush ring, one brush diameter across.

Files stay under 200 lines; tests live beside each module (`*_tests.rs`) and in
`src/ui/tests_library.rs` for the rendered panel.
