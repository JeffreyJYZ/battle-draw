# 2026-12-18: twenty-second residual slice feasibility (read-only)

Implementation of `docs/briefs/2026-12-18-next-slice-feasibility-22.md`. One tree, no worktree.
Static/source analysis only. No source, test, data, PARITY, asset, brief or existing report was
edited; no gate, test suite, build, capture, commit, push, sleep or background shell was run.

## 0. Factual checks and errors found

1. Brief line 3 checks out. HEAD is `370235f` on `fix/name-row-gates`; `git merge-base --is-ancestor
   34a2f29 HEAD` succeeds, `HEAD^{tree}` equals `370235f^{tree}` (`2086bdab`), and `34a2f29^{tree}`
   is `3b8bbd15`. `gh pr view 179` gives `state=OPEN`, `headRefOid=370235f`, no merge commit, so
   "CI runs" is live and the production pin is the PR head, not a merge. `git status --short` shows
   `M docs/reports/2026-12-14-hud-pass.md`, `?? crops/`, `?? docs/briefs/…22.md`; none was touched.
2. **Feasibility-21 is fully superseded.** Its rank 1 (`Bounce`), rank 2 (`Raise`/`Teleport`) and
   rank 3 (`BulletHit`) are exactly PR #179, which is HEAD. `git diff 34a2f29 HEAD -- src/audio`
   shows the four rows, 16 gated names and two new tests landed. Its "dispatch rank 1 alone" and
   §1 "cheapest is grenade-bounce" are stale at this HEAD. No error in its bundle lines or its
   fail-on-old recipe at its own HEAD.
3. **New correctness finding, absent from PARITY and every prior report.** The bundle's Ignite arm
   names `boar-hit` with gain 1.1 (`c3:7548`, `l("boar-hit", 1.1)`), but
   `src/audio/route/arms.rs:116` pushes `Layer::new(Voice::BoarHit)` at the default gain 1.0. PR
   #179 did not touch `arms.rs`, so the mismatch survives at `370235f`. All other `l(...)` gain,
   rate and delay literals in `c3:7419-7698` match their port arms; this is the only literal left.
4. Brief line 13 leads re-verified as infrastructure or accepted: `Puff::ALL` has only Dust,
   Splash, Steam and Trail (`src/battle/effects/kinds.rs:11-26`), so wall Spark (`c3:6411-6420`)
   needs a new kind and draw arm; `rg` finds no `deflect`, `wild` or `flinch` in production, and
   `rg -o 'Projectile \{' src | wc -l` is 63, so deflect/duck/full-`alight` need a field on all 63
   literals; WaterShock's count stays accepted (`PARITY.md:143`, `:190`). Rows 4, 11, 28, 36 and 44
   are accepted divergence and 75/78 accepted by the rule (`PARITY.md:215-222`), as the brief says.
5. PARITY counts unchanged: `PARITY.md:11-18,22,48` gives 124 rows, 81 match / 36 differs / 1
   missing / 6 invented; of the 37 differs-or-missing rows, 23 accepted divergence / 10 accepted
   by the rule / 4 deliberate additions, Open none. No row, status, count or bucket may move.

## 1. Assessment

