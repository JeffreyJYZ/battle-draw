# 2026-12-14 — window sizes

Captures at `docs/research/captures/2026-12-14/`: `paused-editor`, `running-battle`, `result`, `team-paused` at `1024x640` and `1440x900`. Tree dumps in `/tmp`.

## Capture path can resize

`--size WxH` is a real Rune flag and `--snap` honours it; both sizes rendered at 2x (2048x1280 and 2880x1800 PNGs). No hardcoded 1280x720 in the snap path. The only fixed size is the launch default `WINDOW_SIZE = (W, H) = (1280, 720)` in `src/lib.rs`/`src/demo.rs` — a default, not a capture limitation. Findings below are from real captures.

## 1024x640

- paused-editor: palette bottom at y=582 (57pt margin); team-toggle x=776..897, brush-size x=664..768, 16pt gap between palette chips (648) and brush-size. No clip. Paused pill top-right at x=478,y=52.
- running-battle: counts panel bottom at y=626 (14pt margin). Topbar icons x=685..897 within width.
- result: card y=96..570, actions y=580..624, window bottom 640 (16pt margin). Tight but no clip; top margin 96 vs bottom 16 reads slightly bottom-heavy.
- team-paused: counts bottom y=626 (14pt); team labels top y=50; paused pill x=478,y=86, step x=556. No clip.

Nothing clips or overlaps at the smaller size. Bottom-pinned rows keep ~14pt margin.

## 1440x900

- paused-editor: palette bottom y=830 (70pt margin); team-toggle x=1141, brush-size x=1029. Larger gaps, no overlap.
- running-battle: counts bottom y=886 (14pt); topbar icons x=1050..1262.
- result: card y=188..738, actions y=748..792, window bottom 900 (108pt margin). Card floats with ~108pt top and ~162pt bottom — reads as broken/empty at large size.
- team-paused: counts bottom y=886 (14pt); paused pill x=686, step x=764.

## Findings (ranked)

1. Result screen floats at large size — card and buttons leave ~100pt+ empty margin top and bottom. Provable from still. Needs a layout decision (center vertically or cap max height), not interaction.
2. Result screen is bottom-tight at small size — actions sit 16pt from the bottom edge; acceptable but no headroom. Provable from still.
3. Palette bottom margin grows from 57pt to 70pt across sizes while counts stay pinned at 14pt — inconsistent bottom rhythm. Provable from still.
4. Paused-editor control row has only a 16pt gap between palette chips and brush-size at 1024x640. Provable from still; needs interaction to confirm click targets.
5. Default launch window is 1280x720 (`src/lib.rs` W/H); no resize persistence or min-size guard tested. Needs interaction to confirm user resize behaviour.

No clips or overlaps at either size; bottom-pinned controls hold ~14pt margin consistently. Provable from stills for all layout claims above.
## Coordinator's review of the two ranked findings

Both dissolve on looking, and the first dissolves because of how it was measured.

**"The result screen floats at 1440×900" — the measurement stopped at the card.** The card ends at y≈738, but the
NEW BATTLE and CLOSE buttons sit *below* it at y≈748–795, so the content's bottom margin is ≈105 pt against a top
margin of ≈110 pt above the banner. The screen is centred to within a few points; the 162 pt figure came from
treating the card as the whole screen. This is the third time a sub-part has been measured as if it were the whole
(red panel counted as green, selection stroke missed by a bounding-box probe) — the lesson is the same each time:
measure the composition, not the piece.

**At 1024×640 nothing clips.** The card, both panels, all three tiles and both buttons fit inside the window with
the chart still legible; the smaller size is the harder case and it passes.

The 16 pt gap between the palette's chips and the brush stepper at 1024×640 is tight but not an overlap; it is
worth keeping in mind for any future row-builder change rather than fixing today.
