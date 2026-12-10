# Report: keys gated by the screen that can act on them

Date: 2026-12-10
Brief: `docs/briefs/2026-12-10-keys-gated-by-screen.md`
Audit: `docs/reports/2026-12-10-battle-screen-audit.md` (F2, F3, F4, F5)
Tree: `74a43cc` at dispatch; this report's tree also carries another lane's uncommitted `src/sim/`
work, which was not touched.

## What was wrong

`run_keys::chain` reproduced the reference's single handler on every screen, and the reference has
one screen. The port has three, so `C` cleared `editor.drawing` while a battle or the result card
was on top of it. Nothing visible changed, the player had no reason to stop pressing it, and the
next Rematch was built from no ink: both sides field nothing, `check_win` needs a side to have
fielded (`src/sim/battle_watch.rs:44`), so that round can never end.

The same lack of a gate left Space, `E`, Backquote, Tab and the digits changing hidden editor state
from the card, and the paused flag surviving `back_to_editor`, so the editor drew a `PAUSED` pill
over a surface that still drew and erased.

## The gate

The reference gates its whole chain on the report state (`1ba73cf.js`, `onKey`:
`if(this.report)"Escape"===t.code&&(this.report=null);else …`). This port merged the banner and the
report card into `Screen::Result`, so that screen is the "report open" state: only Escape acts
there. On the other two screens each key is taken only when its target is visible.

Reference line used: `1ba73cf.js` `onKey`, the `this.report` branch — with a report open only
Escape does anything (`else` branch gates every other key).

## Each key, before and after

| Key | Before | After |
|---|---|---|
| Escape | Result closed the card; Battle left the round (addition); editor inert | Unchanged |
| Space | Toggled `paused` on every screen, so the editor and the card could both be "paused" | Battle only (held or running); editor and card refuse it |
| Enter | Released a held round, rematched on the card, started a battle on the editor | Unchanged in behaviour; the card rematch now lives in `additions` because the card's gate refuses the reference chain |
| `C` | Cleared the drawing on every screen | Editor only; refused on Battle and Result, so hidden ink survives |
| `E` | Toggled erase mode on every screen | Editor only; the held field's only gesture is the secondary-button sweep, so an erase mode there armed nothing visible |
| `M` | Muted on every screen | Editor and live battle (both have a speaker target: the hint line and the battle's sound button); the card refuses it |
| `` ` `` / `~` | Toggled the stats block on every screen | Battle only; `#stats` is drawn only by `ui/battle_debug.rs` |
| `.` | Stepped a paused round; swallowed where it could not | Unchanged; with Space gated, only a battle can be paused |
| Tab / Shift-Tab | Cycled the palette on every screen | Editor only; no other screen draws a palette |
| `1`–`9` | Selected a palette slot on every screen | Editor only, same reason |
| `T`, `U`, `R`, Cmd-Z/Y | Editor only (already in `additions`) | Unchanged; `R` on the card still rematches |

## F2: the paused pill on the editor

`back_to_editor` now clears `paused` with the rest of the round state, and `finish_if_done` clears
it too (a paused `Period` step can be the tick that ends the round, and a pause must not outlive
its round). Space is battle-only, so input can no longer pause the editor. The editor still draws
a pill if `paused` is set programmatically (the `paused-editor` demo scene does exactly that), but
no player path reaches that state.

## F3: the held field's eraser ring

Chosen: **draw the ring**, not delete the cursor state. The reference draws `#brush` on the game
at all times (`1ba73cf.js`, `#game{cursor:none}`, `#brush.erasing` dashed red), and the held field
is the only place the battle screen accepts an edit, so a ring is what tells the player where a
drag will cut. `ui/battle_debug.rs` mounts a `brush-cursor` canvas built from the same `cursor`
the editor uses (`EditorFields::field_ring_shape`, the full-size eraser ring) while the round is
held, and `start_battle` hides the editor's stale ring so it does not appear at the last canvas
position. Because the ring reads `cursor`, the pointer-move handler can no longer call
`Tx::live_only`; that call is removed, which is the coupling the audit warned about.

## Proof

New `run_keys_tests_gate.rs`:

- `c_during_a_battle_leaves_a_round_that_can_end` — `C` on the battle is refused, Escape leaves,
  Enter rebuilds from the intact drawing, and the round reaches a result.
- `c_on_the_result_card_leaves_a_round_that_can_end` — `C` on the card is refused, `R` rematches,
  and the round reaches a result.
- `a_paused_battle_does_not_leak_the_pill_onto_the_editor` — pause, leave, no pill drawn, `paused`
  cleared.

Rewritten per-key gates in `run_keys_tests_chain.rs` and `run_keys_tests_chain_toolbar.rs` drive
each key on all four beds (editor, held battle, running battle, result) and assert an off-screen
press leaves both the drawing and the battle snapshot untouched while the same key still acts on
its home screen. `run_keys_tests_pointer_battle.rs` adds the ring test (commits, no live-only) and
the no-ring-on-a-running-round case. `run_tests_keys.rs` pins `E` to the editor.

## Gate

`nice -n 20 env CARGO_BUILD_JOBS=2 bash scripts/gate.sh` — **exit 101**, one lib test failed:

```
test result: FAILED. 1146 passed; 1 failed; 16 ignored; 0 measured; 0 filtered out; finished in 429.86s
```

- `ui::result_reconcile_tests::degenerate::a_very_long_battle_keeps_its_tally`
  (`src/ui/result_reconcile_degenerate_tests.rs:66`, "the long fixture ended early; it is meant to
  grind"). This is outside this brief's files and is sim pacing: the seed-23 seven-ranks-of-Giants
  fixture is authored to grind 9442 ticks and now resolves before the 130 s assert. The other lane
  is editing `src/sim/` in this tree; `crate::run::run_to_result` and every file this brief owns
  are unchanged in that path. Reported, not chased, per the dispatch note.

Because `cargo test` stops after the lib target, the binary target's input matrix did not run in
that gate. It was run separately, filtered to this brief's suites, against the same tree:

`nice -n 20 env CARGO_BUILD_JOBS=2 cargo test --bin battle-draw input_tests`
— **exit 0**, `test result: ok. 35 passed; 0 failed; 0 ignored; 0 measured; 1167 filtered out`.

That run also caught one own-file defect this change introduced: `escape_leaves_a_live_round`
did not allow the now-cleared `paused`. Fixed in `run_keys_tests_additions.rs`, with an assertion
that leaving a paused round clears the pause.

The full gate is expected to go green once `src/sim/` is idle and the long fixture is re-based to
the new pacing by its owner.
