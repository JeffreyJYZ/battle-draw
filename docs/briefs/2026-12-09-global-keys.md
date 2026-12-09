# Brief: the reference has no per-screen key gating

## The evidence

The reference's whole keyboard surface is one handler (`docs/research/assets/1ba73cf.js`):

```js
onKey: function (t) {
  var e = this.game;
  if (e && !t.metaKey && !t.ctrlKey && !t.altKey)
    if (this.report) { "Escape" === t.code && (this.report = null) }
    else if ("Space" === t.code) { t.preventDefault(); e.setPaused(!e.paused) }
    else if (("Enter" === t.code || "NumpadEnter" === t.code) && e.holding) e.startRound()
    else if (("Enter" === t.code || "NumpadEnter" === t.code) && this.result) this.newBattle()
    else if ("KeyC" === t.code) this.clear()
    else if ("KeyE" === t.code) this.toggleEraser()
    else if ("KeyM" === t.code) this.toggleSound()
    else if ("Backquote" === t.code) this.toggleStats()
    else if ("Period" === t.code && e.paused) e.stepOnce()
    else if ("Tab" === t.code) { t.preventDefault(); toolbar.nextTab(t.shiftKey ? -1 : 1) }
    else if (/^Digit[1-9]$/.test(t.code)) toolbar.selectSlot(Number(t.code.slice(5)) - 1)
}
```

There is **one** global binding chain. Space, `C`, `E`, `M`, Backquote, Period, Tab and the digits are not gated by screen: they work on the editor, while a round is held, during a battle and on the result. Pressing `M` on the result mutes; pressing `Tab` there switches the palette tab; pressing `C` there clears the drawing.

Ours gates most of these per screen, so on the result and on the editor a dozen keys do nothing that the reference performs.

Your own matrix caught the visible half of it: `editor/hint.rs:12` prints the reference's line `Space to pause · M to mute` on the editor, and neither key is routed there.

## Goal

Replace the per-screen gating with the reference's chain, in this order, so the app behaves as the reference does on every screen:

1. On the result, `Escape` closes the report and nothing else.
2. `Space` toggles pause anywhere.
3. `Enter` starts the round when the field is held, and starts a new battle when a result is showing.
4. `C` clears, `E` toggles the eraser, `M` toggles mute, Backquote toggles stats.
5. `Period` steps once, only while paused.
6. `Tab` cycles the palette tab, reversed with Shift.
7. Digit 1-9 selects that slot of the open row.

Where a global key has no meaning on a screen (a digit selecting a slot while a battle runs), the reference still routes it and the toolbar acts on it, so match that rather than inventing a guard.

Keep our `Escape` on a live battle returning to the editor only if you can show it does not collide with the chain above; the reference has no such binding, so say plainly that it is an addition, or remove it if it fights the chain.

## Proof

Update the matrix so it asserts the reference's chain rather than our old gating: for each key, the state change on each screen, and that a key the reference ignores (a modifier-held key, or one not in the list) still changes nothing. Then show the same 20-field diff technique you already use, per screen.

## Files

`src/run.rs`, `src/run_keys.rs`, your `input_tests` files which moved to the bin side, and `src/editor/hint.rs` only if the hint needs a correction after the routing is right.

## Rules

`rg` never `grep`/`find`. No worktree. No GUI. Both `cargo test --lib` and `cargo test --bin battle-draw` must compile; report both counts. Quote the reference chain in your report, and say which of our bindings are additions.