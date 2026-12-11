# UI look after the audio round — 2026-12-11

A headless visual pass over the screens the app can reach: every snap state, captured,
and read against `docs/research/screens/` where a reference exists. No source edit, no
test run, no gate.

## Method

- Rebuilt `target/debug/battle-draw` from HEAD `2b7e337` (the previous binary was a day
  old) and launched each capture with `RUNE_OPEN_INACTIVE=1` plus `--snap <png> --settle`,
  adding `--snap-state=<name>` for the scene states.
- The app was never raised: the frontmost app was `ghostty` before the first capture and
  `ghostty` after the last. No OS screenshot, no `screencapture`, no `open -a`.
- Captures, 2560×1440 (2× the 1280×720 window), live in the gitignored
  `docs/research/captures/2026-12-11/`; crops made for reading sit in `crops/` beside them.
- Reference images cited are `docs/research/screens/01..06*.png` (1422×786). Reference
  crops made for this pass are in `docs/research/screens/crops-ref05-*`.

## Coverage

| screen | capture | what it shows |
|---|---|---|
| editor at rest | `editor.png` | top bar, hint, palette, toggle, no counts panel |
| editor with drawing | `drawn.png` | 2 unit types, counts panel 28 + 18 |
| editor, terrain strokes | `terrain-editor.png` | 7 terrain rows, 7-row counts panel |
| editor, palette moved | `moved-palette.png` | palette at (820, 90), clear of every control |
| editor, brush ring | `cursor.png`, `cursor-max.png`, `cursor-wall.png` | ring at 30 / 322 / 242 logical px |
| battle, mid-fight paused | `paused.png` | PAUSED pill, 2 top-right controls, counts |
| battle, team, held | `team.png` | labels, dotted midline, START, counts |
| battle, terrain only, paused | `terrain-field.png` | terrain art, empty counts panel |
| battle + debug stats | `stats.png` | the `#stats` pre block |
| editor paused | `paused-editor.png` | snapshot-only state, see note 3 |
| **battle, running** | **missing** | no snap state; only paused/held frames exist |
| **result screen** | **missing** | no snap state; only `--demo-window=result` (a window) |
| **report chart + hover** | **missing** | lives on the result screen and needs a pointer |
| **counts panel expanded** | **missing** | no scene draws more than 7 brush types |
| **erase ring** | **missing** | no cursor scene sets erase mode |

## Findings, in the order a player meets them

### 1. The two inert top-bar buttons do not read as dimmed — all four read live

`editor.png` (crop `crops/btns-3x.png`) shows four identical white circles with
identically dark glyphs. The pause (two bars) and speaker buttons do nothing, yet there
is no visible difference from the wired pencil and brush.

The cause is in the drawing, not the capture: `src/ui/topbar.rs:115-126` dims only the
button's **fill** (`white` at alpha 0.45), and the bar behind it is white, so the fill
change cannot be seen. The glyph is drawn from `palette.icon` (`#3f4247`) at full strength
for all four (`topbar.rs:133-137`, `palette.rs:48`). The border stays `#dddddd` for all
four too.

The reference dims the mark itself: `crops-ref05-btns.png` shows the pencil and brush dark
and the bars and speaker clearly lighter. So the intent is right and the executed change is
invisible; a player sees four live-looking buttons, two of which do nothing — the "broken
button" this round meant to remove.

The only remaining cue is the mouse cursor shape (`Cursor::Default` on the inert pair), which
needs a hover the capture cannot show.

### 2. The battle sound button is a colour emoji — the only non-palette glyph in the app

`paused.png` and `team.png` (crop `crops/paused-btns.png`, `crops/team-btns.png`): the
speaker in the battle HUD is Apple's blue-and-black 🔊 emoji, about 30 px across in a 34 px
circle, touching the ring and slightly right of centre. The play/pause mark beside it is a
monochrome ▶ / ‖.

