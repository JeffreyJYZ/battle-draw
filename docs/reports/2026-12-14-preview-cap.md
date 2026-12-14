# 2026-12-14: the terrain preview now stamps at the size that lands

## The rule

`src/editor/canvas.rs` has one `terrain_stamp_radius(kind, width)`:

```
terrain_stamp_radius(kind, width) = max(width, 0.5 * terrain_radius(kind))
```

That is the footprint radius both the preview and `spawn_terrain` publish. The half-kind floor is deliberately untouched: it is the port's own rule in both paths, absent from the bundle, and belongs in row 101's divergence text, not in this fix.

Mine and barrel art is capped only in `terrain_stamps::{mine, barrel}` at the kind's radius (9.45 / 9 px). The preview now reaches that same cap by drawing those two kinds through the field's `terrain_layer::draw` snapshot path, as wall, water and ice already did. The old duplicate preview arithmetic (`12r`/`6r` with no cap) is gone: one cap implementation serves both, and the preview paints the same stamp art the field lands. Wall, water, ice, tree and banana keep their existing draw paths, so their appearance is unchanged.

## The two radii

Preview radius is what `draw_stroke` passes to the draw path; field radius is the `spawn_terrain` footprint, which the stamp then caps at the kind radius.

| kind | width | preview before | field before | preview after | field after |
| --- | ---: | ---: | ---: | ---: | ---: |
| mine | 4 | 4.725 | 4.725 | 4.725 | 4.725 |
| mine | 14 | 14 | 9.45 (1.48x) | 14 capped to 9.45 | 14 capped to 9.45 |
| mine | 160 | 160 | 9.45 (16.9x) | 160 capped to 9.45 | 160 capped to 9.45 |
| barrel | 4 | 4.5 | 4.5 | 4.5 | 4.5 |
| barrel | 14 | 14 | 9 (1.56x) | 14 capped to 9 | 14 capped to 9 |
| barrel | 160 | 160 | 9 (17.8x) | 160 capped to 9 | 160 capped to 9 |

## Test

`src/editor/terrain_stamp_radius_tests.rs`, wired from `canvas.rs`, has four tests:

- `preview_and_field_stamp_radius_agree_for_every_kind_and_width`: for all seven kinds at 4, 14 and 160 it drives `draw_stroke` (production preview) and `spawn_terrain` (production field), then asserts `preview == landed` directly, with no function applied to the spawner's radius. Both are also asserted against a literal expectation table that shares no formula with either path: at width 4 Wall 7, Water 10, Ice 10, Mines 4.725, Banana 8, Barrel 4.5, Tree 4; at widths 14 and 160 every kind is 14 and 160 respectively. A change on either side alone fails one of the three assertions.
- `mine_and_barrel_art_caps_at_the_field_radius`: measures the drawn art through `draw_stroke`, comparing width 160 against the cap width itself (mine 9.45, barrel 9). Measured half-height 8.08 / 13.05 px and identical at both widths. If the field's cap moved, the width-160 art would separate from the art at the cap and this test would fail. This is independent of the radius comparison.
- `field_and_preview_paint_the_same_capped_art`: the field's own painted extent is compared with the preview's at the same width. The field side spawns the stamps through `spawn_terrain`, rebuilds snapshot rows, and draws them through `terrain_layer::draw`, the production path that reaches `terrain_stamps`. Measured half-heights, preview = field: mine 4.039 / 8.079 / 8.079 and barrel 6.525 / 13.050 / 13.050 at widths 4 / 14 / 160.
- `other_kinds_are_not_capped_by_the_preview`: the five uncapped kinds still draw larger at 160 than at 4.

`art_extent` drives `draw_stroke`, so it measures the production preview path, not a copy of it. The field's own art was compared as well, through the spawn-to-`terrain_layer::draw` path described above. The shared draw call is the structural reason the two cannot differ, and the added assertion is the direct measurement of that fact.

All four passed. The earlier version of the equality test fed `landed.radius` back through the preview function before comparing, which could not fail if only the field's cap changed; that shape is gone.

## Captures

`--snap <path> --snap-state=terrain-editor --settle`, rendered at 1x and downscaled from 2560x1440 to 1280x720. The demo's `app::stroke` stores width 12, so for these captures only, its width literal was changed to 14 and restored byte-for-byte afterwards (`git diff -- src/app_geometry.rs` is empty); the capture scene is outside this lane's owned files.

- before: the mine row at y ~360 was a solid olive band about 15 px tall; the barrel row at y ~520 was a solid tan band about 37 px tall.
- after: both rows are the field's own stamped objects, spaced with white gaps: inked mines with plates and spikes, and hooped barrels.

The 1.48x mine and 1.56x barrel size differences are clearly visible at 1280x720: what previewed as a continuous strip now shows the separate capped objects that land. Wall, water, ice, banana and tree rows are unchanged. Frontmost app stayed `ghostty` across both captures.

## PARITY row text

Row 101 uses the audit's replacement text with its last divergence corrected: the half-radius floor is a port-only rule absent from the bundle, and mine and barrel now reach the same 9.45/9 px cap through `terrain_layer::draw`. Row 177 says the cap is shared and the floor and spacing are port-only. Row 219 narrows "the preview draws the same geometry, colours and shading the field draws" to wall, water, ice, tree and peel, then records that mines and barrels now share the field's capped radius and `terrain_stamps` art through the same draw path.

## Gates

Gate 1 (`/tmp/bd-preview-cap-gate.log`, on the first implementation): GATE_EXIT=0.

Gate 2 (`/tmp/bd-preview-cap-gate2.log`, on this implementation, before the field-art assertion): GATE_EXIT=0.

Gate 3 (`/tmp/bd-preview-cap-gate3.log`, on this implementation with the field-art assertion): GATE_EXIT=0. `test result: ok. 1365 passed; 0 failed; 17 ignored; 0 measured; 0 filtered out`, `test result: ok. 46 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out`, `test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out`.
