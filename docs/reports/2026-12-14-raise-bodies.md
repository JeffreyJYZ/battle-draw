# 2026-12-14 - a raised animal keeps its body

## The bundle's full raise mapping

Every risen type is built by `He(base, type, keep)` at `docs/research/assets/c3e6031.pretty.js:5129-5173`.
`r` at `:5140-5147` always sets `type`, `key`, `name`, `risenFrom: base.type`, `deepWalker: true`
and `waterPace: 0.6`. `o` at `:5131-5139` always sets `look.undead: true`, plus the zombie's colour
for the body, flee and charge tints and no aim line. The third argument selects the arm:

- `keep = true` (`:5148-5158`) returns `{...base, ...r, faction: Undead, infectable: false,
  intelligence: Mindless, mines: false, morale: zombie, look: o}`. The corpse's own silhouette, kit
  and all stats survive; only type/name/risenFrom/look/faction change.
- `keep = false` (`:5159-5172`) returns `{...Ie.a, ...r, radius, radiusJitter, mass, density,
  conductivity, deflects, maxHp: round(zombie.hp * base.hp / 100), shield, eyeShot, look: zombie
  gait and attack}`. The Zombie template supplies speed, kit and behaviour; the corpse supplies only
  physical fields and radius.

The complete registration list, read at `:5731-5786`:

| Keeps its own body (`!0`) | Takes the Zombie template |
|---|---|
| `ZombieBoar` `:5741` | `ZombieSoldier` `:5740` |
| `ZombieSlime` `:5747` | `ZombieFlamethrower` `:5742` |
| `ZombieCavalry` `:5751` | `ZombieSniper` `:5743` |
| `ZombieFrog` `:5757` | `ZombieRoman` `:5744` |
| `ZombieRat` `:5761` | `ZombieGrenadier` `:5745` |
| `ZombieAnt` `:5766` | `ZombieArcher` `:5746` |
| `ZombieSoldierAnt` `:5767` | `ZombieKnight` `:5752` |
| `ZombieApe` `:5769` | `ZombieMage` `:5756` |
| `ZombieApeCavalry` `:5771` | `ZombieGiant` `:5759` |
| `ZombieAlligator` `:5774` | `ZombieNecromancer` `:5782` |
| `ZombieCheetah` `:5786` | `ZombieNinja` `:5784` |

Both arms set `faction: Undead` (keep arm explicitly at `:5152`, template arm through `Ie.a`), carry
the corpse's radius and the skeleton bit (`skeleton[f] = 1`, `:18439`). Frog, ApeCavalry and Knight
have no brush in this port; they are still in the mapping table so the list is complete.

## Stats and `risenFrom`

No speed, hp or per-def field is read *through* `risenFrom` anywhere in the bundle. It is only a
reverse lookup key:

- `:10538` builds `l[risenFrom] = type`, the registry from source brush to risen brush.
- `:7446`, `:7805` and `:8578` map a risen unit back to its source brush to pick a sound.
- `:9737` excludes risen types from the editor's placeable palette.
- `:18307-18308` names a raised corpse `Skeleton <source name>`.

Stats come from the def itself. A keeping kind keeps base speed, hp and kit because it spreads
`...base`; a template kind reads `base.hp` once in the `maxHp` expression at `:5168`, directly from
the base def, not through `risenFrom`.

## Implementation

- `src/sim/defs_table.rs:59-85` adds `keeps_body_on_raise(name)`, the eleven keep names above with
  the registration line citations, every other risen type falling through to the template.
- `src/sim/unit.rs:168-171` adds two per-unit fields: `undead` and `risen_from: Option<usize>`.
  `src/sim/unit_mk.rs` and `src/sim/spawn_unit.rs` seed them (`undead` from the Zombie def, no
  risen source). `src/sim/unit_impl.rs` now reads `extracted_undead()` from the `undead` flag, not
  from `kind`, so a kept Boar body counts as undead for plague immunity, re-raise exclusion, shock,
  voices and the draw path. This is the "look follows the flag, not the def" hook.
- `src/sim/necromancer_raise.rs:100-147` chooses the def from the mapping. A keeping corpse spawns
  its own def with `undead`, `risen_from` and its own `max_hp`; a template corpse spawns the Zombie
  def with the Zombie template hp scaled by the corpse radius. Both get the corpse's radius,
  `skeleton`, the Necromancer's team (this port's Undead faction) and the `risen_from` def index.
- `src/visuals/draw.rs` needed no change: it already keys the milky disc, skipped pupil, naked tone,
  club and giant eye off `Motion::undead`, and `snapshot_rebuild`/`field` now publish the flag.