A bounded slice remains, and it is smaller than any feasibility-21 candidate. The exhaustive
`L()`/`l()` literal audit of `c3:7419-7698` yields one surviving production mismatch: the Boar's
Ignite `boar-hit` layer is 1.0 instead of 1.1. It needs one literal, no state, asset, channel or
RNG change, and the emitter exists (`src/sim/fire.rs:132-140` emits `Sfx::Ignite` from the burning
body's own brush via `voices::who`, so a kindled Boar reaches `arms::ignite`). Separately, many
reachable named voices still voice at their preset representative rather than their own bundle row
(`mixer.rs:126-139`): `boar-hit` `v(0.2,2,3,0.08)` at `c3:7230` against Roar `0.5/10/1/0.05`, and
`rat-bite` `v(0.14,2,2,0.12)` at `:7278` against Bite `0.3/6/2/0.08` are the cheapest audible
examples. PR #179 established that adding a no-budget gate row for such a name is a correctness
fix, so these rank below the literal fix but remain bounded.

## 2. Ranked next three candidate slices

### 1. Ignite's `boar-hit` gain must be 1.1 (recommended)

- Bundle: `c3:7542-7548`, `Ignite` returns `[t, l("boar-hit", 1.1)]` for a non-undead Boar; `t`
  keeps `min(1.2, 0.6+0.4n)` gain and `R(n)` rate (`:7543`).
- Production: `src/audio/route/arms.rs:108-124`, `ignite()`; line 116 becomes
  `n.push(&[Layer::new(Voice::BoarHit).gain(1.1)]);`. Nothing else in the function, `route.rs`,
  `voice.rs`, `names.rs`, sim, RNG or digest moves.
- Reach: `src/audio/catalog.rs:109` maps `Sfx::Ignite` to `Event::Ignite`; `src/sim/fire.rs:135-140`
  emits it on the first ignition with the victim's brush, so a burning Boar names `boar-hit`.
- Live change: a Boar's first ignition raises a 10% louder `boar-hit` layer on top of the empty
  `ignite` name; a person's `scream` arm, the Boar `Hurt` arm, gain fold, rate, delay, layer count,
  preset, key and every other event stay byte-identical. No audible change for non-Boar bodies.
- Tests: new `src/audio/tests/boar_ignite_gain.rs`. `Event::Ignite.route(Who::new(Brush::Boar),
  1.0, 0.5, 0.0).voices()` is one layer (`ignite` is an empty bank name and is dropped for a known
  brush), voice `Voice::BoarHit`, `gain == 1.1`; controls keep `Event::Ignite` with `Brush::Soldier`
  at draw 0.0 (one `Scream`), with draw 0.9 (silent), and `Event::Hurt` with `Brush::Boar` (one
  `BoarHit` at gain 1.2). Wire with `#[cfg(test)] #[path = "audio/tests/boar_ignite_gain.rs"] mod
  boar_ignite_gain;` at `src/audio.rs:464`.
- Fail-on-old: **compiles against `370235f`.** The test names no new symbol; `Event`, `Who`,
  `Brush`, `Voice` and `Layer::gain` exist. On old code only the `gain == 1.1` assertion goes red
  (1.0); every control stays green.
- PARITY: row 80 / row 4 wording only (`PARITY.md:133`, `:189`). No status, count or bucket moves.

### 2. Name `boar-hit` on its own row

- Bundle: `c3:7230` `boar-hit: v(0.2, 2, 3, 0.08)` = volume 0.2, max 2, priority 3, jitter 0.08;
  named at `:7511` (Hurt, gain `min(1.2,0.7+2n)`) and `:7548` (Ignite, gain 1.1).
- Production: `src/audio/names.rs` only: `COUNT` 16 -> 17, `Id::BoarHit`, `Rows::BOAR_HIT`, one
  `gated(Rows::BOAR_HIT, None, false, false)` in `GATES`, one `Voice::gate()` arm. `mixer.rs:126-139`
  then reads the new row instead of Roar's `0.5/10/1/0.05`.
- Reach: `arms.rs:61-62` (`Hurt`) and `:116` (`Ignite`); both emitters are live (`voices.rs:44-52`,
  `fire.rs:135-140`).
- Live change: a Boar's hurt and ignite calls start at priority 3, volume 0.2 and a two-start
  0.1 s window with jitter 0.08, instead of priority 10, volume 0.5, one start and jitter 0.05.
  Preset (`Roar`), gain folds, rate, delay, layer counts and every other name stay.
- Tests: new `src/audio/tests/boar_hit_name_row.rs`: `Event::Hurt` with `Who::new(Brush::Boar)`,
  size 1.0 and random 0.5 gives priority 3 and a gain in `0.2*1.2*[0.85,1.15]`; controls keep
  `GiantHit` at 5/0.25 and `Grunt` at 3/0.055. Compile against old code with no new symbol named.
- PARITY: rows 79/80 wording only. Queue after rank 1; the gain band above assumes rank 1 landed
  only if the test uses the `Hurt` path (fold 1.2), which is independent of it.

### 3. Name `rat-bite` on its own row

- Bundle: `c3:7278` `rat-bite: v(0.14, 2, 2, 0.12)`, named in Strike at `:7594`; Bite's
  representative is `gator-bite` `0.3/6/2/0.08` (`c3:7273`).
- Production: the same five edits in `src/audio/names.rs` (`COUNT` 17 -> 18 if rank 2 landed),
  no `route.rs` or `voice.rs` change.
- Reach: `src/audio/route/arms_combat.rs:53-59` names `Voice::RatBite` on every Rat strike; the
  optional `Rat` call is gated on the event draw (`random < 0.5`).
- Live change: a Rat's bite starts at priority 2, volume 0.14 and jitter 0.12 instead of 6/0.3/
  0.08; max window, Bite preset, gain, rate, delay and layer count stay.
- Tests: new `src/audio/tests/rat_bite_name_row.rs`: `Event::Strike` with `Who::new(Brush::Rat)`,
  size 1.0 and random 0.9 gives one layer at priority 2 and gain `0.14*[0.85,1.15]`; controls keep
  `Alligator`'s `GatorBite` at 6/0.3 and the Rat's optional call at random 0.0. Compiles on old code.
- PARITY: row 80 wording only. Same files as rank 2; serialize after it.

Cheapest larger phases if all three are declined: the `Rat` call row (`c3:7293`, 0.15/1/1/0.12
against Roar, about -10.5 dB) is the same `names.rs` edit; WaterShock magnitude-derived layer count
(`c3:7468`) overrides a recorded accepted choice (`PARITY.md:143`) and needs coordinator approval.
Spark, deflect, duck, full `alight`, rows 75/78 and the four accepted rows stay out of scope.

## 3. Recommendation

Dispatch **rank 1 alone**, one lane, one job. One writer owns `src/audio/route/arms.rs:116`, a new
`src/audio/tests/boar_ignite_gain.rs`, one test-module line at `src/audio.rs:464`, and the row-80 /
row-4 wording lines in `PARITY.md`. No second writer, no worktree, no `names.rs`, `voice.rs`,
`route.rs`, sim, emitter, RNG, `Projectile` field, asset, capture or `--snap-state`. Line-cap estimate:
`arms.rs` 124 unchanged, `audio.rs` 464 -> 466 (already over cap), new test about 35-45 lines,
`tests.rs` stays 199. Proof before any completion claim: a pinned red-then-green log with only
`arms.rs` restored byte-identically for red, an unpiped full gate log from the coordinator, and
assertions that the Boar `Ignite` gain is 1.1, the person `scream` gate and every other `l(...)`
literal, preset, key, layer count, gain fold, rate, delay, sim RNG and golden digest are unchanged.

## 4. Blockers and facts for the coordinator

- Confirm HEAD, branch and `git status --short` at dispatch. PR #179 is still OPEN at `370235f`;
  merge only after its own green CI. Never revert the HUD report edit, `crops/` or the briefs.
- One lane runs no gate: targeted tests only; full gate and CI watch belong to the coordinator.
- All three ranks are independent jobs. Ranks 2 and 3 edit the same `names.rs` `COUNT`, `Id`,
  `Rows`, `GATES` and `gate()` blocks, so serialize them; rank 1 touches only `arms.rs` and can run
  first or alongside a different-file lane, never two writers on one file.
- Do not re-dispatch feasibility-21's ranks 1-3: Bounce, Raise, Teleport and BulletHit are PR #179
  and already in this tree. Do not quote its "cheapest is grenade-bounce" line.
- PARITY counts and buckets are fixed: 124 rows, 81/36/1/6; buckets 23/10/4 with Open none.
  Every candidate above is wording-only in PARITY.
- No gate, test suite, build or capture was run in this audit; no completion claim is made.

Report path: `docs/reports/2026-12-18-next-slice-feasibility-22.md`.
Summary: one bounded slice remains and it is new: `c3:7548` gives the Boar's Ignite `boar-hit`
layer gain 1.1, but `src/audio/route/arms.rs:116` uses 1.0. Fix one literal with a fail-on-old
test that compiles against `370235f`. Feasibility-21's three ranks are all PR #179 and superseded;
name-row gates for `boar-hit` and `rat-bite` are the cheapest follow-ons. No infrastructure slice is
justified here.
