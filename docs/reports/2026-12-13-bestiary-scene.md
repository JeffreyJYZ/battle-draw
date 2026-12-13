# 2026-12-13 — the bestiary scene: one brush of every family on the field

Lane: `docs/briefs/2026-12-13-bestiary-scene.md`. Files changed: `src/demo.rs`,
`src/main.rs`, `src/demo_tests.rs` only. No drawing code touched.

## The scene

`--snap-state=bestiary` (registered in `SnapState`, in `snap_state`, as the
`bestiary` Rune scene in `src/main.rs`, and as `scene_bestiary` in `src/demo.rs`)
builds a mirrored mixed force with `AppState::headless()` and `app::stroke`, the
same seeded setup the other snap scenes use. Per side of the midline:

| Brush | Id | Category | Lane y | Stroke | Stamped |
|---|---|---|---|---|---|
| Dragon | 20 | Mythical (wide) | 165 | 105 long | 2 |
| Cavalry | 6 | Army (wide) | 260 | 80 long | 3 |
| Alligator | 12 | Animals (wide) | 355 | 75 long | 2 |
| Zombie | 16 | Mythical | 450 | 85 long | 6 |
| Soldier | 0 | Army | 545 | 85 long | 6 |
| Wall | 22 | Terrain | 85 | 120 long, top edge | row of stamps |
| Tree | 28 | Terrain | 640 | 120 long, bottom edge | 4 trees |

Left strokes run x 70 to 70+len; right strokes are drawn right-to-left from
x 1210 toward the midline, so their stamps face the enemy. Drawn left-to-right,
the right force spends the scene's three seconds turning around instead of
advancing, which the first capture showed. The battle then ticks three seconds
(180 ticks through `battle.tick`, the `scene_team_paused` pattern) and pauses.
Nothing is in contact at that point, so every brush fielded is still alive.

The merged counts panel carries five unit brushes, one row each, inside its
seven-row fold limit; the scene also pins the panel folded with
`set_expanded(false)`, as the counts-eight scenes do.

## Test

`bestiary_scene_fields_every_category_on_both_sides` in `src/demo_tests.rs`
drives the real builder through `snap_state(SnapState::Bestiary)` and asserts:

- the name parses, the state is paused, ticks ran, and the round is not done;
- per side (by stroke centroid against `MIDLINE_X`), the strokes drawn include
  at least one brush from each of Army, Animals, Mythical and Terrain, and each
  wide brush: Cavalry (6), Alligator (12), Dragon (20);
- a living unit of every fielded brush (Soldier, Cavalry, Alligator, Zombie,
  Dragon by `UNIT_DEFS[def].name`) stands on each side after the three seconds,
  and terrain stamps exist on both sides;
- the laid-out view (`ui::dump::dump`) contains the `paused` pill, the `counts`
  panel and one row per unit brush: `count-0`, `count-6`, `count-12`,
  `count-16`, `count-20`.

## Capture

Binary rebuilt first; `target/debug/battle-draw` mtime 2026-12-13 18:12:38,
newer than `src/demo.rs` (18:12:11), `src/demo_tests.rs` (18:11:18) and
`src/main.rs` (18:10:35). Capture at 18:13:06:

`RUNE_OPEN_INACTIVE=1 target/debug/battle-draw --snap docs/research/captures/2026-12-13/bestiary.png --settle --snap-state=bestiary`

Exit 0. Counts panel in the frame: 4 Dragon, 6 Cavalry, 4 Alligator,
12 Zombie, 12 Soldier.

## Reading at unit scale

The Dragon's folded wing is visible on the field, on all four Dragons. Two of
them carry it as a small darker-red patch lying flat on the back, scalloped
lower edge, two white claw tips on the top edge. The other two carry it turned
down over the flank as a larger membrane hanging over the rear torso. Neither
reads as a spread wing, which is correct at rest, and the individual wing
fingers do not resolve at unit scale: what reads is the darker folded shape
against the body, the scalloped edge and the claw tips. On the two Dragons
where it hangs over the flank it covers part of the torso behind it.

The Cavalry's rider is visible at unit scale. The grey helmet with its gold
knob sits clear of the yellow horse's back, and the raised lance crosses the
rider diagonally, so head, helmet and lance read as a rider even where the
horses overlap. The rider's torso is the horse's yellow, so torso and legs
merge into the horse body; the helmet and lance carry the read. The left
Cavalry, separated and mid-field, reads best. The right Cavalry cluster stayed
near the right edge through the three seconds and the three horses overlap,
though all three helmets and lances still separate.

Per family:

- Army: Soldier reads at the established small scale, blue bodies, helmets,
  rifles. Cavalry is the wide Army shape and reads wide next to it.
- Animals: the Alligators read as long low green bodies with raised eye bumps
  just behind the Zombie group at centre. They are the least separated family
  in the frame because the lanes converge toward the centre, but the long flat
  silhouette is distinct from every other brush present.
- Mythical: Zombie reads by its round green head and both arms held straight
  forward. Dragon reads largest on the field, roughly three Soldier widths.
- Terrain: the Wall rows at the top corners on both sides and the Tree rows at
  the bottom on both sides read at the same scale as the existing captures.
  The first capture had the left trees partly behind the counts panel; the
  tree strokes moved inward and the recapture shows both rows clear.

One behaviour worth recording: the right Cavalry did not advance in three
seconds even with its strokes drawn toward the midline, while the left
Cavalry crossed half the field. The right Dragons and Soldiers did move
inward. That asymmetry is sim behaviour, outside this lane's files, and it is
visible in the capture rather than hidden by a longer run.

## Gate

`nice -n 20 env CARGO_BUILD_JOBS=2 bash scripts/gate.sh > /tmp/bd-bestiary-gate.log 2>&1`

GATE_EXIT=0. Every `test result:` line:

- `test result: ok. 1297 passed; 0 failed; 17 ignored; 0 measured; 0 filtered out; finished in 94.17s`
- `test result: ok. 39 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 98.78s`
- `test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s`

Line counts: `src/demo.rs` 800, `src/demo_tests.rs` 345, `src/main.rs` 117.
Both large files were already over the 200 cap before this lane (748 and 269);
the additions are 52 and 76 lines and no restructuring was in scope. No
commits, no pushes.
