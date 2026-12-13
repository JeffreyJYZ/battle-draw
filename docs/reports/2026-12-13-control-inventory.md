# Control inventory — 2026-12-13

Read-only. Sources: `src/run_keys.rs`, `src/editor/keys.rs`, `src/editor/pointer.rs`,
`src/ui/topbar.rs`, `src/ui/pills.rs`, `src/battle/chrome.rs`, `src/ui/result.rs`,
`src/editor/hint.rs`, `README.md` Controls, `PARITY.md` row 72.

## Visible controls that already exist

- Top strip (4 round icons, top-right of canvas): pencil (erase), brush (clear), two bars (inert
  on editor / pause on battle), speaker (mute). `src/ui/topbar.rs`.
- Palette tabs and chips (bottom-centre), draggable panel: `src/ui/palette.rs`.
- Team battle toggle (bottom-right): `src/ui/pills.rs`.
- Start button (battle, held round only): `src/battle/chrome.rs::start_button`.
- Result screen: "New battle" and "Close" buttons: `src/ui/result.rs`.
- Paused pill (status only, not a button): `battle/chrome.rs::paused_pill`.

## Action table

| Action | Key | Screen | Visible control today? | Reference behaviour |
|---|---|---|---|---|
| Draw with brush | left drag | Editor | No (canvas gesture) | drag to draw |
| Erase circle | right drag | Editor | No (canvas gesture) | right-drag to erase |
| Erase mode toggle | E | Editor | Top strip pencil (toggle_erase_mode) | `#erase` button titled "Erase (E)" |
| Clear canvas | C | Editor | Top strip brush (clear) | clear |
| Cycle category | Tab (Shift back) | Editor | No | Tab cycles tabs |
| Select nth chip | 1-9 | Editor | Click chip | slot select |
| Resize brush | scroll wheel | Editor | No | scroll resizes |
| Team battle toggle | T | Editor | Bottom-right team toggle | toggle |
| Mute | M | Editor/Battle | Top strip speaker | M |
| Undo | U, Cmd-Z | Editor | No | none (invented, PARITY row 72) |
| Redo | R, Cmd-Y, Shift-Cmd-Z | Editor | No | none (invented) |
| Start battle | Enter | Editor | No | n/a (no editor screen in ref) |
| Pause/resume | Space | Battle | Top strip pause (live in battle) | Space |
| Release held round | Enter / Start | Battle | Start button (red, bottom) | Start (Enter) |
| Step one tick (paused) | . | Battle (paused) | No | step while paused |
| Toggle debug stats | backquote/~ | Battle | No | toggleStats (dev aid) |
| Erase from field | right drag | Battle (held) | No (canvas gesture) | eraseCircle |
| Back to editor | Escape | Battle | No | report gate |
| Back to editor | Escape | Result | No (button Close does same) | close report |
| New battle | Enter, R | Result | "New battle" button | New battle |
| Close | Escape | Result | "Close" button | Close |

## Missing controls, ranked by need without being told the key

1. Undo / Redo (U, R, Cmd-Z/Y) — invented feature, no reference, but a player cannot discover it. Highest need: a drawing mistake is the most common editor action. Suggested home: extend the top strip? Strip is fixed at 4 icons and tests assert count. Better: a small pair of icons inside the palette panel header or below the unit pill; or a 5th slot only if topbar constant changes (touches `src/ui/topbar.rs`, `src/ui/theme.rs` ICON_BTN_COUNT, layout::icon_rects). Needs new scene names: `icon-undo`, `icon-redo`.
2. Brush size (scroll wheel) — no keyboard-less path at all; scroll is mouse-only and not obvious on trackpad. Suggested home: a slider or +/- beside the unit pill, or a small control in the palette panel. Touches `src/ui/pills.rs` or `src/ui/palette.rs`, `src/editor/pointer.rs::on_wheel`.
3. Tab cycle (Tab) and chip select (1-9) — chips are already clickable, so chip select has a control. Tab cycle has none except the key; low need because tabs are clickable. Could add prev/next arrows on the palette tab row (`src/ui/palette.rs`).
4. Erase mode toggle — already has top strip pencil. OK.
5. Clear — already has top strip brush. OK.
6. Start battle (Enter) on editor — no button. Medium need: Enter is not advertised in the hint line. Suggested home: a "Start" button bottom-centre above the unit pill, or reuse the red Start button style from battle chrome. Touches `src/editor/chrome.rs`, `src/app.rs::start_battle`. New scene name `start`/`start-editor`.
7. Step one tick (.) while paused — dev-ish; low need. Could be a small button next to paused pill. Touches `src/battle/chrome.rs`, `run_keys::step_once`.
8. Debug stats toggle (backquote) — dev aid, not a player feature. Leave key-only; document or gate behind a flag.
9. Team battle toggle — already has bottom-right toggle. OK.
10. Pause — already has top strip (battle). OK.
11. Mute — already has top strip. OK.
12. Escape back to editor (battle/result) — result has "Close" button; battle has no button. Medium need. Suggested home: reuse top strip? Or a "Back" affordance. Could add to result-style actions row on battle? Risk layout. Touches `src/battle/chrome.rs` or `src/ui/topbar.rs`.
13. New battle on result — already has button. OK.

## Reference behaviour notes

- Undo/redo is invented (PARITY row 72); its control is a deliberate addition, not parity.
- Debug stats (`) is a dev affordance the reference has (`toggleStats`) but not a player control; no need to surface.
- Step (.) exists in reference `onKey` while paused; reference has no button for it either (key only). Keep as key-only or add small control.
- Erase mode has a reference button `#erase` titled "Erase (E)" — already wired to pencil.

## Where each new control could live (layout-safe)

- Top strip is fixed at 4 icons (`t::ICON_BTN_COUNT`, `layout::icon_rects`); adding a 5th changes a tested constant and the strip's flush-right geometry. Prefer not to disturb it.
- Palette panel header has room for small prev/next tab arrows and an undo/redo pair without changing the panel's outer rect.
- Bottom area: unit pill (bottom-left) and team toggle (bottom-right) leave the centre bottom free; a Start button or brush-size slider could sit there without colliding, matching battle's centred Start button (bottom 120).
- Battle: top strip already has pause/sound; Escape-back could be a small text link under the paused pill or a 5th icon only if strip count changes.
- Result: already has both actions as buttons.

## Files a control would touch

- Undo/redo buttons: `src/editor/chrome.rs` or `src/ui/palette.rs`, `src/editor/history.rs`, `src/editor/keys.rs` (already wired), new scene keys.
- Brush size: `src/editor/pointer.rs`, `src/ui/pills.rs` or `src/ui/palette.rs`.
- Start (editor): `src/editor/chrome.rs`, `src/app.rs`.
- Escape/back (battle): `src/battle/chrome.rs` or `src/ui/topbar.rs`.
- Step while paused: `src/battle/chrome.rs`, `src/run_keys.rs::step_once`.
- Tab prev/next: `src/ui/palette.rs`.
- Scene capture names: `icon-undo`, `icon-redo`, `start`, `step`, `back`, `tab-prev`, `tab-next`, `brush-size`.