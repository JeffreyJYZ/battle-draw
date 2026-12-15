# 2026-12-15: can Roman and Ninja carry the forearm inside the layer and op budgets?

Read-only lane. No source, JSON, PARITY, capture or build changes. All counts come from
`assets/data/unit-geometry.json` at HEAD (`0341190`) and the code cited below.

## 1. The caps and where they come from

`src/visuals/catalogue.rs:19` sets `MAX_LAYERS = 15`, `:25` sets `MAX_OPS = 23`. Their comments derive
the numbers from the reference's paint order: twelve bean parts plus a risen rot and the cage's two
layers reach fifteen fills, and the Roman reaches 23 ops with 15 fills and 8 inked loops. These are
**chosen generator invariants**, not renderer limits. `src/visuals/store.rs:74-98` leaks a `Vec` of
layers of any length into a `&'static [LayerDesc]`; `src/visuals/draw.rs:102` walks that slice. No
fixed-size layer array exists in the renderer. (`src/audio/route.rs:31` has a separate `MAX_LAYERS
= 8` for audio routes, unrelated.)

The invariants are enforced by `src/visuals/tests/layers_budget.rs:15-41`, `arm_layer.rs:54-71` and
`skeleton_bench.rs:53-58`, which count `1 + (ink > 0 ? loops.len() : 0)` per layer. For Roman and
Ninja every inked layer has exactly one loop, so that formula equals what the renderer actually
submits: `frame.rs:136-154` folds all loops of one layer into one `Path`, and `draw.rs:124-138` calls
`stroke_path` once per layer. No hidden op discount is available there.

## 2. Exact counts

Cost of the forearm, read from Soldier (same on Sniper, Grenadier, Archer, Mage, Necromancer):

- one layer: tag `arm`, stage 3, `accent [1,1,1]`, `blend 1`, `mul 0.8`;
- `ink 0.0873`, one loop (23 to 26 points), so **two ops** in the budget formula: one fill, one
  rim stroke. The rim is 0.75 px at a unit radius of 8.63 px.

Roman (15 layers, 23 ops, both caps hit). Ops per layer are `fill + strokes`:

| # | tag | stage | accent / blend / mul | ink | loops | ops |
| --- | --- | --- | --- | --- | --- | --- |
| 0 | `foot.0` | 0 | boots, 0 / 1 | 0.0873 | 1 | 2 |
| 1 | `foot.1` | 0 | boots, 0 / 1 | 0.0873 | 1 | 2 |
| 2 | `body` | 3 | body, 1 / 1 | 0.0873 | 1 | 2 |
| 3 | `skeleton` | 3 | body, 1 / 1, skeletal | 0 | 2 | 1 |
| 4 | `body.shade` | 3 | white, 0 / 1, gradient | 0 | 1 | 1 |
| 5 | `rot` | 3 | body, 1 / 0.72, undead | 0 | 2 | 1 |
| 6 | `eye` | 4 | ivory, 0 / 1 | 0 | 2 | 1 |
| 7 | `pupil` | 5 | ink, 0 / 1 | 0 | 2 | 1 |
| 8 | `crest` | 6 | red, 0 / 1 | 0.0873 | 1 | 2 |
| 9 | `helmet` | 6 | bronze, 0 / 1 | 0.0873 | 1 | 2 |
| 10 | `shield` | 7 | bronze, 0 / 1 | 0.0873 | 1 | 2 |
| 11 | `shield.face` | 7 | shield brown, 0 / 1 | 0 | 2 | 1 |
| 12 | `spear` | 7 | light wood, 0 / 1 | 0.06 | 1 | 2 |
| 13 | `spear.head` | 7 | steel, 0 / 1 | 0.04 | 1 | 2 |
| 14 | `skeleton.rim` | 8 | ink, 0 / 1, skeletal | 0 | 2 | 1 |

Ninja (15 layers, **22 ops**, not 23 as row 120 and `arm_layer.rs:5` say):

