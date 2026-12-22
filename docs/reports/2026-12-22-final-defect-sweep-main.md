# Final app-wide defect sweep (read-only, current main)

Date 2026-12-22. Branch `verify/final-main` at `eac5270` (`origin/main`, PRs #199-#206 merged).
One tree, no worktree, strictly read-only: no build, test, gate, GUI launch, commit or push. Every
statement below comes from reading source, the bundle at `docs/research/assets/c3e6031.pretty.js`,
and the reports in `docs/reports/2026-12-22-*`.

## Tree state during the sweep

The shared checkout was switched by another session mid-sweep: it started on
`fix/warning-cleanup` (`ff3e31a`), briefly sat on an old local `main` (`07db6cf`, which predates the
whole 2026-12-22 wave), and is now on `verify/final-main` at `eac5270`. I did not switch branches.
`git diff origin/main ff3e31a -- src` is empty, so the source tree analysed is byte-identical to the
one the report cites; only `AGENTS.md` and report files moved between the two states.
Uncommitted in the checkout and not touched by me: `docs/reports/2026-12-14-hud-pass.md` (modified),
`crops/` (untracked), and the brief `docs/briefs/2026-12-22-final-defect-sweep-main.md` (untracked).

Confirmed on the current tree: Rune is pinned to `da9b4341d95dfff533f4285511b92c9caa18160b`
(`Cargo.toml:32`), `vendor/` no longer exists, and the warning cleanup is merged as `eac5270` (#206).

## Ranked findings

### 1. Roman formation front never wheels toward contact or intel after the first layout

`src/sim/formation_sync.rs:9-69` ports only the charge bookkeeping and the periodic re-layout. The
bundle's drilled-formation update continues past those with an object point, a wheel rate and a
marching flag (`c3e6031.pretty.js:5916-5953`):

- `objX/objY` is the contact point while `contactAge < 5`, else the intel centroid when
  `hasIntel`, else absent (`:5916-5921`).
- The front angle turns toward that object at `0.4 * dt` while in contact and `0.9 * dt` otherwise,
  through a `wheeling` hysteresis (`:5937-5949`).
- `marching` is set from the front/object angle and the distance (`:5951-5953`).

In this port `Cohort.front` is written only at the initial layout (`src/sim/formation.rs:83-88`) and
on charge release (`src/sim/formation_sync.rs:50-58`). `wheeling`, `marching`, `objX/objY` and the
pressure accumulators do not exist (`rg` over `src/` finds none of them). Consequence: a Roman
cohort's slot grid stays oriented to the PCA front from spawn, so after the cohort turns toward an
enemy the line still forms across the old direction, and the bundle's wheel-in-place behaviour never
happens. The 2026-12-22-roman-formation-fix report lists `:5912`, `:5915` but not `:5916-5953`, so
this is an unrecorded gap rather than a known divergence.

Related defect in the same block: `contact_age` is reset whenever any member merely holds a live
target (`src/sim/formation_sync.rs:21-41`), while the bundle resets it from `reportContact` on actual
contact (`:2850-2862`). A charging cohort whose members keep a target at range therefore never
releases `charging`, and `formation_delta` returns zero force while charging
(`src/sim/formation.rs:155-167`), so formation steering can stay off for the rest of an engagement.
The formation-review-fixes report records the reset rule as an approximation but not this effect.

Bounded fix: add `contact_x/contact_y`, `obj_x/obj_y`, `wheeling`, `marching` and the two pressure
smooths to `Cohort`; port `:5916-5953` into `sync_cohort_formations`; feed `contact_x/contact_y`
from the existing contact ring and reset `contact_age` only on real contact. About 50-80 lines plus
fields and tests. Impact: medium, the only drilled brush's line orientation and its charge lockout.

### 2. A wet Cavalry tramples in Engage instead of landing the bundle's single melee blow

`src/sim/cavalry.rs:49-51` sends a wet Cavalry within 380 px to `Engage`. `src/sim/step.rs:264-265`
then calls the generic `attack::attack` for `Engage`, and `src/sim/attack.rs:24-27` dispatches every
`Special::Toss` brush, Cavalry included, to `trample::run` and returns, without any wetness check.
The bundle's wet Engage branch walks at `walkSpeed` and, inside `radius + radius + 8`, calls the
ordinary melee `X`, not the trample (`c3e6031.pretty.js:15729-15743`). The port's own melee fallback
for slow or wet chargers exists only inside `cavalry::strike` (`src/sim/cavalry.rs:109-139`), and
`strike` runs only in `Charge` (`src/sim/step.rs:266-270`), which a wet Cavalry has already left.

Consequence: a wet Cavalry at contact still does the radial trample (area damage, toss, stun,
slowdown) on its cooldown, where the reference does one targeted blow. This is stronger than the
reference, not merely different. The cavalry-behavior-fix report states the bundle fact correctly but
its "Not ported" list does not disclose that the port tramples in Engage.

Bounded fix: in the Engage dispatch, route a wet Cavalry to the melee helper instead of
`attack::attack` (or make `attack::attack` branch on wetness for Toss brushes). About 5-15 lines and
a test. Impact: medium-high in water fights, a balance change.

### 3. Hit flash and body squash are read by snapshot index but written by world index

`Snapshot::rebuild` skips props, so `Snapshot::units` is a subset of `World::units`
(`src/sim/snapshot_rebuild.rs:26-46`; the hill is a prop and is pushed into `World::units` by
`src/sim/hill.rs:56-75`). The presentation arrays are indexed by world index:
`src/battle/effects/spawn.rs:171-178` writes `flash[i]` and `was_hp[i]` from `w.units[i]`, and
`squash::update` does the same. The field reads them with the snapshot index:
`src/battle/field.rs:140` (`flash_of(i)`), `:146` (`motion.get(i)`), `:155` (`squash_of(i)`), with
`i` from the depth order built over `snap.units` (`src/battle/view.rs:112-121`).

Consequence: once an AntHill exists before a unit in the world list (hills are seeded at setup, so
every later spawn such as a raised Zombie, a split Slime, an ant or a reserve soldier is after
them), that unit's flash and squash land one or more bodies earlier in the drawn order. The hill's
own slot is never drawn, and the intended unit never flashes. Cosmetic only, but it is a real
off-by-N in production that no test covers, because unit tests build snapshots without props.

Bounded fix: publish the world index on `SnapUnit`/`SnapMotion` and read effects by it, or keep an
index map from snapshot rows to world units. About 20-40 lines. Impact: low-medium, visible wrong
flash on newly spawned units.

### 4. The Cavalry trample hold is not refreshed by later hits

`src/sim/cavalry.rs:111-114` arms the hold only when `sub_state == 0`. The bundle's hold branch
re-runs the same trample gate every tick and re-arms `subState = 1` and the timer on every hit
returning above zero (`c3e6031.pretty.js:15713-15717`, base arm at `:15763-15766`). In the port a
Cavalry plowing through a crowd keeps its original 0.64-1.0 s hold and drops back to the normal
Charge goal mid-trample.

Bounded fix: drop the `sub_state == 0` guard and always refresh on `hits > 0`. One line plus a
test. Impact: low, a shorter hold than the reference.

### 5. Cohort layout runs on std trig, not the sim's deterministic libm

The rest of the simulation calls trig through `Det` (`src/sim/fmath.rs:32-40`, backed by `libm`),
which is what makes the golden trajectory identical across platforms
(`src/sim/determinism_tests.rs:1-12`). `layout_cohort` uses `f32::cos/sin/atan2` directly:
`src/sim/formation.rs:47-48`, `:50-51`, `:69`, `:72-74`, `:106-107`. Those values become slot
positions and then movement forces. The golden drawing has no Roman, so the golden test does not
cover this path, and a Roman battle can drift in the last bits between macOS and glibc.

Bounded fix: replace each call with the `Det` method. About 8 lines. Impact: low-medium
(cross-platform reproducibility only, no single-machine visible change).

### 6. `nearest_enemy` treats props differently with and without the spatial grid

`src/sim/combat.rs:21` excludes `v.is_prop()` in the no-grid path; `src/sim/combat.rs:57` in the grid
path checks only `alive` and `team`. Hills are live units with a team, so in a real battle (grid
built) a unit can acquire an enemy hill as its target, while every unit test without a grid can
never reproduce it. Whether a hill is a legal target is not settled here (I did not prove the
bundle's targeting filter either way), but the two paths of one function cannot both be right.

Bounded fix: decide the rule once and apply it in both paths; if hills are targetable, remove the
no-grid filter instead. A few lines and a grid-path test. Impact: low-medium.

## Verified clean

- **Warning cleanup** (`eac5270`): the diff is behaviour-preserving as claimed. `min(30).max(14)` to
  `clamp(14, 30)` only differs on NaN, and `trail` is finite by construction; the let chains keep
  the original order (the mine lookup still precedes the RNG draw in `projectile_arrow.rs`); the
  precision literals keep their bits (`43758.5453` and `43758.547` both round to `43758.546875` at
  f32, `259.604137` and `259.60413` to `259.6041259765625`); the `Lattice` argument reduction
  passes exactly the fields the returned `WaterUnion` stores.
- **Erase/cache work** (`97385ff`): `sweep::erase_drawing` skips the cut and the undo step when no
  circle reaches ink and carries untouched strokes byte-for-byte; `History::replace` keeps undo/redo
  semantics through `PartialEq`; `Cached::serves` requires both the key and slice equality, and the
  two cache tests genuinely construct a colliding key. `draw_stroke_at` reads only the brush colour
  and the palette canvas colour, so the key covering canvas colour is complete.
- **Formation layout** (`src/sim/formation.rs:11-149`): compared line by line against
  `c3e6031.pretty.js:3966-4049` (centroid, PCA, aspect gate, front choice, files, rotated sort, row
  slicing, slot grid, centering). It matches, including the `Math.round((k-x)/spacing)+1` files
  count. The only layout divergence is `brush_spacing` taken from `members[0]` where the bundle has
  a per-type cohort.
- **Spawn streams** (`src/sim/spawn.rs:112-269`): a segment's seed depends on stroke invariants
  (width, spacing, brush, first point, drawing index) plus that segment's two endpoints, so
  appending a tail point cannot move an earlier segment's draws, and two identical strokes at
  different indices differ. The recorded divergence from the bundle's single global stream is
  inherent to replaying a saved drawing.
- **Mood/face scope**: `face_part` matches only the tags `eye`/`pupil`/`rider.eye`/`rider.pupil`
  (`src/visuals/mood_marks.rs:88-105`), and the geometry file gives those exact tags only to the
  bean humanoids and the Cavalry rider; beasts use `eye.disc`/`eye.pupil`/`eye.brow`. The face-fix
  report's claim that it acts only on the bean face and the rider is therefore correct.
- **Plague overlay**: the structural mask (clip to the body fill, splice under later layers,
  radius shrink) is a recorded approximation of a per-pixel colour mask, not an unrecorded defect.
- **Panics and indexing** in the reviewed sim paths: units are never removed from `World::units`, so ids remain indices; the target reads I checked (`charge_goal`, `strike`, `attack`, `damage::apply`) guard or tolerate dead targets; grid index bounds are clamped consistently with `rebuild_grid`.
- **Rune migration**: the pin matches the re-pin report (`da9b4341`), `vendor/` is gone, and no source-level migration issue was found by reading.

## Accepted divergences, not defects

- Beast mood marks are placed at the bean head anchor. The face-fix report records this in section
  3 (Boar `(0.3,0.62)`, Rat `(0.85,0.25)`, Ape, Dragon, Ant, Giant, Cavalry offsets are missing).
- Daze stars, squint, brow tilt and the signature channel remain unpublished, all recorded.
- `naked` is always false in `Motion::from_snap` because no snapshot channel exists, recorded at
  `src/visuals/motion_from.rs:32`.
- The hold-offset `at` gap and the `slip`/`stagger` stride terms are recorded approximations.
- The aim channel is the steady-state `atan2` mirror of `facing`, not the bundle's look spring,
  recorded at `src/sim/snapshot_motion.rs:96-112`.

## Factual errors in earlier reports

- `2026-12-22-bugfix-diff-review.md` finding 9 says `2026-12-22-roman-formation-fix.md` has a stray
  trailing `EOF` and states `formation.rs` 189, `unit.rs` 229, `world.rs` 300 lines. The file on the
  current tree has no `EOF` token and states 199/231/247. Current source counts are
  `formation.rs` 199, `unit.rs` 235 and `world.rs` 256 (the last two grew again in the contact
  fix). The review's counts match no state of those files, and its `EOF` claim does not reproduce.
- `2026-12-22-cavalry-behavior-fix.md` describes wet Engage as the bundle's ordinary melee but does
  not disclose that the port tramples there (finding 2). Its "Not ported" list names only the wet
  Engage walk speed.
- The end-snapshot assertion in `src/sim/battle_tests_colony_econ.rs` was re-recorded 24 to 31 to 26
  within one day (`2026-12-22-bugfix-review-fixes.md`, then `2026-12-22-spawn-identity-fixes.md`)
  for unrelated feature changes. The hatch-gate assertions above it still hold, but an exact end
  snapshot of a 36,000-tick chaotic sim is not meaningful evidence and should not be treated as one.

## Limits

No build or test was run, so every "passes" reference above is to a report's recorded run, not a
re-measurement. Line numbers are from the tree at `eac5270`, whose `src` is byte-identical to the
one inspected. The checkout may move again while another lane works in it.
