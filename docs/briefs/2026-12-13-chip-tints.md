# 2026-12-13 — five chips wear the wrong colour because the tint throws the colour away

## Why

`docs/reports/2026-12-13-palette-glyphs.md` item 4 lists five brushes whose chip colour misidentifies
them: **Ape** (bright purple where the reference is dark grey), **Piranha** (solid blue where it is
grey and red), **Necromancer** (bright purple where it is near-black), **Rat** (orange-tan where it is
grey), **Flamethrower** (blue where it is black and red).

The cause is one function. `src/ui/chip/tint.rs::tint` keeps only the brush's **hue** and then forces
`TINT_SATURATION_HSL` and `TINT_VALUE`:

```rust
let (h, _, _) = rgb_to_hsl(brush_color);          // saturation and lightness discarded
let (r, g, b) = hsl_to_rgb((h, TINT_SATURATION_HSL, TINT_VALUE));
```

So a near-neutral brush is repainted at full palette saturation: the Ape's own colour is
`(92, 88, 98)` — a dark grey — and it comes out purple. That is also why the Ape's *silhouette* reads
fine while the chip does not.

## What to do

Make the tint preserve what makes each brush recognisable, while keeping the palette's one shared
value band so the chips still look like a set:

1. carry the brush's own saturation through, scaled rather than replaced — a near-grey stays near-grey,
   a colourful brush keeps its colour;
2. keep the palette's shared lightness so the row still reads as one family (the existing band test
   must keep passing);
3. re-derive the constant from the reference chips if the current `0.55` turns out to be the right
   value for a mid-saturation brush but wrong as a floor for greys — say which relationship you chose
   and why.

Check the five brushes against their reference crops (`crops/palette-glyphs/ref-02-animals.png`,
`ref-03-mythical.png`, `ref-01-landing-army.png`) and get each into its reference's colour family:
Ape dark grey, Piranha grey-and-red, Necromancer near-black, Rat grey, Flamethrower black-and-red.
Do not change any brush's stored colour in `src/data.rs` — the data is already right; the tint is what
loses it.

## Proof

- A test per brush: the painted chip's mean ink sits in the reference's colour family — grey means
  channel spread below a stated bound, near-black means value below a stated bound, and so on.
  Measure the painted bytes, not the input colour.
- A test that a known saturated brush (Soldier's blue, Orc's green) keeps its hue within a stated
  tolerance, so "make everything grey" cannot pass.
- A test that the whole row still sits in one value band (the existing chip test), so the palette does
  not become a patchwork.
- Rebuild, re-capture all four tabs, confirm the binary's mtime is newer than your files, and read the
  five chips against their reference crops.

## Rules

- Files you own: `src/ui/chip/tint.rs`, `src/ui/chip/tint_tests.rs`, `src/ui/chip/unit.rs` if the
  tint is applied there. **Do not** touch `src/data.rs` (the stored colours are correct),
  `src/ui/chip/terrain*.rs`, `src/demo.rs` or `src/main.rs`.
- 200-line cap with tests counted.
- One gate, unpiped, to a file: `nice -n 20 env CARGO_BUILD_JOBS=2 bash scripts/gate.sh >
  /tmp/bd-tint-gate.log 2>&1`. Report `GATE_EXIT` and every `test result:` line. Never pipe a test or
  gate run, never sleep-wait.
- No commits, no pushes.

## Report

`docs/reports/2026-12-13-chip-tints.md`: the relationship you chose between the brush's saturation and
the painted one, the five brushes' before/after colour families, the tests, and the captures.