`src/battle/chrome.rs:152-167` builds these two controls from text glyphs, `"\u{1F50A}"` /
`"\u{1F507}"` for sound and `"\u{23F8}"` / `"\u{25B6}"` for pause. The speaker code points
have no monochrome presentation in the body font, so the renderer falls back to the colour
emoji; the pause code points do not. The same control in the editor is a hand-drawn vector
speaker (`topbar.rs:160-190`), expressly because a font fallback once turned a glyph into
nonsense. The battle HUD re-introduces exactly that failure, in colour, on a white field
where it is the loudest object on the screen.

Same control, three inconsistencies: vector in the editor, emoji in the battle; inert in the
editor, live in the battle; dimmed in the editor, full strength in the battle.

### 3. The battle HUD shows two controls; the reference's `#controls` always carries four

`paused.png` has a pause button and a sound button at top right. The reference's own
template renders `#controls` with **erase, clear, pause and sound** whenever `ready`
(`docs/research/assets/1ba73cf.js`, the `#controls` block: `#erase`, `#clear`, `#pause`,
`#sound`), and `crops-ref05-btns.png` shows all four on the editor screen. `src/battle/view.rs:91`
calls `chrome::buttons`, which builds only `pause` and `sound` (`chrome.rs:152-167`).

No reference battle frame exists in `docs/research/screens/`, so this is a template-and-source
comparison rather than two pictures, but the template is unconditional: the reference does not
drop the pencil and brush when a battle starts.

### 4. Battle controls jump outward and shrink when the battle starts

On the editor the four buttons are right-aligned to the drawing area: the speaker's outer
edge is at content right, x ≈ 1122 of 1280 (`editor.png`, `crops/topright3-2x.png`). On the
battle they are right-aligned to the **window**: `src/battle/chrome.rs:154` computes
`x = viewport.0 - 14 - 34*2 - 8`, so the pair ends at 1258, ~11 px from the window edge
(`paused.png`, `crops/paused-btns.png`).

So entering a battle moves the controls ~136 px to the right (10.6 % of the window width) and
shrinks them 36 → 34 px (`ui/theme.rs:96` vs `chrome.rs:10`). The reference's controls are
fixed to one place on the page, so it has no such jump. This also makes the app's right margin
inconsistent: the counts panel and battle toggle stay at the content edge while the controls
sit outside it.

### 5. A battle with no units draws an empty counts panel as a 12 px ring in the corner

`terrain-field.png` has no units, and bottom-left there is a small hollow grey circle
(crop `crops/tf-corner3.png`). It is the counts panel: `src/battle/view.rs:84` always adds it,
and with zero rows `panel_height(0)` is 12, so a 12×12 rounded box with radius 10 paints as a
ring at `(14, 694)`.

Reachable: draw terrain only and start a battle, or pause a unit-less round. The editor guards
this state (`editor/chrome.rs:27-29` adds the panel only `if s.has_units()`); the battle does
not. It reads as a stray dot rather than as "no units", and it is the only mark in that corner.

### 6. The brush ring renders, but its fill is neutral, not the brush's colour

The ring now draws: `cursor.png`, `cursor-max.png`, `cursor-wall.png`. Measured across the
centre row at 2×, the outer diameters are 60, 644 and 484 px, i.e. **30, 322 and 242 logical
px** — matching the intended 28-ish default, 320 maximum and the wall tool's 0.75 factor
(240), within the 2 px stroke. The default ring is a very pale disc; at maximum size it is a
large near-white wash with a light grey outline.

The fill is `#f4f4f4` in all three, i.e. neutral. `src/editor/cursor.rs:74-84` hard-codes
`(0.12, 0.12, 0.14)` at 7 %, although its comment and PARITY row 75 say "brush colour at 7 %".
A blue brush and a red brush therefore produce the same grey disc; the reference tints it with
the brush colour. Subtle at 7 %, but it is the one thing the ring does show.

### 7. The moved palette can be dropped over the toolbar; the pictured position is clean

`moved-palette.png` puts the palette at (820, 90): it clears the top bar, the hint, the buttons
and the toggle, and reads well. Worth recording that this is not a guarantee: `clamp_panel_pos`
(`ui/layout.rs:47-52`) clamps only to the window edges, and the palette is layered after the top
bar (`editor/chrome.rs:18-26`), so a drag to y ≈ 0 would paint the panel over the four buttons
and the hint. Not pictured (no scene), so recorded as a reachable possibility from the code,
not a finding of the captures above.

