# 2026-12-13 — the Necromancer's skull gets its sockets

## What the reference draws

`beanWeapon` shape 45 (`c3e6031.pretty.js:22213`, the raised-staff branch) paints the skull
in three steps, after the staff shank:

```glsl
float skull = smin(sdCircle(o - vec2(0.0, -0.05), 0.38), sdBox(o - vec2(0.02, 0.27), vec2(0.2, 0.12)) - 0.04, 0.1);
inked(acc, skull, SKULL, 0.07, aa);
vec3 eyes = mix(SOCKET, NECRO_EYE, raise);
for (int k = -1; k <= 1; k += 2) paint(acc, sdCircle(o - vec2(0.15 * float(k) + 0.04, -0.04), 0.1), eyes, aa);
paint(acc, max(max(abs(fract((o.x + 0.2) / 0.1) - 0.5) * 0.1 - 0.015, abs(o.y - 0.3) - 0.07), abs(o.x - 0.02) - 0.18), SOCKET, aa);
```

The dome and jaw were already transcribed (`staff.skull`); the two socket `paint()`s and the
teeth `paint()` after them were not, which is the white egg. At rest `raise` is 0, so `eyes`
is `SOCKET` (0.1, 0.06, 0.12), not the purple cast glow (that needs `raise > 0.05`, a cast
pose this rest geometry has never carried). The socket centres in the skull frame `o` are
(-0.11, -0.04) and (0.19, -0.04), r 0.1 each.

Deriving `o` in the port's frame from the parts already there: the dome at `o + (0, -0.05)`
and the jaw at `o + (0.02, 0.27)` give `o = [0.8879, -2.7401]`, which reproduces both
existing centres exactly (dome [0.8879, -2.7901], jaw [0.9079, -2.4701]). So the sockets
land at [0.7779, -2.7801] and [1.0779, -2.7801], just below the dome centre, inside the dome.

## What was added

- `tools/geom/shapes.ts`: two `staff.socket` circle ops (r 0.1 at the centres above), ink 0
  because the shader `paint()`s them and never inks them. The Necromancer note records them
  and the teeth omission below. Staff, skull placement and body unchanged.
- `tools/geom/accents.ts`: `SOCKET` (beside `SKULL`, same `:22213` constants block) and
  `Necromancer["staff.socket"]` at weapon stage, so the layer sorts after `staff.skull`,
  as the shader paints it.
- `assets/data/unit-geometry.json`: regenerated (`bun tools/geom/gen.ts`), never hand-edited.
- `src/visuals/desc.rs`: one line — `staff.socket` joins the `PartKind::Weapon` tags, so the
  sockets take the staff's sway lag with the skull instead of staying fixed while it moves.
  Outside the geom files, but the tag does not ride the staff without it.
- `src/visuals/tests/necromancer_skull.rs` (+ its `mod` line in `layers.rs`): the socket test.

Divergence, recorded rather than decorated: the teeth `paint()` (four bars 0.03 wide, every
0.1 across the jaw box, in SOCKET) is **not** carried. At unit scale a bar is
0.03 x 8.63 = 0.26 px, under the 0.55 px the draw keeps parts at, and the generator's
`bounds()` sampling (0.04 steps in `tools/geom/march.ts`) misses the leftmost bar entirely:
adding the four bars marched only three loops. The jaw silhouette already gives the jaw;
the sockets carry the read, as the brief expected. This is noted in the `shapes.ts` ops
comment and the brush note.

## Socket test

`necromancers_skull_has_two_dark_sockets_in_its_upper_half`:

- the `staff.socket` layer exists once, accent exactly SOCKET (0.1, 0.06, 0.12), luminance
  under half the SKULL fill's, ink 0;
- both its loops have centroids in the skull's upper half (above the skull bounding box
  midpoint), astride the centre-line (> 0.2 radii apart in x), each centroid inside the
  painted `staff.skull` loops;
- each loop is at least 0.55 px across at a unit radius of 8.63 (measured: 0.2 radii,
  about 1.7 px), so the pair survives at field scale, not only in the chip.

`necromancers_sockets_survive_at_unit_scale_and_ride_the_staff`: the built layer resolves
as `PartKind::Weapon`, clears the draw's extent gate, and a draw at exactly a unit radius
(quad 6 x 8.63) still paints a SOCKET fill.

Targeted runs only, no gate (another lane is in the tree): `cargo test --lib necromancer_skull`
2 passed; the neighbouring `kit_weapons` / `kit_untouched` / `layers_colour` filters
8 passed.

## Collateral

Regenerated JSON compared brush-by-brush against HEAD: **only Necromancer differs**. Its
entry (silhouette) loops are byte-identical to HEAD (the socket circles sit inside the
dome, so the union does not move), its layer list gains exactly `staff.socket` after
`staff.skull`, and the walk table is unchanged. No other brush moved, so the wall lane's
in-tree work did not leak into the geometry file. Necromancer is not one of the 23 brushes
in the untouched-set table (`kit_untouched.rs`), so nothing there needed re-recording; the
targeted run above confirms the set still passes byte-identical.

## Capture

Binary rebuilt before capturing and confirmed newer than every edited source
(`target/debug/battle-draw` 21:24:39 SGT; newest edit `necromancer_skull.rs` 21:24:04,
geometry JSON 21:23:19):

`RUNE_OPEN_INACTIVE=1 target/debug/battle-draw --snap docs/research/captures/2026-12-13/kit-field-necromancer-skull.png --settle --snap-state=kit-field`

Crop of the left Necromancer cluster, rectangle (0, 790, 540x360) of the 2560x1440 frame
at 2x: `docs/research/captures/2026-12-13/crops/kit-field/necromancer-skull-left.png`.

Reading it: yes, a skull at this scale. Each staff top is now a pale dome with two dark
sockets astride its centre (the reference's own asymmetric pair, offset right of the dome
centre), where before it was a blank egg. It reads as a face more than a detailed skull —
no teeth, no nasal hollow — which is also what the reference draws at unit size. In the
full frame the sockets are small dark dots but visible on the left cluster.
