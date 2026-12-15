# 2026-12-15 — the result overlay at three window sizes

Captures from `target/debug/battle-draw` (built 04:08, newer than all `src/` files at 00:56, so no rebuild). Each was taken with `RUNE_OPEN_INACTIVE=1`, one at a time, `--snap <path> --settle --snap-state=<state> --size WxH`. Frontmost app was `Brave Browser` before and after every run, so no launch stole focus. The app renders at 2× device pixels; every judged image was downscaled 2× to its logical size with `sips -z` before inspection. Crops live under `docs/research/captures/2026-12-15/result-sizes/` (the new day's directory).

## Size check: corner samples

A 4×4 pixel block at each of the four corners of all three downscaled PNGs reads a uniform `149 148 151`, the expected `rgba(20,18,24,.45)` over a white field. There is no unpainted strip, offset or lighter band at any edge. (A single-pixel `ffmpeg` crop at the extreme last row reported `253`/`231` at the bottom-left; the 4×4 block and the corner crops show that was a crop-filter edge artefact, not an image defect.)

## 1024×640, `--snap-state=result`

Full frame: `result-1024x640-1x.png`. Crop coordinates (logical pixels):

- Banner `RED TEAM WINS!`: x 309–719, y 18–72; crop `crop-1024-banner.png` (520×100 at 250,0).
- Card: x 223–802, y 96–571.
- Chart: x 244–780, y 188–320.
- Buttons: NEW BATTLE x 367–533, CLOSE x 548–654, both y 583–624; crop `crop-1024-bottom-buttons.png` (640×100 at 200,540).
- Frozen battlefield (trees) through scrim: x 30–130, y 535–575; crop `crop-1024-battlefield-trees.png` (200×130 at 0,510).
- Card left edge: crop `crop-1024-leftmark.png` (120×130 at 190,180).

1. **Scrim:** yes, edge to edge. All four corners are the scrim colour; no strip or offset.
2. **Card:** yes, fits fully. Banner at y 18–72, card at y 96–571, both buttons at y 583–624 inside a 640-tall window, with a ~16 px gap below the buttons. Nothing clipped or pushed below the bottom edge. Stills show this directly.
3. **Chart:** legible at 1× — `UNITS STANDING`, the 30/20/10/0 grid, the 0s/3s/5s/8s/10s/13s ticks, the red/blue legend and the endpoint values 13 and 0 are all readable. No clipping.
4. **Behind the card:** the frozen field shows through the scrim — the four trees at bottom-left are dimmed to grey-green, proving the scrim is over live field content. Nothing from the field draws over the card or the scrim; the card's left edge is clean. Stills show the trees and the clean edge.

## 1440×900, `--snap-state=result`

Full frame: `result-1440x900-1x.png`. Crop coordinates:

- Banner: x 515–925, y 100–160.
- Card: x 431–1008, y 188–737. Left margin 431 px, right margin 432 px — centred within one pixel.
- Buttons: NEW BATTLE x 577–739, CLOSE x 754–866, y 752–793.
- Frozen battlefield (trees): x 48–176, y 755–795; crop `crop-1440-bottomleft.png` (100×100 at 0,800) is uniform scrim.
- Card left-edge fragment: `crop-1440-leftmark.png` (120×120 at 360,220) and `crop-1440-leftmark-wide.png` (80×60 at 400,225).

1. **Scrim:** yes, edge to edge, same uniform corner colour.
2. **Card:** yes, centred and fully visible; banner above, both buttons below, ~107 px of clearance under the buttons.
3. **Chart:** legible at this larger logical size; no issues.
4. **Behind the card:** trees visible through the scrim at bottom-left; nothing from the field draws over the card. One cosmetic exception: a small dark glyph fragment pokes out immediately to the left of the card edge at approximately x 428–431, y 242–258 (visible in both left-edge crops). It sits on the scrim, not over the card, and does not appear at 1024. A still shows it.

## 1024×640, `--snap-state=result-hover`

Full frame: `result-hover-1024x640-1x.png`. Crop coordinates:

- Hover readout: x 520–648, y 239–305; crop `crop-1024-hover-tooltip.png` (560×150 at 238,182), upscaled 2× for the legibility check.

1. **Scrim:** yes, edge to edge, corners unchanged from the plain 1024 result.
2. **Card and buttons:** identical placement to the plain 1024 result, fully inside the window.
3. **Chart and hover readout:** the readout (`7s`, `Red team 16`, `Blue team 8`) sits fully inside the chart and the card, overlapping the two plot lines but not reaching the card border or the grid labels. Text is readable at 1× and clear in the 2× crop. No overflow at this size.
4. **Behind the card:** same dimmed trees at bottom-left, no field content over the card or scrim.

## Ranked findings

1. **Minor, 1440×900 only:** a dark glyph fragment is visible just left of the card edge at x≈428–431, y≈242–258. It is cosmetic, does not overlap the card, and is absent at 1024. A still can show it; the two left-edge crops do.
2. **No functional defects.** All four questions answer yes at all three size/state combinations: scrim edge to edge, card (banner + body + both buttons) fully inside and centred where expected, chart and hover readout legible and contained at 1024, and the frozen battlefield visible through the scrim with nothing drawing over the card.

Every claim above is a layout or paint fact that a still can show, and each was checked against the downscaled frames and the listed crops rather than inferred from source.
