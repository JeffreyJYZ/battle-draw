# 2026-12-15: the dark glyph fragment left of the result card at 1440x900

## Verdict

No UI element paints the mark. It is frozen battlefield content, a dimmed unit or prop
drawn through the scrim, whose right part is covered by the card and whose left sliver is
what looked like a glyph. Per the brief, that is expected field content behind the scrim,
so there is no code fix to make: masking it, clipping the card or changing the scrim would
hide legitimate battlefield content. The mark remains by design.

## What the element tree says

A headless dump of `crate::app::view` at 1440x900, using the exact `SnapState::Result`
scene the capture used, lists these elements near the region:

```
result-overlay role=group        rect=(0.0,0.0,1440.0,900.0)
  canvas       role=image        rect=(0.0,0.0,1440.0,900.0)
  result-scrim role=group        rect=(0.0,0.0,1440.0,900.0)
  result       role=group        rect=(0.0,0.0,1440.0,900.0)
    result-banner                rect=(497.5,108.0,445.0,70.0)
      result-text role=status    text=Red team wins!
    report-card role=dialog      rect=(430.0,188.0,580.0,550.0)
      report-head                rect=(452.0,208.0,536.0,72.0)
        report-title role=heading text=Red team wins  rect=(452.0,208.0,536.0,42.5)
        report-sub role=text text=Decisive victory in 13 seconds
                                 rect=(452.0,250.5,536.0,17.5)
```

The strip at x 424 to 431, y 242 to 258 contains no UI element except the four full-viewport
containers: the field canvas, the scrim, `result` and the overlay root. The card's own text
starts at x 452, which is 22 px inside the card's left edge at 430, so neither the title nor
the sub line can put a glyph in that strip. `result-actions` sits at y 748. The scrim is a
flat `rgba(20,18,24,.45)` fill, so the only remaining painter is the field canvas.

## Bisect proof

With the card's overlay child temporarily removed and the binary rebuilt, the same scene at
1440x900 shows the whole object in the strip: a dark block with horizontal banding at about
x 426 to 455 and y 241 to 270. It is a battlefield unit or effect, not a letter. The card's
left edge at x 430 slices that block, leaving only its left 4 to 6 px on the scrim. That
narrow slice has a stem-and-bowl outline, which is why it read as a dark glyph.

Pixel samples from the final 1x capture agree that the object is dimmed by the scrim, not
painted on top of it: the scrim at (400,250) is (149,148,151) and the object's core at
(428,250) is (97,95,98). Undoing the 45 percent scrim gives a source around (160,158,159),
a normal field colour. A sharp glyph painted over the scrim would instead carry the text ink
colours (`#2b2b2b` or `#4a4a4a`) at full strength.

The temporary bisect edit was reverted before any final capture or gate. No source file in
`src/editor`, `src/battle/ground.rs`, `tools/geom` or the scrim token was touched.

## Why only 1440

`battle::view::field_only` builds the field canvas with `Shape::view_box(1280, 720)` and
`w_full().h_full()`. The shape is therefore scaled from the 1280x720 design space to the
viewport, while the card keeps its fixed 580 px width and centres in the viewport. The same
field object at design x about 380 lands at roughly x 427 at 1440 (scale 1.125), just left
of the card's left edge at 430, so it is exposed. At 1280 the same object lands at x about
380, which is inside the card starting at 350. At 1024 it lands at x about 304, inside the
card starting at 223. The wider side margin at 1440 is what reveals it; at the two smaller
sizes the card covers it. Nothing about the card, the banner or the scrim moves differently
at 1440.

## Captures

Final binary, rebuilt from the restored source. Each was taken with `RUNE_OPEN_INACTIVE=1`,
`--snap <path> --settle --snap-state=result --size WxH`, then downscaled from 2x device
pixels to logical size with `sips -z` before cropping. No launch took focus.

| Size | Full 1x frame | Crop at card's left edge |
| --- | --- | --- |
| 1440x900 | `result-1440x900-1x.png` | `crop-1440-left.png` (120x120 at 360,220) |
| 1280x720 | `result-1280x720-1x.png` | `crop-1280-left.png` (120x120 at 280,120) |
| 1024x640 | `result-1024x640-1x.png` | `crop-1024-left.png` (120x120 at 160,120) |

All under `docs/research/captures/2026-12-15/result-leftmark/`. The earlier "before" crops
are in `docs/research/captures/2026-12-15/result-sizes/` (`crop-1440-leftmark.png` and
`crop-1440-leftmark-wide.png`). There is no after-fix picture because the brief directs a
report, not an edit, for field content: the final 1440 crop still shows the dimmed sliver and
the 1280 and 1024 crops remain clean. Nothing else moved at any size.

## Test

`src/app_view_tests.rs` now has
`the_1440_left_edge_mark_is_field_content_not_a_ui_element`. It builds the exact
`SnapState::Result` scene, lays it out at 1440x900 and asserts:

- the card's left edge is at x 430;
- no result element other than the four full-viewport containers has a rect entering the
  strip just left of the card at the heading height;
- `report-title` and `report-sub` start at or past the card's inner left edge;
- the field canvas still fills the whole viewport behind the scrim.

The test pins the cause: if a heading glyph or any other UI element ever starts painting
into that strip, it fails. Result: `test app::app_view::tests::the_1440_left_edge_mark_is_field_content_not_a_ui_element ... ok`.

`cargo fmt` and `cargo fmt --check` both passed. `src/app_view_tests.rs` is 182 lines.

## Gate

`scripts/gate.sh > /tmp/bd-leftmark-gate.log 2>&1`, unpiped.

`GATE_EXIT=0`

```
test result: ok. 1384 passed; 0 failed; 17 ignored; 0 measured; 0 filtered out; finished in 187.24s
test result: ok. 47 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 113.45s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```
