# 2026-12-13 — standing units' feet join the body

## What the reference does

`beanFeet` (`c3e6031.pretty.js:22213`) paints two ellipses (r (0.33, 0.2)) at rest centres
(-0.22, -0.18) and (0.42, -0.18), shifted by `footStep(ph) * (BEAN_REACH 0.75, lift 0.16)`.
`beanBody`'s ellipse (centre (0, -1.345), r (1.02, 1.125)) bottoms at y -0.22 at x 0, but at the
right boot's centre x 0.42 its bottom is y -0.32 against the boot's top y -0.38: a 0.06-radii kiss
at rest, and no overlap at all once a stride shifts a boot centre toward ±1.17, outside the body's
lower curve. So the reference's boots are attached only barely at rest and genuinely float beside
the body at stride extremes. This lane joins them anyway, per the brief and the prone standard:
the join is a recorded divergence from the reference's stride extremes, not a transcription fix.
The boot colour is the reference's own (`FEET`, `accents.ts`), and it is kept.

## The fix

`tools/geom/layers.ts` only (plus the regenerated geometry and the test module). When the feet
`min()` splits into `foot.0`/`foot.1`, a standing bean boot — an ellipse at (±0.42, -0.18) — now
marches together with a leg taper from (0, -1.0) to the boot's centre (ra 0.19, rb 0.15), inside
the boot's own layer: same accent, one marched loop, no extra layer. That placement is forced by
the budget — Roman already sits at MAX_OPS 23 / MAX_LAYERS 15, so a separate leg layer per foot
would bust both — and the leg therefore takes the boot colour rather than the prone legs'
body colour; the body painted over it (stage 3 over stage 0) hides everything above the body's
lower edge, so only the short joining segment below the body shows.

The hip is on the body's centre line, not above the boot: a striding foot is shifted up to
±0.75, and a hip above the boot shifts out of the body with it (the first version of this lane
drew exactly that — dark posts beside the torso in the capture). (0, -1.0) shifted ±0.75 stays
inside the body (half-width 0.93 at that height), so the leg angles out of the body at every
phase. The prone boots (centres at y -0.3) fail the standing test and keep the legs `poses.ts`
already gives them; `poses.ts` and `accents.ts` were not edited by this lane.

## Tests

New module `src/visuals/tests/standing_feet.rs` (197 lines, wired in `tests/layers.rs`),
rasterising painted fills on a feet-anchored grid like `sniper_prone.rs`:

- `a_standing_unit_is_one_connected_body` — Soldier, Sniper (standing), Roman and Mage at rest,
  both facings, paint exactly one 4-connected body. (The catalogue has no Warrior brush; Roman
  is the standing warrior bean.)
- `a_striding_soldier_is_one_connected_body` — Soldier at stride 1.0, phases 0, π, 0.7, 2.0, 4.0:
  still one body at the extremes where the detached boots showed in the brief's crop.
- `standing_boots_keep_their_colour` — `foot.0`/`foot.1` accents are `FEET`, each boot layer
  marched one loop reaching up to the hip, and a `FEET`-coloured fill covers each boot centre.
- `standing_feet_leave_rest_areas_unchanged` — rest entry areas pinned (Soldier 4.3868,
  Sniper 4.6479, Roman 5.5386, Mage 5.4437): the join rides in the boot layers only.

Targeted runs (no gate, per the brief): the four tests above pass; `sniper_prone` (4 tests),
`the_rim_never_takes_more_than_the_documented_ops` and
`drawing_5000_units_stays_within_its_op_budget` also pass (op and layer counts are unchanged).

The untouched-set test does not pass, and cannot pass unmodified: `kit_untouched.rs` hashes rest
layer loops, and the bean boot layers it lists (Soldier, Flamethrower, Sniper, Roman, Archer)
change by design here — it now fails first at Soldier (`0xf2ae071c`). It was already red on
Sniper before this lane, since its hash covers pose entry loops and the prone lane changed
those. The hashes for the five listed beans need re-recording when this lands; the test file
itself was not edited.

## Collateral against HEAD

Regenerated with `bun tools/geom/gen.ts` from the current tree. Against HEAD exactly these
brushes differ:

- Mine (10 beans, `foot.0`/`foot.1` layer loops only; entry loops and areas unchanged):
  Soldier, Flamethrower, Sniper, Roman (its `roman0`–`roman4` pose layers ride on the same
  standing feet), Grenadier, Archer, Ninja, Zombie (jaw pose layers likewise), Mage,
  Necromancer.
- Other lanes already in the tree before I started: Sniper's `prone` pose (sniper lane) and
  Cavalry's entry, `body` and `rider.boot` layers (cavalry lane). Nothing else moved.

## Capture

Rebuilt first (`cargo build`); binary mtime 20:15:04 is newer than `tools/geom/layers.ts`
(20:11:25) and `assets/data/unit-geometry.json` (20:13:04). Command:
`RUNE_OPEN_INACTIVE=1 target/debug/battle-draw --snap docs/research/captures/2026-12-13/standing-feet-bestiary.png --settle --snap-state=bestiary`.
Crop: `docs/research/captures/2026-12-13/crops/standing-feet/bestiary-soldiers-3x.png`.

Reading: the feet are attached. Every blue Soldier in the crop has its dark boots tucked under
the body with no white gap, and the front striding Soldier's legs angle out of the body's lower
sides down to its boots — joined at the hip and at the boot, where the brief's crop showed two
floating grey ovals. The green Zombies' pale feet join the same way. No detached boot remains
in the crop.
