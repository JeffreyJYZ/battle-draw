# 2026-12-18: twenty-sixth residual slice feasibility (read-only)

Implementation of `docs/briefs/2026-12-18-next-slice-feasibility-26.md`. One tree, no worktree.
Read-only: no production file, test, data, PARITY, AUDIO.md, brief or existing report edited. No
gate, test suite, build, capture, GUI launch, commit, push, sleep, polling loop or background shell.

## 0. Factual checks and errors found

1. Brief line 3 checks out. `git log -1` is `97b50c34156fa5094602c3a4355b9620c24b1244 fix:
   complete four remaining audio routing and key fixes` on branch `fix/audio-routing-keys`.
   `git log --oneline -40` shows `6a630ac Add remaining reachable bundle audio name rows (#182)`
   immediately before it. `git status --short` shows `M docs/reports/2026-12-14-hud-pass.md`,
   `?? crops/` and the new brief; none was touched.
2. PR #183 completed all four routing/key fixes. `src/audio/names.rs:54` has `COUNT = 36`, with
   `Flop`, `ArrowHit`, `HatOff`, `HitSolid` at `:91-94`, rows at `:330-357`, gates at `:435-442`
   and `Voice::gate()` arms at `:483-486`. `route.rs:175-185,237` names those voices and keys;
   `voice.rs:74-77,106-108` groups them. `PARITY.md:56` and `:141` record the landed change.
   Brief line 11 is satisfied; no bounded audio row/routing/key/gain/delay/silence defect remains
   among the 36 gated names or the direct arms audited in reports 22-25.
3. PARITY counts and brief line 28 are correct. `PARITY.md:11-18,22,48,52,54,56` gives 124 rows,
   81 match / 36 differs / 1 missing / 6 invented; of the 37 differs-or-missing rows, 23 accepted
   divergence / 10 accepted by the rule / 4 deliberate additions, Open none. Rows 4, 11, 28, 36,
   44, 58 are accepted divergence and 75/78 accepted by the rule (`:18`). Every candidate below
   is wording-only in row 80 (`PARITY.md:141`, section-3 clone `:197`).
4. **New factual error in report 24 §1(c) (line 38) and report 25 §1 (line 26).** They classify
   `throw`, `shuriken-throw` and `grenade-pin` as "no `Sfx` emitted" and therefore accepted or
   absent. For the Grenadier this is wrong: its grenade launch is live through
   `src/sim/attack_fire.rs:139-148`, which emits `Sfx::Launch` for every non-Archer, while the
   bundle's same action emits `Throw` at size 1 (`c3:5080`). There is no `Sfx::Throw` variant
   (`sfx.rs:10-81`, `catalog.rs:91-127`), so the port plays `shot-rifle` instead of the bundle's
   `grenade-pin` + `throw` two-layer arm (`c3:7214-7216`, `:7529-7533`). This is a live event-identity
   mismatch, not an inert name, and it is not recorded in PARITY or AUDIO.md as accepted.
5. Report 24's `hit-solid` error (its line 10 and line 36) remains in that file: it says three
   `T(e)` arms are reached with `Who::NONE`. Report 25 already disproved it; only `c3:7461`
   (`e < 0`) is live. No new error was found in report 25.
6. Brief line 13 leads re-verified: `rg -o 'Projectile \{' src --glob '*.rs'` is 63; no
   `deflect`, `wild` or `flinchAt` field exists; `Puff::ALL` has Dust/Splash/Steam/Trail only
   (`src/battle/effects/kinds.rs:11-26`), so wall Spark needs a new kind and draw arm; the
   WaterShock count stays an accepted deviation (`route/shock.rs:15-22`, `PARITY.md:197`).

## 1. Assessment

A bounded, code-reachable slice remains, and it is new: the Grenadier's launch is routed to the
wrong reference event. The bundle emits `Throw` for that action (`c3:5080`) and its `Throw` arm
(`c3:7529-7533`) names `grenade-pin` (`c3:7216` `v(0.2,1,3,0.06)`) and `throw`
(`c3:7214` `v(0.22,1,3)`, gain `min(1.4,n)`, rate `R(n)` at `:7416-7418`). The port emits
`Sfx::Launch` (`attack_fire.rs:143-148`), which routes to `Event::Shot`/`shot-rifle`
(`catalog.rs:97`, `route.rs:163-169`) at one unnamed layer, priority 4, volume 0.2645. Both
reference banks are non-empty (`AUDIO.md:76`), and the emitter already passes size 1, matching
`c3:5080`, so no state, asset, RNG draw or emitter magnitude moves. All 36 gated name rows and
every reachable direct arm are otherwise clean; name rows are exhausted, event identity is not.

