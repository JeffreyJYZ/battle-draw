# 2026-12-14 — contact shadow across five scenes at 1x

## Capture provenance

The debug binary was older than `src/battle/ground.rs` (20:29:23 versus 20:38:33), so I rebuilt it
with `cargo build --quiet`. The rebuilt binary is 20:51:59, newer than every source under `src/`.
All five stills came from that binary with `RUNE_OPEN_INACTIVE=1 target/debug/battle-draw --snap
<path> --settle --snap-state=<name>`. The 2560x1440 PNGs were downscaled with `sips -z 720 1280`
to exactly 1280x720 before any judgment. Frontmost app was `Brave Browser` before and after the
five launches, so no capture activated a window. Crops live under
`docs/research/captures/2026-12-14/shadow-scenes/`. No source file was edited, no gate was run and
nothing was committed or pushed.

## kit-field

Crops: `kit-grenadier-4x.png` (X265 Y165 W120 H80, 4x), `kit-ninja-mage-2x.png` (X250 Y260
W290 H125, 2x), `kit-necro-4x.png` (X35 Y425 W100 H95, 4x). Before and after counterparts of the
grenadier crop are `before-kit-grenadier-4x.png` and `after-kit-grenadier-4x.png` from
`shadow-before-1x.png` and `shadow-after-1x.png` at the same coordinates.

Every standing unit keeps a dark grey mark directly under its feet. There is no visible gap
between feet and shadow at 1x. The mark is a compact ellipse, not the wide faint wash of the
before capture, and it sits behind the body the same way the reference's mark does. The
Necromancer's mark is visibly wider than the Grenadier's, the Mage's and Ninja's marks are the
smallest, and none of the three clusters shows a uniform stamp. The after crop reads closer to the
reference's Soldier mark than the before crop. A still shows contact and per-brush size here; no
motion is needed.

## team-many

Crops: `team-crowd-2x.png` (X430 Y235 W430 H210, 2x) and `team-cavalry-3x.png` (X225 Y275
W175 H75, 3x). The before crowd crop `before-team-crowd-2x.png` uses the same coordinates on
`docs/research/captures/2026-12-14/katana-poses/team-many-1x.png`, captured before the shadow
change.

The narrow marks stay under their own bodies even in the densest centre. Adjacent marks do touch
where several bodies overlap, especially along the front edge of the pile, but the grey stays
confined to the feet and reads as several contacts, not as one free-floating bar. The before crop
has a continuous pale haze under the whole crowd, which is the bar-like reading the brief asks
about. The change removes it. A still can show this merge question directly; motion would only add
confirmation that the marks travel with their bodies, which the overlapping bodies in this still
already imply.

## bestiary

Crops: `bestiary-dragon-3x.png` (X220 Y140 W235 H110, 3x), `bestiary-soldier-3x.png` (X440 Y425
W420 H90, 3x), `bestiary-zombie-3x.png` (X500 Y350 W275 H95, 3x). The before dragon crop
`before-bestiary-dragon-3x.png` uses the same coordinates on
`shadow-bestiary-1x.png`; the after pair is `shadow-bestiary-after-1x.png`.

Big and small brushes keep proportional shadows. The Dragon ellipses are roughly twice the width
of the Soldier dabs, the Zombies sit between them, and the Alligators and Cavalry keep their own
narrow marks. This follows the code as well: `field.rs:194` sets a quad of `6 * radius`, and
`ground.rs:87` derives the shadow's half width from that quad, so the fixed 0.54 spread still
scales with body size. The right-hand Dragon and one Alligator are in mid-stride and show a small
gap between the lifted foot and the mark, about two or three pixels at 1x. The mark remains
directly below the body, so neither reads as floating. Before, the Dragons' shadows were wide
enough to merge with each other. The still shows the size ratio and the stride gap; motion would
be needed only to judge how the stride gap feels while the leg completes its swing.

## running-battle

Crops: `battle-cluster-3x.png` (X365 Y255 W245 H215, 3x), `battle-right-4x.png` (X790 Y340
W100 H105, 4x). The before crop `before-battle-cluster-3x.png` uses the same coordinates on
`katana-poses/running-battle-1x.png`, captured before the shadow change.

Bodies that overlap still sit on their own compact marks. In the right-hand crop the two front
Snipers' marks touch, but each stays under its own pair of feet. The before capture had a broad
grey pool under the same units that made them look slightly raised. After the change the grey is
local and the overlap reads as two grounded bodies. This is an overlap case a still can settle;
motion would only confirm the shadows do not lag behind a moving body.

## result

Crop: `result-field-2x.png` (X350 Y600 W590 H110, 2x), below and around the result card.

No unit is drawn in `result`, and no battlefield is visible behind the card, so there is no
contact shadow to judge. The only grey in the crop is the card's own drop shadow, which is a
different mark and is unchanged by this edit. A still of this state cannot show the question at
all. It needs a state with the battle still visible under the result overlay, which the current
`--snap-state` table does not provide.

## Four answers

1. **Contact.** Yes. At 1x every standing unit in kit-field, team-many, bestiary and
   running-battle still reads as attached to the ground. The mark is narrower and darker, but it
   remains directly under the feet. Two mid-stride poses in bestiary show a small gap that a still
   can show; whether that gap feels wrong in motion is the only part a still cannot settle.
2. **Crowd.** The marks stay separate under their own bodies in `team-many`. The densest core does
   merge a little along the front edge, but the grey belongs to the feet above it. The old wide
   marks were the ones that read as one bar. A still shows this.
3. **Per-brush.** Proportional. Dragon and Necromancer shadows are visibly wider than Soldier and
   Rat shadows, and the code scales the quad by radius before applying the fixed spread. A still
   shows the ratio; no motion needed.
4. **Worse than before.** No scene reads worse. kit-field, team-many, bestiary and running-battle
   all read as good as or better than their before captures, with tighter contact and less stray
   grey. `result` is unaffected because no unit is drawn there.

## Ranked observations

Ranked by how much a reader could mistake the mark, highest first.

| Rank | Observation | Still or motion |
| --- | --- | --- |
| 1 | `team-many` core: adjacent marks touch under overlapping bodies, but stay under their own feet and do not form a free bar. Before was worse. | Still shows it. Motion only confirms tracking. |
| 2 | `bestiary` mid-stride Dragon and Alligator: a two to three pixel gap between lifted foot and mark at 1x. | Still shows the gap. Motion needed for how the stride feels. |
| 3 | `running-battle` front Snipers: two compact marks touch under overlapping bodies. | Still shows it. Motion only confirms tracking. |
| 4 | `kit-field` and `bestiary` contact and brush-size ratio: every mark sits under its body and scales with it. | Still shows it. |
| 5 | `result`: no units on screen, so no contact shadow exists in that state. | Needs a snapshot state with units visible behind the card. |
