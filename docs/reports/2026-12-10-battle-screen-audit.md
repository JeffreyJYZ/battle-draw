# Battle screen audit: controls that cannot act

Date: 2026-12-10
Scope: the battle screen and its chrome, the editor top bar, the result screen and the global key chain.
Method: read-only. No test run, no gate, no GUI launch (per the brief). Every line below was read from the tree at
the time of the audit; `git status` showed uncommitted edits in several of the files cited, so line numbers may move
under the lane that is editing them.

## Tree state, because it matters here

At read time the working tree carried uncommitted changes in exactly the files this audit needed:

- `src/editor/pointer.rs` and `src/ui/topbar.rs` are modified (another lane is mid-fix).
- `src/run_keys.rs`, `src/ui/battle_debug.rs`, `src/app.rs`, `src/editor/mod.rs` are modified.
- `src/editor/pointer_live_tests.rs` is untracked (new).
- `src/ui/hit_tests/controls.rs` and `geometry.rs` are committed and already cover several controls below.

Two consequences for reading this report:

1. The historical defects named in the brief are **still true at HEAD** and are being removed in the working tree.
   Where the two differ the finding says so.
2. Everything else is stated against the working tree as read. A finding that is fixed by the uncommitted edit
   says that, so nothing is reported as live twice.

## How each control was judged

The brief's rule, restated once: a control is fine only if its handler changes state that something the player sees
is built from, and that state reaches the screen in the same commit. Rune's default is to commit a taken handler
(`crates/rune/src/el/tx.rs`; `live_only` is opt-in), so an empty handler or a change to unread state is the failure,
not a missing `request_poll`. Reachability was judged with Rune's own rule: a pointer reaches an element only if it
is a hit target (something pressable, draggable, hoverable, or text); a full-window overlay with no handler does not
block the canvas under it, and a non-hit-target child of a `.window_drag()` band falls through to the band
(`crates/rune/src/el/layout/pointer.rs:6-9`, `:39-46`).

## What is already clean

- **The battle's pause and sound buttons act.** `src/battle/chrome.rs:152-200` wires both: pause sets `paused`, sound
  calls `toggle_mute()`, and the battle view reads both (`paused` drives the pill at `chrome.rs:130-149` and the
  play/pause glyph at `:158`; `muted` drives the speaker cross at `:163`). `src/ui/hit_tests/controls.rs:33-59`
  clicks both at three window sizes and asserts the pill, the glyph and the persisted mute. This is the pair that
  must not be reported as broken.
- **The pointer ring on the editor is fixed in the working tree.** At HEAD `src/editor/pointer.rs` called
  `tx.live_only()` in `on_drag`'s Down/Move/Up arms, in `on_move`/`set_cursor`, in `on_hover_change` and in
  `on_wheel`; the working tree removes all of them and the view rebuild now happens on the event. The new
  `src/editor/pointer_live_tests.rs` pins it by asserting a commit ran and no live-only event was taken.
- The editor's erase and clear buttons (`src/ui/topbar.rs:139-144`), the palette tabs, chips, hover tooltip and drag,
  the team toggle, the result's two action buttons and the stats block on the battle screen all act, and the tests
  that exist for them click through a real handler rather than only asserting an element exists.

## Findings, in the order a player meets them

### F1. The editor's speaker and pause icons are buttons with no action

- Where: `src/ui/topbar.rs:106` marks everything except `erase` and `clear` inert; the handler table at
  `src/ui/topbar.rs:138-146` is `"erase" => …, "clear" => …, _ => {}`.
- What the player does: clicks the speaker icon to mute, as the icon invites. Nothing happens. Press-and-drag over it
  starts a window drag, because the dimmed icon is not a hit target and the bar under it is the titlebar
  (`.window_drag()` at `src/ui/topbar.rs:64`); a double-press there is the OS titlebar's zoom/minimise. The same
  holds for the bars icon.
- What should happen: wire the speaker to `toggle_mute()` and draw the cross from `s.muted`, as the battle's speaker
  does. The state already exists and is persisted (`AppState::toggle_mute`, `src/app.rs:157-161`), and the top bar
  already knows how to draw the muted glyph (`src/ui/topbar.rs:134`, `glyph_shape(..., muted)`). But
  `src/editor/chrome.rs:18` calls `topbar::bar(viewport, false, s.erase_mode)` — the `muted` argument is a constant
  `false`, and `rg topbar::bar src` finds no other production caller, so the muted glyph can never draw on the
  editor. The only `true` callers are tests. For the bars icon, either wire it or drop `role("button")`/`label` so
  it is not announced as a control.
- Reference: `#controls` renders all four buttons (`1ba73cf.js`, CSS module `#controls`), `#pause` presses
  `togglePause`, `#sound` presses `toggleSound`, and `#sound[aria-pressed=false]` shows the muted colour with the
  `.cross` group in place of `.waves`.