Other live-but-silent Throw emitters exist but are follow-ons: the Giant's throw launch
(`giant_throw.rs:159,165-187`; bundle `c3:21441` size 2) and the `c3:17745` size-1.5 arm, whose
port mapping is not certain here. The Ninja's shuriken row (`c3:7215`, `:7530`) is **unreachable**:
`unit-stats.json` declares no projectile block for Ninja (`projectile_def.rs:1-19`), so no
ranged shot exists. `BowDraw` (`c3:7212`, `:22415`) is unreachable: no port archer volley timer
or `Sfx::BowDraw` exists. WaterShock's count fix is bounded but overrides an accepted choice.

## 2. Ranked next three candidate slices

### 1. Route a Grenadier's launch through the bundle's `Throw` arm (recommended)

- Bundle: emitter `c3:5080` (`Throw`, size 1); arm `c3:7529-7533`; rows `c3:7214` `throw
  v(0.22,1,3)` and `c3:7216` `grenade-pin v(0.2,1,3,0.06)`; `R(n)` at `c3:7416-7418`.
- Production: `src/audio/sfx.rs` (one `Throw` variant near `:16`); `catalog.rs:97` (map it to the
  existing `Event::Throw`); `attack_fire.rs:143-148` (emit it when `def.name == "Grenadier"`,
  keeping size 1 and `who`); `route.rs:178` (split `Throw` out of `Bow | BowDraw`, named layers
  `GrenadePin` gain 1 then `Throw` gain `(1.4*size).min(1.4)` rate `size_rate(size)`, both with
  `Key::Voice`); `voice.rs:12-78,106-108` (two variants, both `Preset::Arrow`); `names.rs:54,58-95,
  105-358,370-443,445-489` (`COUNT` 36 to 38, two `Id` rows, two `Rows` constants, two `gated(..,
  None, false, false)` entries, two `gate()` arms). No `delay.rs`, preset, sim RNG or digest change.
- Live change: a Grenadier's shot starts two named Arrow-family layers at priority 3, volumes 0.2
  and 0.22 with jitter 0.06/0.08, rate 1 at size 1, instead of one unnamed Shot layer at priority
  4 and volume 0.2645. Archer `Bow`, Sniper `shot-sniper`, every other gun's `shot-rifle`, layer
  counts elsewhere, emitter sizes and all sim paths stay unchanged.
- Tests: new `src/audio/tests/throw_rows.rs` asserting two layers, both named, priority 3, gains
  in `0.2*[0.85,1.15]` and `0.22*[0.85,1.15]` at size 1, and the `min(1.4,n)` / `R(n)` folds at
  sizes 0.5 and 1.5; new sim test mirroring `grenade_bounce_sound_tests.rs:48-53` to assert the
  recorded sound's `kind_name()` is `"Throw"` at size 1, not `"Launch"`. Update the stale control
  at `src/audio/tests/routing_key_rows.rs:134-139` (remove `Event::Throw` from the unnamed list;
  keep `Bow`, `BowDraw`) and add `Sfx::Throw` to the two pin lists in `src/audio/tests/coverage.rs:127-149,189-219`.
  Wire one `mod` after `src/audio.rs:480`.
- Fail-on-old: **compiles against `97b50c3`.** Tests name no new symbol: `Event::Throw`,
  `Brush::Grenadier`, `Key::Voice(_)`, `size_rate` and `sounds.kind_name()` all exist. On old code
  the layer count is 1, the layer is unnamed and the sim sound name is `"Launch"`; every control
  stays green. Red restores the seven production files byte-identically.

### 2. Give the Giant's throw launch its bundle `Throw` sound (follow-on)

- Bundle: `c3:21441` emits `Throw` at size 2 at the throw release; arm and rows as rank 1. Port:
  `src/sim/giant_throw.rs:159,165-187` has no sound; add one `Sfx::Throw` emission at size 2 at
  `launch()`, reusing rank 1's `Event::Throw` route (`b == Giant` takes the default `throw` arm).
- Live change: a Giant's thrown body gains one `throw` layer at priority 3, volume 0.22, gain
  `min(1.4,2)=1` and rate `size_rate(2)≈0.707`; hurl, swing, cooldown and RNG draws unchanged.
- Test: extend a Giant-throw sim test with the `kind_name()=="Throw"` / size-2 oracle; controls
  pin the no-sound carry and release phases. Fail-on-old compiles (`kind_name()` only) and is red
  on the missing emission. Blocked until rank 1 adds `Sfx::Throw`; do not parallelize.

