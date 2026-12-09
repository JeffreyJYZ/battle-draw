# Battle Draw - editor lane

## Module map

- `src/types.rs` - shared contract (see below).
- `src/data.rs` - 29 brushes (8 Army, 8 Animals, 6 Mythical, 7 Terrain) with name, category, kind, colour, sprite_ref.
- `src/editor/mod.rs` - `EditorState`, the canvas surface, freehand draw, radius erase, scroll resize, keys (Tab cycle category, E erase mode, C clear, T teams), and one `forget_in_flight` helper that undo, redo and clear call to drop the half-drawn stroke and the erase sweep's last point, so an erase after an undo starts at the pointer.
- `src/editor/erase.rs` - the radius eraser: cuts a circle out of a stroke and splits it.
- `src/editor/hint.rs` - the reference's hint line, verbatim.
- `src/editor/cursor.rs` - the brush ring, one brush diameter across, red and dashed in erase mode.
- `src/editor/history.rs` - undo/redo (`Change::{Push, Clear, Replace}`).
- `src/ui/theme.rs` - named constants (sizes, colours, spacings, the Luckiest Guy face).
- `src/ui/topbar.rs` - wordmark, title, the four round buttons (erase/clear/pause/sound).
- `src/ui/palette.rs` - the panel, tabs and brush chips. The opaque panel is a press target, so a click on its padding or in a chip gap stops there and draws nothing.
- `assets/fonts/` - Luckiest Guy (`LuckiestGuy-Regular.ttf`) and `LICENSE.txt` (Apache-2.0).

## types.rs contract (sim lane codes against this)

```rust
pub struct Vec2 { pub x: f32, pub y: f32 }
pub struct Stroke { pub points: Vec<Vec2>, pub width: f32, pub brush: u32 }
pub enum BrushKind { Unit, Terrain }
pub enum BrushCategory { Army, Animals, Mythical, Terrain }
pub struct BrushId(pub u32)
pub struct Brush { pub id: BrushId, pub name: &'static str, pub category: BrushCategory, pub kind: BrushKind, pub color: (f32,f32,f32), pub sprite_ref: Option<&'static str> }
pub struct Drawing { pub strokes: Vec<Stroke> }
pub enum Screen { Editor, Battle, Result }
pub fn stroke_length(s: &Stroke) -> f32
pub fn stroke_bounds(s: &Stroke) -> (f32,f32,f32,f32)
```

Coordinates: canvas device pixels (0..1280, 0..720).

## Erase

The reference punches a circle out of the drawn field (`sim.eraseCircle(x, y, radius)`,
`c3e6031.pretty.js:6959-6969`, swept along the drag at `:9663-9681`) and has an `E` eraser
mode (`#erase`, `title:"Erase (E)"`, `1ba73cf.js`). Ours has no cell field, so the circle is
cut out of the stroke geometry instead: `erase::cut` resamples the polyline finely, drops the
samples inside the circle, and emits each surviving run as its own stroke. A cut through the
middle therefore splits a stroke; a miss changes nothing. The circle's radius is the brush
radius, so it removes what the ring shows.

## Removed (no reference counterpart)

- Save/load UI, slot picker and on-disk codec (`persist`, `editor/library*`). The reference
  persists only `battle-draw:muted` (`c3e6031.pretty.js:7780,7985`).
- `BUDGET_CAP` and `src/budget.rs` (the reference has no cap; `REPORT.md:33,109`).
- `[` / `]` brush bindings (the reference's hint lists none).

Both were scored `invented` in `PARITY.md` §5 and are gone rather than kept. Undo/redo stays:
it is app-side and the reference has none, but it was not on the removal list.

Files stay under 200 lines; tests live beside each module (`*_tests.rs`) or inline.
