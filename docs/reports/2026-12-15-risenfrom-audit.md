# 2026-12-15 — what `risenFrom` changes in the bundle that we ignore

Read-only audit. No source edits, no captures, no build. Bundle is `docs/research/assets/c3e6031.pretty.js`
(`c3:` line numbers below). Port facts read from `src/` at HEAD `2651245`.

## The field itself

`He(base, type, keep)` (`c3:5129-5173`) builds a risen def with `risenFrom: base.type` (`:5144`) on **both**
arms: the 11 keep kinds (`{...base, ...r}`, `:5148-5158`) and the 11 template kinds (`{...Ie.a, ...r}`,
`:5159-5172`). The def's own `name` is `"Zombie " + base.name` (`:5143`), but the UI naming helper ignores
that and returns `"Skeleton " + base.name` (`:18306-18309`). All 22 risen defs are registered at
`:5740-5786` through `Object(O.d)` (module 365's `d`), which is the registry line at `:10538`.

So `risenFrom` is a **lookup key**, not a stat source. `He` never reads a field through it. Its consumers
all resolve a risen type back to the corpse's original brush before choosing a sound, a name, a palette
entry, or a risen type for the next corpse.

## The six lookups

### 1. `c3:10538` — registry (`void 0 !== t.risenFrom && (l[t.risenFrom] = t.type)`)

- **Reader.** Registration `d(t)` fills `l`, module 365's export `b`: reverse map `base type -> risen type`.
  Consumed at `:18607` (`N`'s corpse gate `void 0 !== v.b[e.type[s]]`), `:18426`
  (`spawnUnit(v.b[e.type[b]], ...)` in the raise loop), and for infection at `:11043` / `:18021`
  (`infectType = f.b[u.type[e]]`).
- **Chooses.** Which risen type a base becomes, and whether a corpse/infected body is eligible at all.
  Only the 22 bases registered at `:5740-5786` have a risen type.
- **Reachable.** Yes. Every Necromancer raise and every zombifying infection depends on it.
- **Ours.** `rise()` (`src/sim/necromancer_raise.rs:100-153`) picks the def directly at `:121-122`
  (`keeps_body ? base_def : z_def`) and stores `z.risen_from = Some(base_def)` at `:130`. No production
  code reads it (only `src/visuals/tests/raise_body_tests.rs:45,56`). `raiseable()` (`:22-32`) has no
  equivalent of `:18607`'s "base has a risen type" gate. Infection always spawns the single Zombie def
  (`src/sim/specials_apply.rs:39-52`).
- **Gap: deliberate for type identity, mismatch for the eligibility gate.** One Zombie def and two
  faction teams cannot express per-kind risen types or an Undead faction (already in row 22). But the
  missing `v.b[type]` gate is a separate, reachable behaviour difference: our `raiseable()` accepts any
  dead, grounded, unclaimed, non-undead body, so a **Dragon, Piranha or Snake corpse can be raised here**
  and becomes a Zombie; in the bundle those bases have no risen def, so `N` rejects them. Loudest
  consequence is gameplay (a risen body appears where the bundle leaves a corpse), not audio.

### 2. `c3:7446` — sound `b` resolution in `L(kind, who, size, random, demand)` (`:7419-7451`)

- **Reader.** `b = c.c[e].risenFrom ?? e`; the paired `y = j(e)` (`:7451`) is the undead flag from the
  *actual* risen type's `look.undead`. `b` is used by nearly every brush-conditional arm: Shot (`:7454`),
  Hop (`:7492`), Hurt (`:7503-7511`), Charge (`:7517-7518`), Throw (`:7530-7532`), Flame (`:7537-7541`),
  Ignite (`:7544`), Strike (`:7563-7617`), Trample (`:7623-7631`) and Death (`:7637-7662`).
- **Chooses.** For a risen unit, the *base* brush decides the voice while `y` adds the undead branch.
  Loudest single case: a raised Sniper fires `shot-sniper` (`:7454`); a raised Giant strikes with
  `ape-smash` + `club` (`:7575-7580`, no zombie extra) and dies with `smash` + `giant` (`:7641-7642`).
- **Reachable.** Yes, on every sound a risen unit emits.
- **Ours.** `src/sim/voices.rs:20-26` builds `Who.brush` from `UNIT_DEFS[u.def].name`, not
  `u.risen_from`; `undead` comes from the unit flag (`:24`, set at `necromancer_raise.rs:129`), so the
  `y` half **is** matched. For the 11 keep kinds `u.def == base_def`, so the brush also matches the
  bundle's `b`. For the 11 template kinds `u.def == Zombie`, so the brush resolves to Zombie instead of
  the base. `Event::Shot` has no brush branch at all (`src/audio/route.rs:161` -> `Preset::Shot`,
  the shot-rifle row), and `Event::Throw` likewise (`route.rs:163` -> `Preset::Arrow`).
- **Gap: mismatch for template kinds; moot for the shot arm specifically.** Keep kinds match by
  construction. For a raised template Giant, our Strike is `Voice::ZombieBite`
  (`src/audio/route/arms_combat.rs:17-23`) instead of ape-smash + club, and our Death is `death` + zombie
  call (`src/audio/route/death.rs:56-62`) instead of smash + giant call. Both are loud and reachable:
  draw a Giant, let a Necromancer raise its corpse, then watch it fight and die. Raised Ninja/Grenadier
  `shuriken-throw`/`grenade-pin` (`:7530-7532`) are also absent, but so are they for a live Ninja,
  which is the accepted sound-set divergence in row 80. Raised Sniper `shot-sniper` is likewise moot:
  that voice does not exist in this port at all, so the risenFrom case adds nothing beyond row 80.

### 3. `c3:7805` — ambient zombie test (`j(t) && (c.c[t].risenFrom ?? t) !== Frog`)

- **Reader.** The `zombie` entry of the ambient sound table `F` (`~:7780-7810`). `listen()` counts
  matching live units into `y[t]` and picks one into `w[t]` (`:8600-8605`), then plays capped one-shots
  (`:8642-8659`).
- **Chooses.** A raised Frog (risenFrom = Frog) fails the zombie test, so it never emits the periodic
  zombie call. No risen-frog entry exists, so it simply stays quiet in that bed.
- **Reachable.** In the bundle yes, but it needs a risen Frog; this port has no Frog def.
- **Ours.** No per-unit ambient one-shots at all. The only held bed is the flame bed
  (`src/audio/beds.rs`, `MAX_FLAME_BEDS = 4`, driven by `voices::flame_beds`).
- **Gap: not applicable in this port.** No Frog brush and no ambient bed to drive. Moot.

### 4. `c3:8578` — ambient gallop count (`const b = c.c[o].risenFrom ?? o`)

- **Reader.** `listen()`'s live-unit loop (`:8572-8607`). `b` decides whether a charging unit counts as
  cavalry (`b === Cavalry || Horse || ApeCavalry`, `:8580-8584`); `m` then drives the `amb-gallop` bed
  gain `k(m / 5)` at `:8611`.
- **Chooses.** A raised Cavalry/ApeCavalry contributes to gallop even though its own type is a risen type.
- **Reachable.** In the bundle yes, when a raised rider charges.
- **Ours.** No `amb-gallop` bed (see 3). `who(u)` would resolve a keep Cavalry to `Brush::Cavalry`, but
  nothing consumes a cavalry count.
- **Gap: not applicable in this port.** No gallop bed. Moot. Adjacent already-matching detail: the
  event-driven `gallop` step (`src/audio/route/arms.rs:23`) does resolve a keep Cavalry correctly.

### 5. `c3:9737` — editor palette filter (`.filter(t => void 0 === t.risenFrom && !t.unpaintable)`)

- **Reader.** `kt()` (`:9733-9751`) builds the paint palette from all defs.
- **Chooses.** Excludes all 22 risen defs; only base kinds and terrain can be painted.
- **Reachable.** Editor only; a player cannot paint a risen unit in the bundle.
- **Ours.** `src/ui/palette/tabs.rs:56-59` builds chips from `data::BRUSHES` by category. `UNIT_DEFS`
  has no risen defs (one Zombie def), so nothing needs filtering.
- **Gap: match in outcome, not-applicable mechanism.** No player-visible difference. Moot. The
  bundle's hidden `Bosses` tab (`:9730`) is a separate palette divergence, not risenFrom-driven.

### 6. `c3:18307` — naming (`E(t) = "Skeleton ".concat(v.c[t.risenFrom ?? t].name)`)

- **Reader.** Exported as module 573's `g` (`:18275-18277`); called in the debug stats overlay
  (`:10468-10480`, `"skeleton <name>s <n>"`), in `Yt` (`:10504-10506`), and through other `Mt.g`
  consumers.
- **Chooses.** A risen unit is named for the corpse brush, prefixed `Skeleton`, with the def's own
  `Zombie X` name bypassed.
- **Reachable.** Yes: the stats overlay after any raise, and any type-name surface.
- **Ours.** `src/ui/result_report.rs:49` keys every tally by `u.def`; `src/ui/result_state.rs:172-178`
  (`brush_name`) returns the base brush name. There is no `Skeleton` string in `src/`. A raised Boar
  reads `Boar`; a raised template Giant reads `Zombie`.
- **Gap: mismatch, visible.** No risen-from naming exists anywhere in our port. Loudest example:
  raise a Boar, then open the result card or the stats overlay; the bundle shows a separate
  `skeleton boars` count, ours folds it into `Boar`.

## Verdict — ranked gaps worth fixing

1. **Raised Giant Strike and Death sound** (`c3:7446` via `:7575-7580`, `:7641-7642`). Loudest
   reachable audible gap. Trigger: Necromancer raises a Giant corpse (Giant is a template kind,
   `defs_table.rs:70-85` returns false) and the risen unit fights or dies. Bundle: ape-smash + club on
   strike, smash + giant call on death. Ours: `Voice::ZombieBite` (`arms_combat.rs:17-23`) and zombie
   call (`death.rs:56-62`). **Smallest fix:** in `voices::who()`, when `u.risen_from.is_some()` and the
   corpse def is one of the template kinds with a distinct sound arm (currently Giant, plus
   Necromancer for the default punch), report that base brush instead of `Brush::Zombie`. Keep
   `undead` as-is, so the paired `y` branch is preserved. One localized change, no new defs.
2. **Risen naming on the result card / stats** (`c3:18307`). Visible, deterministic, and cheap.
   **Smallest fix:** display-only. In `Report::from_battle` (`result_report.rs:43-70`), when a unit has
   `risen_from = Some(base)`, bucket its fielded/alive counts under a `Skeleton <base name>` row (key
   by base def id plus a risen flag) instead of `u.def`; leave defs and stats untouched. A text-only
   variant is prefixing the row name for risen-only rows.
3. **Missing corpse-type eligibility gate** (`c3:10538` via `:18607`). Gameplay-visible: our
   `raiseable()` (`necromancer_raise.rs:22-32`) can raise Dragon, Piranha and Snake corpses that the
   bundle cannot. **Smallest fix:** add a `has_risen_type(name)` predicate next to
   `keeps_body_on_raise` in `src/sim/defs_table.rs`, covering the 22 registered bases at
   `:5740-5786`, and check it in `raiseable()`. This is a scope decision, not a mechanical port:
   row 22 already accepts the one-Zombie-def model.
4. **Moot / no action:** raised Sniper `shot-sniper` and raised Ninja/Grenadier throw voices
   (`c3:7446`) — those voices are absent for live units too and row 80 accepts the sound-set
   divergence; ambient zombie test (`c3:7805`) and gallop bed (`c3:8578`) — no per-unit ambient beds
   or Frog brush in this port; palette filter (`c3:9737`) — no risen defs to filter, identical outcome.
   The `y`/undead half of `c3:7446` already matches via `unit.undead` -> `Who.undead`.

## Proposed row 22 text

> | 22 | differs | accepted divergence + two small gaps | the role gate, hop, wind-up, corpse rule and the
> `He` keep/template split agree for eleven kinds each. `risenFrom` is recorded on every raised unit
> (`sim/necromancer_raise.rs:130`) but read by no production code. In the bundle it resolves a risen
> unit back to its corpse brush for every sound arm (`c3:7446`), builds the base-to-risen reverse map
> used by the raise and infection gates (`:10538`, `:18607`, `:18426`), suppresses the zombie ambient
> for risen frogs (`:7805`), feeds the gallop bed (`:8578`), hides risen defs from the palette
> (`:9737`) and names them `Skeleton <base>` (`:18307`). Keep kinds match here because their `def`
> stays the base brush and `undead` is a per-unit flag. Template kinds resolve to Zombie instead of
> the base: a raised Giant strikes and dies with the zombie voices instead of smash/club/giant, and no
> raised unit is named `Skeleton X` on the result card or stats. One Zombie def and two faction teams
> still cannot express the bundle's per-kind risen types or separate Undead faction. The ambient
> lookups and palette filter are moot in this port (no ambient beds, no risen defs to hide), and the
> raised Sniper/Ninja/Grenadier voices are already covered by row 80. |