### 3. Derive WaterShock's layer count from magnitude (bounded but needs owner approval)

- Bundle: `c3:7468` `min(8, 3 + floor(n/8))` with `n = size`; `route.rs:191` passes `random`, and
  `route/shock.rs:45-49` derives 3..=8 from that draw. `route/shock.rs:15-22` records the deviation
  with a rationale, so this overrides an accepted choice, not a plain correctness fix.
- Production: `water_shock(size, random)` with `(3 + (size/8.0) as usize).clamp(3,8)`, keeping the
  Park–Miller seed from `random`. Tests to rewrite: `tests/shock.rs:19-47,53-70`,
  `tests/shock_emit.rs:78-83`, `route/layer.rs:193`, `tests/params.rs:136`; fail-on-old compiles if
  tests drive `Event::WaterShock.route(Who::NONE, size, random, 0.0)` and assert layer count.
- Not dispatchable with rank 1: same `route.rs`, plus it needs the owner's word.

## 3. Recommendation

Dispatch **rank 1 alone**: one lane, one job, one writer. Ownership: `src/audio/sfx.rs`,
`src/audio/catalog.rs`, `src/audio/voice.rs`, `src/audio/names.rs`, `src/audio/route.rs:178`,
`src/sim/attack_fire.rs:143-148`, new `src/audio/tests/throw_rows.rs` plus one sim sound test,
`src/audio/tests/routing_key_rows.rs:134-139`, the two `coverage.rs` lists, one `mod` after
`src/audio.rs:480`, and the row-80 wording lines at `PARITY.md:141,197`. No second writer, no
worktree, no `delay.rs`, no `Projectile` field, no new preset, no capture and no `--snap-state`.
Line-cap estimate: `names.rs` 489 to about 501 (already over cap), `voice.rs` 132 to 135,
`route.rs` 263 to about 267, `sfx.rs` 82 to 84, `catalog.rs`/`attack_fire.rs` unchanged in length,
new test about 60-75 lines. Proof before any completion claim: a pinned red-then-green log with
the production files restored byte-identically for red; an unpiped full gate log from the
coordinator; and assertions that the Grenadier still spends one RNG draw per shot, keeps its
projectile, damage, `shots` stat and cooldown, that Archer `Bow` and every non-Grenadier `Shot`
keep their event, key, row and layer count, and that `BowDraw`/Ninja shuriken stay untouched.

## 4. Blockers and facts for the coordinator

- Confirm HEAD, branch and `git status --short` at dispatch. Never revert the HUD report edit,
  `crops/` or the briefs. PR #183 is still at this HEAD; branch from freshly merged `main` after
  it lands, and re-check `names.rs` `COUNT` before scheduling a `names.rs` writer.
- One lane runs no gate: targeted tests only; full gate and CI watch belong to the coordinator.
  Every CI mention carries its run URL. Ranks 1-3 all edit `route.rs` or `names.rs`, so serialize.
- Keep Spark, deflect, duck, full `alight`, rows 4/11/28/36/44/58/75/78 and the 94 silent or
  absent names out of this dispatch. Do not re-dispatch feasibility-25's four ranks: all landed.
- Cheapest larger phase if rank 1 is declined: the row-58 Barrel fuse table, cloned from the
  proven `mine_state.rs` pattern (`src/sim/world.rs:21-24,95`, `src/sim/blasts.rs:25-59,134-168`,
  `src/sim/snapshot_rebuild.rs`, new `src/sim/barrel_fuse_tests.rs`, about 120-160 lines). It is
  sim-only and needs no new render channel, unlike wall Spark (`Puff::ALL` at
  `src/battle/effects/kinds.rs:11-26` plus a draw arm and capture) or the 63-literal deflect field.
- All PARITY counts and buckets stay fixed; rank 1 changes only wording, not status or count.
  No gate, test suite, build or capture was run in this audit; no completion claim is made.

Report path: `docs/reports/2026-12-18-next-slice-feasibility-26.md`.
Summary: a new bounded slice remains. The Grenadier's grenade launch is live but emits
`Sfx::Launch` (`src/sim/attack_fire.rs:143-148`) where the bundle emits `Throw` (`c3:5080`), so it
plays one unnamed `shot-rifle` layer instead of `grenade-pin` + `throw` (`c3:7214-7216`,
`:7529-7533`). Route it with two named rows and a fail-on-old test that compiles against
`97b50c3`. Reports 24 and 25 wrongly treated those two names as inert; the Giant follow-on,
unreachable Ninja shuriken, missing BowDraw emitter and accepted WaterShock count stay separate.
