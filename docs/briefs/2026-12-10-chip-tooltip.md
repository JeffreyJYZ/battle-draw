# Brief: the palette has no hover tooltip

## The mismatch

The reference shows a tooltip when a chip is hovered, because the chip's name is hidden in the toolbar (`.tool-row .tool-name{display:none}`). `showTip` emits `{name, key, x, y}` where `x` is the chip's centre and `y` its top minus 7, and `key` is the digit that selects that slot when it is 1 to 9 (`docs/research/assets/1ba73cf.js`).

The markup is a `div.tool-tip.show` holding the unit name and a `kbd` with the digit. Its CSS, verbatim:

```
.tool-tip{background:#fff;border:1px solid var(--line);border-radius:8px;
  box-shadow:0 2px 8px rgba(0,0,0,.08);color:var(--ink);font-family:inherit;
  font-size:13px;font-weight:600;line-height:1.2;opacity:0;padding:4px 9px;
  pointer-events:none;position:fixed;transform:translate(-50%,-100%);transition:opacity .08s}
.tool-tip.show{opacity:1}
.tool-tip:after{background:#fff;border-bottom:1px solid var(--line);
  border-right:1px solid var(--line);bottom:-5px;content:"";height:8px;left:50%;
  position:absolute;transform:translateX(-50%) rotate(45deg);width:8px}
.tool-tip kbd{color:var(--muted);font-family:inherit;font-size:12px;font-weight:500;margin-left:6px}
```

We have nothing: hovering a chip changes the pointer and tells the player neither the unit's name nor the digit that picks it, so the only way to learn either is to click every chip.

## Goal

Hovering a chip shows that chip's name above it, with its digit when the slot is in 1..9, positioned at the chip's centre and 7 above its top, styled to the values above, and hidden again when the pointer leaves the chip.

Not while a battle runs or on the result: the reference's toolbar only exists in the drawing state, so match that.

## Proof

- A headless test for the three cases: hovering a chip whose slot is under 9 shows name and digit; a slot past 9 shows the name and no digit; leaving hides it.
- A capture with a hover applied, at 1280x720, reporting the tooltip's measured box and that its bottom sits 7 above the chip's top and its centre on the chip's centre, compared with the reference's own numbers.
- The tooltip must not take the pointer: a click at its position still reaches the canvas or the chip beneath it.

## Files

`src/ui/palette.rs`, `src/ui/chip.rs`, `src/editor/` hover state, and a new test file of your own. Nothing in `src/sim/`, `src/audio/`, `src/battle/hud.rs`, `src/main.rs` unless a single wiring line is genuinely needed, and say why if so.

## Rules

`rg` never `grep`/`find`. No worktree. No GUI: `--snap` only. Keep the tree compiling and wire any new test module last, once it builds. Do not edit `PARITY.md` or `docs/briefs/`.