| # | tag | stage | accent / blend / mul | ink | loops | ops |
| --- | --- | --- | --- | --- | --- | --- |
| 0 | `foot.0` | 0 | boots, 0 / 1 | 0.0873 | 1 | 2 |
| 1 | `foot.1` | 0 | boots, 0 / 1 | 0.0873 | 1 | 2 |
| 2 | `body` | 3 | body, 1 / 1 | 0.0873 | 1 | 2 |
| 3 | `skeleton` | 3 | body, 1 / 1, skeletal | 0 | 1 | 1 |
| 4 | `body.shade` | 3 | white, 0 / 1, gradient | 0 | 1 | 1 |
| 5 | `rot` | 3 | body, 1 / 0.72, undead | 0 | 2 | 1 |
| 6 | `sash` | 3 | body, 1 / 0.62 | 0 | 1 | 1 |
| 7 | `eye` | 4 | ivory, 0 / 1 | 0 | 2 | 1 |
| 8 | `pupil` | 5 | ink, 0 / 1 | 0 | 2 | 1 |
| 9 | `headband.knot` | 6 | band red, 0 / 1 | 0.0873 | 1 | 2 |
| 10 | `headband.tails` | 6 | band red, 0 / 1 | 0.0873 | 1 | 2 |
| 11 | `katana.blade` | 7 | steel, 0 / 1 | 0.05 | 1 | 2 |
| 12 | `katana.grip` | 7 | grip, 0 / 0.6 | 0 | 1 | 1 |
| 13 | `katana.guard` | 7 | gunmetal, 0 / 1 | 0.04 | 1 | 2 |
| 14 | `skeleton.rim` | 8 | ink, 0 / 1, skeletal | 0 | 1 | 1 |

Adding the arm layer takes Roman to **16 layers / 25 ops** and Ninja to **16 layers / 24 ops**.
Roman must free one layer and two ops; Ninja must free one layer and one op beyond its single spare
op.

## 3. Candidate savings, each with its reason

1. **Merge `skeleton.rim` into `body` or `skeleton`.** Already rejected in
   `docs/reports/2026-12-14-arm-layer.md`: `rimPrim` (`tools/geom/skeleton.ts:124-131`) fills the
   ink band just outside each rib gap, not the cage's silhouette. Folding it into the cage changes
   the band to an outline. Also impossible without loop-level flags: `draw.rs:104` skips the cage
   layer when skeletal and `skeleton.rs:73-77` reads the cage's loops from that one layer. Reject.