- `src/demo.rs` adds a Boar corpse on the right side of `risen-beasts`, so the scene actually raises
  a Boar beside a live one. `src/demo_tests.rs` and the `risen-beasts` scene comment drop the stale
  "every risen body carries the Zombie brush" wording.

## Tests on the production raise path

`src/visuals/tests/raise_body_tests.rs`, registered in `visuals/tests/layers.rs`, kills one corpse,
ticks the real Necromancer brain for 180 ticks and reads the risen unit and its snapshot row:

- `a_raised_boar_keeps_its_body_flag_and_radius`: Boar def, `undead`, corpse radius 13.44, base hp.
- `a_raised_rat_keeps_its_body_flag_and_radius`: Rat def, `undead`, corpse radius 4.6, base hp.
- `a_raised_soldier_takes_the_zombie_template`: Zombie def, radius 8.63, scaled template hp.
- `a_raised_giant_takes_the_zombie_template`: Zombie def, radius 20, scaled template hp.
- Every case also asserts `risen_from`, the skeleton bit, the Necromancer's team and the brush the
  renderer receives. The expected hp is computed from the def, never from the unit under test.
- `the_keep_list_matches_the_bundle_registration` pins all eleven keep names and all eleven
  template names.
- `the_risen_beasts_scene_raises_a_boar_with_its_own_body` proves the captured scene raises the Boar
  whose body is cropped below.

`src/visuals/tests/risen_eyes.rs` no longer asserts the defect (`every_undead_unit_uses_the_zombie_
brush...`). It now asserts the opposite on the real scene: `a_scene_raised_beast_keeps_its_own_brush_
and_undead_flag` finds an undead, skeletal Rat brush in `risen-beasts`. The three existing draw-path
tests still prove the milky disc, missing pupil and skeleton eye geometry at production scale.

## Capture verdict

Captured headless with `RUNE_OPEN_INACTIVE=1 cargo run --quiet -- --snap <path> --snap-state
risen-beasts --settle` (2560x1440), downscaled with `sips -z 720 1280` to exactly 1280x720.
Files under `docs/research/captures/2026-12-14/`:

- `risen-beasts-boar-raw.png` and `risen-beasts-boar-1x.png`, the whole field at 1x.
- `risen-beasts-raised-boar-1x-crop.png`, the raised Boar at world (832.8, 621.8): brown Boar
  silhouette with the skeleton rib overlay, a pale milky disc and no dark pupil.
- `risen-beasts-raised-boar-field-crop.png` and `risen-beasts-raised-boar-eye-zoom.png`, the same
  body from the 2560x1440 original and a zoom of its eye.
- `risen-beasts-live-boar-eye-1x-crop.png` and `risen-beasts-live-boar-eye-zoom.png`, a live Boar
  in the same field: same brown silhouette, ivory disc with a dark INK pupil, unchanged.

The 1x crop is small (a Boar's milky disc is about 3 px), so the eye verdict also uses the unscaled
2x pixels and a zoom. The live Boar's pupil is present and the raised Boar's is not, which is the
flag-driven branch the old raise made unreachable.

## PARITY corrections

- Row 22 moves `match` to `differs`: the gate, hop, wind-up and corpse rule agree, and the body
  mapping now follows `He`'s two arms, but one Zombie def and two faction teams cannot express the
  bundle's per-kind risen types or a separate Undead faction, and `risenFrom` is recorded without
  driving the sound, name and editor-palette lookups.
- Row 84 keeps `differs` only for the cage gaps (`rune::Shape` has no erase op). Its delta now says
  the undead beast disc and skipped pupil are reachable from the sim's raise, not latent.
- Counts: `match 91, differs 25, missing 1, invented 6`, 123 rows. Buckets: accepted divergence 13,
  accepted by the rule 8, deliberate additions 5, open 0, 26 differs-or-missing rows.

Script check (parse the tables and assert the summary against the rows and the buckets against the
differs/missing total): `PARITY rows=123 status={"match":91,"differs":25,"invented":6,"missing":1}
summary={"match":91,"differs":25,"missing":1,"invented":6}
buckets={"accepted divergence":13,"accepted by the rule":8,"deliberate addition":5}
bucketTotal=26`.

## Gate

`cargo fmt`, `cargo fmt --check` (FMT_OK), then one `scripts/gate.sh > /tmp/bd-raise-gate.log 2>&1`,
unpiped. `GATE_EXIT=0`. Every `test result:` line from `/tmp/bd-raise-gate.log`:

```
test result: ok. 1376 passed; 0 failed; 17 ignored; 0 measured; 0 filtered out; finished in 81.78s
test result: ok. 47 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 59.23s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

The first is the library unit tests (including the five raise-mapping tests and the replaced scene
test), the second the `src/main.rs` unit tests, the third doc tests. No commits and no pushes were
made.