- Reachable: every editor visit; the mute half is the one a player is most likely to try, since the hint line tells
  them "M to mute" and the icon is the visible affordance.
- Note on the in-flight fix: the working tree dims these two (alpha 0.45, `Cursor::Default`) and says so in a
  comment. That stops them looking live, but it does not make the speaker act, does not make it reflect `muted`,
  and leaves `role=button` in the tree. It is a mitigation, not the fix.

### F2. A paused battle leaves the editor paused, so the editor draws a PAUSED pill over a live drawing surface

- Where: `src/run_keys.rs:63-66` toggles `paused` on every screen; `src/app.rs:167-172` (`back_to_editor`) does not
  clear it; `src/editor/mod.rs:237-239` draws the pill whenever `paused`; `src/run.rs:24` returns before reading
  `paused` on any screen that is not the battle.
- What the player does: presses Space to pause a fight, then Escape to leave it (`src/run_keys.rs:147-153`), and lands
  on the editor with the dark PAUSED pill still up. Nothing on the editor honours it: the canvas still draws and
  erases, and no preview freezes. Space clears it.
- What should happen: `back_to_editor` should clear `paused` with the rest of the round state, and the editor should
  either honour the flag or not draw a status it cannot enter.
- Reference: Space calls `setPaused` on the live game (`1ba73cf.js` `onKey`; setter and `stepOnce` at
  `c3e6031.pretty.js:10392-10399`). The reference has no editor screen — one canvas is the game at all times — so a
  paused pill always described a frozen sim. The port's editor pill is a deliberate addition (PARITY row 98); the
  leak from a battle is not.
- Reachable: pause, then Escape. Also plain Space on the editor, where the pill claims a freeze that is not real.
  One more wrong state: the pause button is drawn on a held round too, but the held round is frozen regardless and
  `start_round` clears `paused` (`src/app.rs:63-73`), so a pause taken before Start is silently discarded.

### F3. The held field's eraser has no ring, and writes cursor state nothing draws

- Where: `src/ui/battle_debug.rs:19-33` attaches the held-field drag and a pointer-move handler; the move sets
  `s.editor.cursor` and calls `tx.live_only()`. `src/run_keys.rs:209-221` (`on_field_drag`) also sets
  `s.editor.cursor` on every non-release move.
- What the player does: in team mode, before Start, right-drags to erase. Ink and units do disappear, because
  `erase_field` cuts the drawing and frees the units. But no brush ring is drawn and the OS arrow stays, so the
  eraser is aimed blind.
- What should happen: the held field draws the same ring the editor does (`src/editor/cursor.rs`,
  `src/editor/mod.rs:207-208`). The reference hides the OS cursor over the game (`#game{cursor:none}`) and draws
  `#brush`, with `#brush.erasing` switching to a dashed red ring; that ring exists on the canvas at all times.
- Why this is also a "state nothing reads" finding: `s.editor.cursor` is written on every move of the held field and
  the battle view never reads it — `rg "cursor" src/battle` finds no reader. `tx.live_only()` is technically correct
  for the current view (nothing read changed), but only because the feature is missing. If the ring is added, that
  `live_only` becomes the exact defect the brief describes. Do both halves together.
- Reachable: team mode (the only held round) before Start. It is the only way to edit the field on the battle screen.
- Note: this is the one place where a missing view read and a `live_only` are coupled. Fixing the ring without
  removing `battle_debug.rs:31`'s `live_only` would ship a stale ring immediately.

### F4. C on a battle or result silently empties the drawing the next round is built from

- Where: `src/run_keys.rs:81-84` handles `c`/`C` in the global chain with no screen guard; `s.clear()` reaches
  `EditorFields::clear` (`src/editor/mod.rs:146-149`) through `Deref`; `start_battle` builds from
  `self.editor.drawing` (`src/app.rs:97-125`).
- What the player does: presses C during a fight (the hint line says "C to clear"), or presses C on the result card
  before New battle. On the battle screen nothing visible happens: the live world keeps its units and keeps
  fighting. On the result, the drawing behind the card is emptied. In both cases the drawing is gone. New battle /
  Rematch then builds an empty battle. With both sides empty, `check_win` never sets `done`, because the win needs
  `fielded[0] && fielded[1]` (`src/sim/battle_watch.rs:32-59`, guard at `:44`), so the round never reaches a result
  — the player sits on an empty field until they press Escape.
- What should happen: on Battle and Result, C must act on something the player can see, or be refused. The
  reference's C calls `e.clear()`, which is `sim.clear()` plus a re-hold (`c3e6031.pretty.js:10434-10435`), so the
  visible field empties at once. And while the report is open the reference's chain does nothing but Escape
  (`1ba73cf.js` `onKey`: `if(this.report)"Escape"===t.code&&(this.report=null);else …`). The port's result screen is
  the merged banner-plus-card, so it is always in the reference's "report open" state.
