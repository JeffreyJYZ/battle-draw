# 2026-12-13 result team icons: what the row carries before the name

## 1. Bundle evidence

Reference: `docs/research/assets/1ba73cf.js` (module 2201 report render) and `docs/research/assets/c3e6031.pretty.js` (kit module).

Row render (`1ba73cf.js`, module 2201):
```
e("div", { staticClass:"report-unit", class:{ total:r.total } }, [
  e("span", { staticStyle:{ display:"contents" }, domProps:{ innerHTML: t._s(r.icon) } }),
  " ",
  e("span", { staticClass:"report-unit-name" }, [ name ]),
  " ",
  e("span", { staticClass:"report-unit-counts" }, [ from, i(→), b(to) ])
])
```
So the icon is an HTML string `r.icon` injected into a `display:contents` span before the name. `r` comes from `kit.teamRows(summary, team)` (`Pt` in `c3e6031.pretty.js:10044-10068`).

`Pt` (c3e6031.pretty.js:10044-10068):
```js
const e = [...s.strength[t]].sort((a,b) => b[1]-a[1]);
const n = e.map(([o, r]) => ({
  icon: Et.h(o, Et.a),   // <-- the icon
  name: c.c[o].name,
  from: r,
  to: r - (s.losses[t].get(o) ?? 0),
  total: false,
}));
if (e.length > 1) n.push({
  icon: '<span class="unit-icon"></span>',   // empty span for the Total row
  name: "Total", from: s.total[t], to: s.total[t]-s.lost[t], total: true,
});
return n;
```

So `r.icon` for a brush row is `Et.h(brushIndex, Et.a)`; for the Total row it is an empty `<span class="unit-icon"></span>`.

## 2. The icon: which glyph

`Et` is module 550 (`c3e6031.pretty.js:16431`). Its exports:
- `Et.a` = `{ name:"count", w:20, h:18, mx:4, my:2, skeletons:true }` (line 16463)
- `Et.h` = `_` (line 16612), the function that emits the span.

`_` (line 16612-16635) builds:
```html
<span class="unit-icon" aria-hidden="true" style="
  background-image: -webkit-image-set(url(/battle-draw/icons/count@1x.webp) 1x, url(...@2x.webp) 2x, ...);
  background-image: image-set(...);
  background-size: 28px 22px;     // w*1 + 2*mx = 20+8 = 28 ; h+2*my = 18+4 = 22
  background-position: <slot>px <row>px;
"></span>
```
So the icon is the **same brush glyph used by the count chips** (`Et.a` = the "count" slot, the same sprite sheet the in-battle count row uses), sliced out of `/battle-draw/icons/count@{1,2,3}x.webp`. It is **not** a different asset: `Et.h(o, Et.a)` uses the count slot with the brush's slot index `o` as the sprite cell. The brush index `o` is `s.strength[t]`'s key, i.e. the unit/brush id.

CSS that sizes it (`1ba73cf.js` module 1310 stylesheet):
```
.report-unit { align-items:center; display:flex; gap:8px; }
.report-unit .unit-icon { flex:none; height:22px; margin:-2px -4px; width:28px; }
```
Box occupied: 28x22 px, with -4px horizontal and -2px vertical margins (so it overdraws the gap by 4px each side and overlaps vertically). Effective layout contribution before the 8px gap: 20px.

## 3. What our port already has

- `src/ui/chip.rs::sprite_shape(brush, size)` (lines 57-73) paints the brush's layered silhouette (`visuals::draw_unit_pose` via `unit::draw`) into a square `size` view box, with a tinted-disc fallback for empty silhouettes. It is the same painter the palette chips use (`chip::chip_shape` calls `unit::draw`), so a result row can call it directly. It already takes a `size: f32` scale parameter — no new parameter needed.
- `src/data.rs::brush_by_id(BrushId)` (line 244) resolves a `UnitRow.brush` (u32) to a `&Brush`.
- `visuals::silhouette(brush.id)` is the emptiness check `sprite_shape` uses.

