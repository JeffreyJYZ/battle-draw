# 2026-12-13 — untouched-silhouette hashes re-recorded for the feet work

## Outcome

`src/visuals/tests/kit_untouched.rs`: five hashes re-recorded, eighteen controls kept
byte-identical, the 23-entry length assertion kept, and the doc comments updated to say
the table now pins each brush's silhouette after both the kit transcription and the feet
work, so a later regeneration that moves one of them fails here. No geometry was touched
and no gate was run (per the brief). The file stays at 119 lines.

## Hashes moved, and which change moved each

| Brush | Old | New | Moved by |
|---|---|---|---|
| Soldier | `0x44729c0a` | `0x93fae975` | standing leg taper |
| Flamethrower | `0x974c23f0` | `0x772eefff` | standing leg taper |
| Sniper | `0xffd72e9b` | `0x9d01a886` | both changes (see below) |
| Roman | `0x46162a47` | `0x1d8d1578` | standing leg taper |
| Archer | `0xff60ba1c` | `0x6f1f1cbd` | standing leg taper |

Attribution evidence, from comparing each brush entry in
`assets/data/unit-geometry.json` against HEAD (`jq` per brush, whole-entry and then
per top-level key):

- Soldier, Flamethrower and Archer: only the `layers` key differs from HEAD. Their
  `foot.0`/`foot.1` layer tags are unchanged, so the loops inside those layers changed,
  which is the standing leg taper marching from the body hip into each boot inside the
  boot's own layer.
- Roman: `layers` and every pose (`roman0` to `roman4`) differ, and each pose carries
  the same `foot.0`/`foot.1` layers. The standing-feet report records that Roman's pose
  layers ride on the same standing feet, so both diffs are the one taper change, not
  two changes.
- Sniper: `layers` and `poses` differ. The rest-layer diff is the standing taper (same
  shape as the other beans). The pose diff is only the `prone` pose: at HEAD its layer
  tags start at `body` with no boot layers, and now they start with `foot.0`, `foot.1`.
  That is the prone boots change, where one loose `min()`-tagged `feet` op split into
  `foot.0`/`foot.1` boot layers with body-coloured legs joined to them.

No brush outside the expected set moved. A temporary collect-all-mismatches version of
the test (restored afterwards) listed exactly these five, so no entry was re-recorded
on a guess and none is reported as a regression.

## Controls kept

The other eighteen entries are untouched since `7ec4d6d` and stay at their recorded
hashes: Boar, Rat, Ant, Ape, Alligator, Piranha, Snake, Cheetah, Slime, Giant, Dragon,
Wall, Water, Ice, Mines, Banana Peel, Barrel, Tree. That keeps unmoved entries in the
animal and mythical brushes and in terrain and props. The five re-recorded brushes were
the only army beans in the table, so that category now pins at its post-feet hashes and
still fails if a later regeneration moves any of them.

## Proof the test still guards

- `cargo test untouched_brushes_paint_byte_identical_silhouettes`: passes
  (1 passed, 0 failed), run again after restoring the deliberate error below.
- Deliberate-error check: Boar's recorded hash was changed locally from `0x69c2d7eb`
  to `0x69c2d7ec`. The test failed with `Boar painted loops changed under
  regeneration: 0x69c2d7eb`, naming the real hash against the wrong recorded one.
  The value was put back to `0x69c2d7eb` and the test passes again. The wrong value
  was never left in the file.

## Geometry diff summary against HEAD

Per-brush comparison of `assets/data/unit-geometry.json` against HEAD shows exactly
11 entries changed: Soldier, Flamethrower, Sniper, Roman, Grenadier, Archer, Cavalry,
Ninja, Zombie, Mage, Necromancer. Of these, the first four and Archer are the
re-recorded table entries above; Grenadier, Ninja, Zombie, Mage and Necromancer are
the other standing-feet beans (not in this table); Cavalry is the cavalry lane's own
entry and carry-in work. Nothing else moved, and this lane changed no geometry.

## Scope

Only `src/visuals/tests/kit_untouched.rs` changed in this lane, plus this report.
No commits, no pushes, no gate.