- Mitigation that exists: the clear is one undo step (`History::clear`, `src/editor/history.rs:82-88`), so U on the
  editor restores it. Nothing tells the player that, and U is not bound on the battle or result screens.
- Reachable: every battle and every result. This is the most damaging finding in the report.

### F5. The rest of the global chain still fires behind the result card

- Where: `src/run_keys.rs:56-123`. The only screen guard in `chain` is Escape on Result (`:58-61`); everything else
  runs before `additions`' per-screen match. `additions` adds only Escape on Battle (`:147-153`) and R on Result
  (`:156-160`).
- Keys that change state nothing on the result draws, or change hidden editor state:
  - E (`:85-89`) toggles `erase_mode`; the result view reads no erase state.
  - M (`:90-93`) mutes; the result screen has no speaker and no sound to mute.
  - Backquote (`:95-99`) opens the stats block; only `src/ui/battle_debug.rs:35-37` draws it, and only on Battle.
  - Tab (`:107-115`) and digits (`:116-121`) change `tab_index`/`selected_brush`; the palette is editor-only.
  - Space (`:63-66`) toggles `paused`; see F2.
- What should happen: gate the chain by screen the way the reference gates by `this.report`. On Result, only
  Escape, Enter (New battle) and R belong. Tab and the digits are defensible on the battle screen only if a palette
  is visible there — in the port it is not, so the selection changes with no target on screen. In the reference the
  toolbar is always rendered (one canvas), so the same keys always have a visible target; that is the difference.
- Reference: `1ba73cf.js` `onKey` — `if(this.report){Escape only} else if Space … else {KeyC, KeyE, KeyM,
  Backquote, Period, Tab, Digit}`.
- Reachable: every result; Tab and digits on every battle too.
- Note: `src/run_keys_tests_chain_toolbar.rs:10-24`, `:28-45`, `:65-79`, `:84-111`, `:133-149` deliberately assert
  these keys act on every screen, including the result. Those tests pass because they diff a state snapshot, which
  is the same blind spot the brief describes: they prove the state moved, not that anything the player sees did.

### F6. The HUD's "+N more" is a control in the reference and dead text here

- Where: `src/battle/hud.rs:70-77` draws `text(format!("+{} more", …))` when more than `MAX_ROWS` (`:15`) brushes
  are alive. Its element key is `count-more`; it carries no handler, no role and no cursor, and it is never replaced
  by a "Show less" control.
- What the player does: draws eight or more different brush types (there are 29 brushes across four tabs). The panel
  shows seven rows plus "+N more", and there is no way to see the rest for the rest of the round.
- What should happen: expand and collapse, as the reference does.
- Reference: `1ba73cf.js` `UnitCounts` renders `button.count-more`, `click: expanded=!expanded`, text
  `expanded?"Show less":"+N more"`, and `listed` returns `expanded ? order : order.slice(0,7)`. CSS gives it
  `cursor:pointer` and `pointer-events:auto` despite the panel's `pointer-events:none`.
- Reachable: any drawing with more than seven distinct brush types, on both the editor's counts pill and the battle
  panel. Common in a big drawing, not in a two-stroke test.

### F7. The report chart has lost the reference's hover crosshair and tooltip

- Where: `src/ui/result_card.rs:106-124` builds the plot as one `canvas(chart::draw(&layout))` with `role("image")`
  and no pointer handler.
- What the player does: moves the pointer over the plot expecting the reference's crosshair and per-sample readout.
  Nothing happens; the chart is a static image.
- What should happen: the reference's readout — a vertical cross, two dots, and a `.report-tip` with the time and
  both teams' counts.
- Reference: `1ba73cf.js` module 2201's `onHover` and `layOut`, the `.report-tip` block, and the transparent
  `<rect … on:{pointermove:t.onHover,pointerleave:…}>` over the plot.
- Reachable: every result. It is an interaction the reference has and the port cannot do, not a broken button — but
  it belongs in this audit because the chart is the largest interactive surface on the result screen.

### F8. Informed nit: Period is consumed even when it cannot step

- Where: `src/run_keys.rs:100-104`. The arm returns `true` after `step_once`, and `step_once` returns `false` when
  there is no paused, started, unfinished round (`:167-184`).
- Effect: on the editor, a held round, or the result, "." is swallowed. Nothing else binds ".", so there is no
  player-visible consequence, and the existing test asserts only that state does not move. Recorded so a future
  binding on "." is not surprised by the swallow.

## Item 3: handlers that change view state while calling `Tx::live_only`

The contract is `crates/rune/src/el/tx.rs:415-425`: `live_only` says the handler changed nothing the view reads; used
on state the view reads, it leaves the screen stale until the next commit, and debug builds print the handler.