2. **Merge Roman's `helmet` and `shield` (both bronze `[0.9294,0.6902,0.3137]`, `blend 0`, `mul
   1`, `ink 0.0873`).** Their marched loops are disjoint: helmet bbox x -1.02..1.02, y -2.53..-1.87;
   shield bbox x 0.44..1.06, y -1.63..0.04, so an even-odd union and one stroke would paint the
   same pixels, and the layer plus one op would be free. It still fails the no-change bar in
   motion: `desc.rs:45-59` gives `helmet` `PartKind::Hat` and `shield` `PartKind::Still`, and
   `draw.rs:119-121` applies that transform per layer. One layer cannot carry both sways. A
   per-loop part field would preserve the pixels, but that is a renderer change, not a data saving.

3. **Merge Ninja's `headband.knot` and `headband.tails` (same red, stage 6, ink 0.0873).** Freeing
   one layer and one op is the arithmetic that would make Ninja fit. The pixels are not preserved:
   `knot` is 0.0577 of its 0.0600 square radii inside `tails`, and `desc.rs:52,55` gives them
   different sways (`Tails` and `Hat`). Even with a shared transform, one even-odd path would cut
   the overlap as a hole, and a NonZero union would cover the 0.0023 square radii knot-only sliver
   that the later tails stroke currently paints over (about 0.17 px squared at unit scale). Reject
   against a strict pixel bar.

4. **Merge a foot pair.** Same accent and ink, one layer and one op saved. `walk.rs:41-49` gives
   `foot.0` and `foot.1` opposite limb phases; the loops overlap by 0.1373 square radii. Keeping
   the walk needs per-loop limb shifts and a fill-rule change. Reject as data-only.

5. **Merge `body` with `body.shade`, `body` with `sash`/`rot`, or `eye` with `pupil`.** Each pair
   needs two fills to keep its own colour (and the shade a gradient, `draw.rs:156-167`), so each
   saves a layer but no op. Roman needs two ops, Ninja one. These do not free enough even if a
   renderer extension carried both fills in one layer. `pupil` also becomes a NECRO_EYE pinprick
   in skeletal mode (`skeleton.rs:94-99`), so its fill cannot simply share a layer.

6. **Merge `pupil` with `skeleton.rim`.** Both are INK at `ink 0`, with disjoint bboxes, so the
   test's formula would count one op instead of two. The pixels do not match in skeletal mode:
   `skeleton::eye_colour` returns NECRO_EYE for `pupil` (`skeleton.rs:52-60`) and `body_fill`
   substitutes a pinprick path. Preserving that needs two conditional fills and loop-level
   colour/path flags, so it is not a real op saving under the renderer. Reject as data-only.

7. **Count only layers drawn in one motion state.** The static cap includes `rot` and both
   skeletal layers that are never live together (`draw.rs:103-118`). Drawn worst cases, counted
   with the same formula: Roman 14 layers / 22 ops (skeletal and risen), Ninja 14 layers / 21 ops.
   The arm would make Roman 15 / 24 and Ninja 15 / 23. This is a change to what the chosen cap
   means, not a pixel change. It would clear Ninja exactly; Roman would still be one op over and
   would need one of the renderer-level changes above. It also weakens a check that currently
   catches any generator regression in a never-combined layer.

8. **A default-valued op that draws nothing.** None found. Every counted inked layer here has one
   loop and `ink` at least 0.04, which is a 0.552 px rim at a unit radius of 8.63 px, above the
   `MIN_INK_PX = 0.3` gate in `frame.rs:164` and `draw.rs:125`. Every layer has at least 15 points,
   above the `< 3` skip at `draw.rs:108`. `merge()` in `tools/geom/layer_parts.ts:66-82` has
   already folded same-tag colour twins; none remain.

## 4. Verdict

**The exception stands under the current caps.** Roman needs one layer and two ops, Ninja one
layer and one net op. No data-only change preserves every pixel while freeing those ops: the one
geometrically clean merge (Roman's helmet and shield) changes the sway transform, and the two
arithmetically sufficient merges (Ninja's headband pair, the foot pairs) change overlapping ink
and loop motion. The caps are chosen, so a future lane could remove the exception by redefining
the budget to count only simultaneously drawn layers and adding loop-level part/colour/flag
support to the renderer, but that is a renderer and test redesign, not a saving at the current
geometry.

## 5. Proposed row 120 text

`| 120 | Forearm reads as a limb | differs | tools/geom/shapes.ts:94, tools/geom/accents.ts, tools/geom/layers.ts | the reference rigs no arm at all | deliberate: six of eight armed beans carry the forearm as its own body-tinted layer (mul 0.8, 0.0873-radii ink rim, 0.75 px at unit scale), costing one layer and two ops. Roman and Ninja are the named exceptions: Roman sits at 15 layers / 23 ops and Ninja at 15 layers / 22 ops against MAX_LAYERS 15 / MAX_OPS 23, so the arm would take them to 16 layers / 25 ops and 16 layers / 24 ops. The caps are chosen generator invariants, not renderer limits, but no pixel-preserving saving fits: skeleton.rim is the cage's internal band, Roman's helmet and shield share bronze but sway as Hat and Still, the Ninja's headband knot and tails sway as Hat and Tails and overlap, and body plus body.shade needs two fills so it saves no op (`docs/reports/2026-12-15-forearm-budget.md`). The exception stays. |`