### 8. Smaller things that read correctly

- **Team screen matches the reference.** `team.png` against `06-team-battle.png`: the red and
  blue pills with their dots, the dotted midline, the black-outlined red START and the
  bottom-right toggle all sit where the reference puts them. The held START is correct for
  team mode (`app.rs:110`, `started = !teams`).
- **Editor header matches except for the wordmark and the hint.** `editor.png` has the same centred hollow
  `BATTLE DRAW`, the same four-button group and the same bottom palette as
  `crops-ref05-head.png`; `NEAL.FUN` is deliberately gone (#49) — the one intended header
  difference.
- **The active-tab pill is not a divergence.** I nearly filed the light-blue box behind "Army"
  as ours-only; the reference has it too (`crops-ref05-tabs.png`), as well as the blue border on
  the selected chip (`#3378f5`, sampled through its antialias `#6f94dd` in `editor.png`).
- **Counts panel rows are right.** `terrain-editor.png` lists 39 Barrel, 37 Mines, 25 Wall,
  23 Tree, 22 Banana Peel, 17 Water, 17 Ice — those numbers are counts, not ids, and the two
  17s are two terrain types that happen to stamp the same number. Sorted heaviest first, as
  the reference does.
- **The debug `#stats` block is debug-only** and sits clear of everything (`stats.png`).
- **One header difference beyond the wordmark: the hint line.** Ours always draws
  `Drag to draw · …` under the title (`editor.png`); none of the six reference captures shows
  that line, so their header is title + buttons only (`crops-ref05-head.png`). The reference's
  template does contain `#hint` with this exact text, so this is a screenshot-versus-DOM
  disagreement rather than ours-only; recorded so nobody "fixes" a line that is in the bundle.

## Missing scenes (not guessed at)

- **Result screen**: no snap state exists. `SnapState` (`src/demo.rs:311-342`) has none, and
  `main.rs:38-50` lists the same set. The only route is `--demo-window=result`, which opens a
  window; that was not taken. So the whole result screen, not just its chart, is unseen.
- **Report chart and its hover crosshair/tip**: on the result screen, and the hover needs a
  pointer position (`ui/chart.rs:79`, `draw_hover` at `:212`), which a headless snap never has.
  The day's chart-hover change therefore has no picture from this pass.
- **Counts panel with eight brush types**: no scene draws more than seven. `terrain-editor.png`
  is exactly seven rows in the collapsed state, so `+N more` and `Show less`
  (`battle/hud.rs:101-122`) are unverified. One code observation for whoever adds the scene:
  the panel's top is fixed from `list_height(listed)` and the `+N more` text is added as an
  extra child, so the panel grows downward from that top — check the fold is not clipped by the
  window bottom before calling it done.
- **Running battle**: only stopped frames exist (paused, or team held at START). A live field
  is only reachable through a window.
- **Erase ring**: the three cursor scenes are all drawing states; the dashed red erase ring has
  no scene.

## Notes

- The *paused in the editor* state is snapshot-only. Space is deliberately unbound in the
  editor (`src/run_keys.rs:78-82`) and `back_to_editor` clears `paused` (`app.rs:177-181`), so
  no player path produces `paused-editor.png`. That capture therefore does show the pill over
  the hint line — the reference itself overlaps too (`#hint{top:46px}`, `#paused{top:52px}` in
  `1ba73cf.js`) — but it is not a player-visible defect, and PARITY row 98 describes a state
  nobody can reach.
- The traffic lights cannot appear in a headless snap: they are native window controls. The
  "back" half is verified from source only — `ui/topbar.rs:45-50` no longer hides them and the
  tests assert `has_controls()`, and the centred title clears the 67 pt leading edge the lights
  need.
- Every snap run printed `audio: stream error: A buffer underrun or overrun occurred.` in the
  console. It did not affect the picture, but the audio path does try to open a device in a
  headless capture.