- **Working tree: none of the historical `live_only` sites remain in `src/editor/pointer.rs`.** `rg live_only` over
  `src/` now returns exactly two calls, both checked below.
- `src/run_keys.rs:213` (held-field drag, Up phase): clears `s.editor.last_erase` and nothing else. `last_erase` is
  read only by `src/editor/sweep.rs:62-63`, on the next sweep, never by a view. Safe.
- `src/ui/battle_debug.rs:31` (held-field pointer move): writes `s.editor.cursor`, which no battle element reads.
  Safe *as written*, and that is exactly F3: the cursor is dead state because the ring is missing.
- **At HEAD the bug was broader than the brief names.** `src/editor/pointer.rs` called `live_only` in five places
  (the working tree removes them), and `src/run_keys.rs:221` (HEAD line) called it after `erase_field` — so a
  right-drag on the held field freed units in the world the field is drawn from and then skipped the rebuild.
  The working tree removes that call too. Neither fix is committed at the time of reading; if the uncommitted
  changes are dropped, every item in this bullet is live again, including a stale erased field.

## Verified to act, with the evidence

| Control | Where | Why it is fine |
|---|---|---|
| Battle Start | `src/battle/chrome.rs:52-75` | `on_press` calls `start_round`; the view draws it only while `!started`; `src/run_tests_start.rs:11-32` clicks it and asserts `started`. |
| Battle pause / sound | `src/battle/chrome.rs:152-200` | `on_press` sets `paused` / calls `toggle_mute`; the view reads both; `src/ui/hit_tests/controls.rs:33-59` clicks both at 3 sizes and asserts pill, glyph and pref writes. |
| Editor erase / clear | `src/ui/topbar.rs:139-144` | `on_press` calls `toggle_erase_mode` / `clear`; `hit_tests/controls.rs:10-29` clicks both and checks state and fill. |
| Palette tabs, chips, tooltip, drag | `src/ui/palette.rs:92-272` | handlers change `tab_index` / `selected_brush` / `hovered_chip` / `palette_pos`, all read by the view; the hit matrix clicks every chip and tab. |
| Team toggle | `src/ui/pills.rs:48-80` | `on_press` flips `team_battle`; the knob and the next battle read it; `hit_tests/chrome.rs:110-152` clicks both ways. |
| Result New battle / Close | `src/ui/result.rs:107-143` | `ResultAction::apply` calls `rematch` / `back_to_editor`; `hit_tests/controls.rs:85-99` clicks both. |
| Stats on a battle | `src/run_keys.rs:95-99` | toggles `debug_stats`; `battle_debug.rs:35-37` draws it on Battle. |
| Space / Enter / Period / M on a live battle | `src/run_keys.rs:63-79`, `:90-93`, `:100-104` | each changes state the battle view or the clock reads; covered by the chain suites. |

The two controls the brief was written about are therefore: pause and sound on the **battle** screen (fixed), and the
same two on the **editor** top bar (still empty, F1).

## Structural risks worth a note (not player-visible findings)

- **Two key tables.** `run_keys::chain` consumes C, E, M, Tab and the digits before `additions` can reach
  `src/editor/keys.rs`, so the editor's own C/E/Tab/digit branches are unreachable. A future change made only in
  `editor/keys.rs` will not reach the player; the player-visible surface is `run_keys.rs`.
- **The result screen is always "report open".** The reference gates its whole chain on `this.report`; the port
  merged the banner and the card, so any key not explicitly gated behaves like a key pressed on a field. That is
  the root of F4 and F5. If the merged screen stays, the gate has to be reproduced by `Screen::Result`, not by a
  `report` flag that does not exist.
- **`paused` is app-wide, not round-wide.** It survives `back_to_editor` (F2) and is only read by the battle loop and
  the two pills. Any new screen inherits it, and any new pill drawn from it will lie the same way.
- **`topbar::bar`'s `muted` parameter is dead in production.** One call site, a constant `false`
  (`src/editor/chrome.rs:18`). Tests pass `true`, which is why the glyph code looks exercised and the editor never
  shows a mute.

## Limits of this audit

- No test run and no gate, per the brief; the tree was being edited, so a run would have been stale. Conclusions
  about clicks are from Rune's hit-target rule and the drawn tree, not from a live window.
- No GUI and no capture. Visual claims (dimming, pill placement, absence of a ring) are read from the view code and
  the bundle CSS, not from a screenshot.
- Line numbers are as read. `git status` listed uncommitted edits in `src/ui/topbar.rs`, `src/editor/pointer.rs`,
  `src/run_keys.rs`, `src/ui/battle_debug.rs`, `src/app.rs` and `src/editor/mod.rs`; the anchors to re-grep are the
  function and key names (`inert`, `match *name`, `on_field_drag`, `live_only`, `onKey`, `count-more`).