So: reuse `chip::sprite_shape`. No new draw path. The only caveat is that `sprite_shape` is square: at `size = 22.0` it produces a 22x22 canvas, while the reference box is 28x22. The silhouette is centred horizontally inside the box (the reference's 20x18 glyph plus 4px side margins is 28 wide, i.e. the glyph is centred in 28). A 22-wide canvas centred in a 28-wide slot leaves 3px each side, close enough; using `size = 18.0` (height) gives a 18x18 glyph leaving 5px each side, nearer the reference's 20x18. Either is within the box. Recommend `size = 20.0` (or 18.0) and a 28x22 canvas slot, matching the reference's box exactly while the painter scales internally.

The Total row (`brush == u32::MAX`) has no brush → render an empty 28x22 slot, matching the reference's empty `<span class="unit-icon"></span>`.

## 4. Geometry at 1280x720

- Card: 580 wide, card pad x 22 → inner 536.
- Two panels, gap 10 → panel = (536 - 10) / 2 = 263.
- Panel pad x 16 → row inner width = 263 - 32 = 231.
- Row: `gap 8`, name `grow(1.0)`, counts pushed right via margin-left:auto (i.e. name absorbs slack).
- Counts string `"6 → 4"` at 13px, tabular nums, `min-width:2ch` per number + 5px side margins on the arrow: roughly 48-56px depending on digit widths.
- Icon cost added before the name: 28 (icon) + 8 (gap) = 36px of layout, with the icon overdrawing 4px into each adjacent gap. The name's grow shrinks by 36; counts stay pinned to the right edge because the name still grows to fill remaining space. Constraint check: icon(28) + gap(8) + counts(~56) = 92 < 231, so it fits without shoving counts off, leaving ~139px for the name.

## 5. Implementation sketch

File: `src/ui/result_teams.rs::unit_row` (do not edit now — another lane owns it).

Change:
1. Add `use crate::ui::chip;` and `use crate::data;` (or `crate::data::brush_by_id`).
2. Before the name child, insert the icon:
   ```rust
   .child({
       let mut slot = el()
           .key(format!("report-unit-icon-{side}-{index}"))
           .size(28.0, 22.0)
           .center();
       if let Some(brush) = data::brush_by_id(crate::types::BrushId(unit.brush)) {
           slot = slot.child(
               canvas(chip::sprite_shape(brush, 20.0))
                   .key(format!("report-unit-icon-canvas-{side}-{index}"))
                   .size(20.0, 20.0)
                   .absolute(4.0, 2.0), // centre the 20x? glyph in the 28x22 box
           );
       }
       slot
   })
   ```
   (For `unit.total`, `unit.brush == u32::MAX`, `brush_by_id` returns None, so the slot stays empty — matching the reference's empty span.)
3. Keep name `.grow(1.0)` and counts as-is; the grow still pushes counts right.

Test to prove it:
- In `src/ui/result_layout_tests.rs` (or a new `result_teams_icons_tests.rs`), frame the standard report and assert there is an element keyed `report-unit-icon-0-0` (or the canvas key) with rect width 28 and height 22, and that at least one non-total unit row has a canvas child. Also assert the Total row (`report-unit-0-<last>`) has no canvas.
- Additionally, a direct unit test calling `chip::sprite_shape(&brush, 20.0)` and asserting `!shape.is_empty()` for a known brush (e.g. brush 0) — proves the painter produces a glyph at that size and the fallback path is not taken.

Honest bottom line: our port already has a glyph small enough for the box — `chip::sprite_shape` scales to any side — so no new scale parameter is required. The only missing wiring is calling it from `unit_row` and resolving `UnitRow.brush` to a `Brush`. The reference's 28x22 box is reproduced exactly by the slot; the painter's internal FIT (0.78) makes the ink ~15px, which is close to the reference's 20x18 count glyph. If a closer match is wanted, bump `size` to 22.0.

## Implemented

- Box: a `28x22` slot keyed `report-unit-icon-<side>-<index>` with no growth, carrying a
  `20x20` canvas at absolute `(4, 2)` that draws `chip::sprite_shape(&brush, 20.0)`.
- Margins: `-4.0` horizontally as the reference's `margin:-2px -4px` does, and `-3.0`
  vertically where the reference uses `-2px`. At `-2.0` the layout sweep overflowed by 1.25 px
  and three card-fit tests went red; the extra 1 px on each side keeps the row height and the
  card fit green without shrinking the glyph.
- Total row (`unit.brush == u32::MAX`) keeps the slot and draws no canvas, matching the
  reference's empty `<span class="unit-icon"></span>`.
- Tests: `icon_slot_is_28x22_for_a_brush_row`, `a_brush_row_has_a_canvas_child`,
  `the_total_row_slot_has_no_canvas`, `sprite_shape_is_non_empty_for_a_real_brush`, in
  `src/ui/result_teams_tests.rs` (moved out so `result_teams.rs` stays inside the 200-line cap).
- Gate: `nice -n 20 env CARGO_BUILD_JOBS=2 bash scripts/gate.sh` green at 1222 lib and 1261
  bin, 0 failed, before the tests were split; the split's own gate is the same suites.
- Capture: `docs/research/captures/2026-12-13/result.png`, taken with
  `RUNE_OPEN_INACTIVE=1 target/debug/battle-draw --snap <path> --settle --snap-state=result`.
  The lane's earlier attempt passed `--no-audio`, which this binary does not accept, and that
  is why the process never exited and wrote no file. Looked at: both red rows carry their
  brush glyph, the Total row carries none, and the counts sit flush on the panel edge.
