# 2026-12-14 - the result card is an overlay

## Composition

`app_view.rs:23-43` builds `Screen::Result` as three full-viewport layers, back to front: `battle::view::field_only` paints the finished battle's last snapshot (ground, terrain, units), `result-scrim` paints the bundle's `rgba(20,18,24,.45)` over the whole viewport, and `result::view_overlay_at` paints the unchanged banner, card and actions with a transparent page. No battle chrome is copied: no pause control, strip, counts panel, midline or team label.

`battle/view.rs:103-125` shares one `field_el` with the live battle, so the result's field and the live field use the same snapshot, shape and back-to-front sorting; `field_only` is the only new entry point and adds no HUD. `ui/result.rs:68-87` keeps `view_with_at` and its white-page test intact and adds the transparent-page variant used by the overlay. `ui/result_theme.rs:111-118` declares the scrim as sRGB `#141218` at alpha `0.45`, the bundle's exact tint after the same linear conversion the other card tokens use. One window keeps one state type: the three layers are composed elements, never a `Cx::retype`.

The frame is frozen. `run::poll` returns before ticking whenever the screen is not Battle, and `field_only` rebuilds a snapshot from the battle that `finish_if_done` already left finished. Nothing starts a new clock from the result screen.

## Tests

`app_view_tests.rs:58-117`, `result_composes_field_scrim_and_card_without_battle_chrome`: one settled frame of the real app view has a full-viewport `canvas`, a full-viewport `result-scrim` whose fill is `#14121873` (alpha `0.45`), and `report-card` after both in paint order. Twelve chrome keys, including `pause`, `step`, `back`, the four strip icons, `paused`, `midline`, both team labels and `counts`, are all absent.

`app_view_tests.rs:119-136`, `changing_the_last_field_frame_changes_the_composed_view`: two states with the same outcome and report but one with every unit moved 120 px produce different painted-instance rectangles. The background is the battle's own last frame, not a placeholder.

Both tests pass in `cargo test`: 1372 passed, 0 failed, 17 ignored in the library, 47 passed in the binary, 0 doc tests.

## Captures

`--snap-state=result --snap <path> --settle` under `RUNE_OPEN_INACTIVE=1`, built from the current tree and read at 1280x720 after downscaling from the capture's 2560x1440. Rebuild mtime `Dec 14 23:17:40` is newer than every changed source. Copies: `docs/research/screens/result-overlay/before-1x.png` and `after-1x.png`.

Before: the field is a plain white page behind the card, with roughly 700 px of battlefield missing at either side. The capture drew 10825 instances.

After: the scrim runs edge to edge, the field's tree props show through it tinted gray, and the card and both actions stay fully legible. The capture drew 34016 instances. The seeded fight's surviving units finish under the card, so this particular fight does not show a body outside the card; the element-tree test covers that case by moving the units and proving the composed field changes. No chrome appears behind the scrim.

## PARITY

Row 121, status `differs`, bucket `accepted divergence`:

```
| 121 | Result is an overlay over the last battle frame | differs | `app_view.rs:23-43`, `battle/view.rs:103-125`, `ui/result.rs:68-87`, `ui/result_theme.rs:111-118`, `app_view_tests.rs:58-136` | `c3:8717-8738` (`draw` every RAF frame), `c3:10228-10252` (`:10235` renders the sim unconditionally), `c3:10443-10461` (`watchRound` neither clears nor stops), `1b` `.report{background:rgba(20,18,24,.45)}` | the field's last frame is drawn full-viewport under an rgba(20,18,24,.45) scrim with the card above it, with no pause button, strip or counts panel; accepted divergence: that frame is frozen, while the bundle keeps stepping the sim behind the card, because motion nobody asked for needs no state machine here |
```

Summary counts were recomputed from the table with `rg -c '^\| [0-9]+[a-z]? \| .* \| (match|differs|missing|invented) \|' PARITY.md`: 124 rows, match 92, differs 25, missing 1, invented 6. The bucket rows total 13 accepted divergence, 8 accepted by the rule and 5 deliberate additions, matching the repaired sentence.

## Gate

`cargo fmt`, `cargo fmt --check` and one unpiped `scripts/gate.sh` run into `/tmp/bd-result-overlay-gate.log`. `GATE_EXIT=0`. Every `test result:` line:

```
test result: ok. 1372 passed; 0 failed; 17 ignored; 0 measured; 0 filtered out; finished in 224.33s
test result: ok. 47 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 122.24s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

The warnings in the log are pre-existing unused imports and an unused variable in other test files; no warning names a file changed here.

## Why the frozen frame is accepted

The bundle keeps drawing and ticking after the result is known, because its loop never pauses on round end (`c3:8717-8738`, `:10235`, `:10443-10461`). That motion is behind an opaque card and nobody asked for it, so keeping a whole state machine alive to reproduce it buys nothing a player can see. The field is still present, still the battle's own data and still visible through the scrim, which is what the overlay changes. The frozen frame is therefore a deliberate divergence, not a missing feature.
