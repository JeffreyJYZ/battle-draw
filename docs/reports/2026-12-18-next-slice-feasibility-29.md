# 2026-12-18: twenty-ninth residual slice feasibility (read-only)

Implementation of `docs/briefs/2026-12-18-next-slice-feasibility-29.md`. One tree, no worktree.
Static/source analysis only: no production file, test, data, PARITY, asset, brief or existing
report edited; no gate, test suite, build, capture, GUI launch, commit, push, sleep or background
shell. `c3` = `docs/research/assets/c3e6031.pretty.js`.

## 0. Factual checks and errors found

1. Brief line 3 checks out. `git log -1` is `04c888c fix: live peel slip emits Slip sound above
   bundle speed gate` on branch `fix/peel-slip-sound`; `gh pr view 186` is `state=OPEN`,
   `headRefOid=04c888c`, `mergeCommit=null`; `git log -1 origin/main` is `a99ec69 (#185)`.
   `git status --short` shows the HUD report edit, `crops/` and the new brief; none was touched.
2. Brief line 11 is satisfied. PR #186 landed the peel slip sound and `v = 20` gate
   (`src/audio/sfx.rs:85-88`, `catalog.rs:127`, `route.rs:254`, `sim/terrain_hazards.rs:174-182`,
   `sim/terrain_consts.rs:24-27`; `docs/reports/2026-12-18-peel-slip-sound.md`). Report 28's rank 1 is superseded, not wrong at its own HEAD.
3. **New correctness finding, and a factual error in
   `docs/reports/2026-12-15-sound-set-audit.md:148,173` (and the "inert" echo at
   `docs/reports/2026-12-17-next-slice-feasibility-16.md:24`).** Those lines call `IceCrack` and
   `IceBreak` "no `Sfx` variant ... currently silent" and "inert". They are live in this port:
   `IceField::harm` collects cracked/broken cell indices (`sim/terrain_ice_field.rs:28-31,:95-104`)
   with no production consumer (only a test reads `broken()`); the lists are never drained or
   cleared. The bundle emits one `IceCrack` from `cracked[0]` at `hp <= 0.4 ? 2 : 1`
   (`c3:6529-6538`) and one `IceBreak` at the broken centroid at `min(3, h/4)` (`c3:6540-6560`),
   from the same `harm` lists (`c3:1348-1376`). The port has both `Event`s
   (`audio/catalog.rs:25-26`) and both routes with the exact gain/rate folds
   (`audio/route.rs:234-241`) but no `Sfx` bridge, so the sound is missing. Both banks are non-empty
   (`AUDIO.md:74` ice-crack 3 variants, `:81` ice-break 1), so it is audible.
4. Brief line 13 leads re-verified: `rg -o 'Projectile \{' src --glob '*.rs' | wc -l` is 63; no
   `deflect`, `wild` or `flinchAt` field exists; `Puff::ALL` is Dust/Splash/Steam/Trail
   (`battle/effects/kinds.rs:11-26`), so wall Spark needs a new kind and draw arm. WaterShock's count
   stays the accepted deviation (`route/shock.rs:15-22`); row 28's ice-grip threshold (`c3:17086-17094`) stays a separate divergence from the peel gate.
5. PARITY and brief line 28 hold: 124 rows, 81 match / 36 differs / 1 missing / 6 invented; of the
   37 differs-or-missing rows, 23 accepted divergence / 10 by the rule / 4 additions, Open none (`PARITY.md:9-18,20-60`). Candidates below are wording-only there.

## 1. Assessment

Audio literal/name/routing/gain/delay rows are exhausted (reports 22-28, all landed). One new
bounded, code-reachable slice remains: the ice crack/break sound bridge above. It needs no new
state, preset, bank, RNG draw or render channel; the route arms and event identities already exist
and the sim already collects the trigger data. Rank 2 names those two voices with their bundle
gate rows; rank 3 (WaterShock count) is bounded but overrides an accepted choice. Everything else
on the brief's lead list is infrastructure or an accepted divergence.

## 2. Ranked next three candidate slices

### 1. Give ice crack/break their bundle sounds (recommended)

- Bundle: `c3:1348-1376` pushes cracked/broken cells; `c3:6529-6538` emits one `IceCrack` at the
  first cracked cell's centre, magnitude 2 when `hp <= 0.4` else 1; `c3:6540-6560` emits one
  `IceBreak` at the broken centroid, magnitude `min(3, h/4)`. Arms `c3:7485-7488` fold
  `1.2/0.9` vs `0.8/1.1` and `min(1.4,0.8+0.2n)`/`R(n)`; rows `c3:7304-7305`.
- Production: `sfx.rs:10-88` (two new variants after `:88`); `catalog.rs:91-128` (map them to the
  existing `Event::IceCrack`/`IceBreak` at `:25-26`); `route.rs:234-241` is already correct and
  stays untouched. `terrain_ice_field.rs:28-31,95-104` already collects the cells; add one
  `take_events()` method using `std::mem::take` to drain both lists. A new `sim/ice_events.rs`
  computes positions and magnitudes and calls `w.sounds.emit_source(Sfx::IceCrack / IceBreak,
  size, x, w.w, Who::NONE)`; wire one `#[path]` mod in `sim/mod.rs` and call
  `ice_events::tick(w)` at the end of `terrain_hazards::apply` (`terrain_hazards.rs:186-193`),
  which `battle.rs:129` calls each tick.
- Live change: a blast, stomp, Giant swing or flame that cracks a live ice cell starts one
  `Splash`-preset ice sound at the bundle's magnitude and x instead of silence, and a broken cell
  starts one `ice-break` sound. The lists are cleared each tick. Sim state, RNG, presets, gain/rate
  folds, every other event and the golden digest (`determinism_tests.rs:92-99` has no ice) stay
  unchanged. Flame cracks are drained one tick later (`battle.rs:140` runs after `:129`), an
  inaudible 60 Hz offset worth recording.
- Tests: new `sim/ice_crack_sound_tests.rs` drives `w.ice.harm(...)` then
  `terrain_hazards::apply(&mut w)` and asserts `w.sounds.kind_name()` is `"IceCrack"` at size 1
  above 0.4 and 2 at or below it, plus `"IceBreak"` at `min(3, h/4)` with the broken-centroid x, a
  no-harm control emitting nothing, and a second tick emitting nothing after the drain. Add both
  variants to the two `audio/tests/coverage.rs` lists (`:127-150`, `:191-224`).
- Fail-on-old: **compiles against `04c888c`.** Tests name no new symbol: `Event::IceCrack` exists,
  and assertions use `kind_name()`, `w.sounds.size()` and `terrain_hazards::apply`. On old code no
  sound is emitted, so only the new assertions go red; the ice-grip/puff controls stay green. Red
  restores `sfx.rs`, `catalog.rs`, `terrain_ice_field.rs`, `terrain_hazards.rs` and `mod.rs`
  byte-identically.
- PARITY: wording only at row 4 (flame ice harm), row 52 (terrain gate) and row 80 (audio set),
  recording the two emitted sounds. No status, count or bucket moves.

### 2. Name the ice-crack/ice-break voices with their bundle gate rows (follow-on)

- Bundle `c3:7304` `ice-crack v(0.2,2,4)`, `c3:7305` `ice-break v(0.4,2,8)`. The port's direct
  `Preset::Splash` arms (`route.rs:234-241`) carry the right gain/rate but no name, gate max or
  0.1 s window, so a melt can start more voices than the reference.
- Production after rank 1: `names.rs:54` COUNT 39 to 41, two `Id`/`Rows`/`gated(...)`/`Voice::gate()`
  blocks, `voice.rs` two variants in the Splash family, `route.rs:234-241` to `Named::new(...)`,
  and the two coverage lists. No sim or RNG change.
- Live change: ice sounds start at priorities 4 and 8, volumes 0.2 and 0.4, with the bundle's
  max/window throttle; gain/rate folds and every other arm stay.
- Tests: an `audio/tests/` route test drives `Event::IceCrack`/`IceBreak` and asserts named
  `Key::Voice(_)`, priority and gain through existing APIs.
- Fail-on-old: **does not compile against `04c888c`** (`Sfx::IceCrack`/`IceBreak` do not exist
  there); its red base is the rank-1 tree, where it compiles. Serialize after rank 1.

### 3. Derive WaterShock's layer count from magnitude (bounded, owner-blocked)

- Bundle `c3:7467-7482`: `t = min(8, 3 + floor(n/8))` with `n = size`. Port `route/shock.rs:45-58`
  derives 3..=8 from the ring draw that `route.rs:206` passes as `random`; `route/shock.rs:15-22`
  records the deviation.
- Production: `water_shock(size, random)` with `(3 + (size/8.0) as usize).clamp(3,8)`, Park-Miller
  seed still from `random`. Rewrite `tests/shock.rs:19-47,53-70`, `tests/shock_emit.rs:78-83`,
  `route/layer.rs:190-196`, `tests/params.rs:136`.
- Fail-on-old: **compiles against `04c888c`** if tests drive
  `Event::route(Who::NONE, size, random, 0.0)` and assert layer count. Blocker: overrides an
  accepted choice and shares `route.rs` with rank 2; needs the owner's word.

## 3. Recommendation

Dispatch **rank 1 alone**: one lane, one job, one writer. Ownership: `src/audio/sfx.rs`,
`src/audio/catalog.rs`, `src/sim/terrain_ice_field.rs` (one `take_events()` method), new
`src/sim/ice_events.rs`, one `#[path]` mod plus the relocated trailing test mods in `src/sim/mod.rs`,
the call at the end of `src/sim/terrain_hazards.rs::apply`, new `src/sim/ice_crack_sound_tests.rs`
and the two `src/audio/tests/coverage.rs` lists. No second writer, no worktree, no `route.rs`,
`names.rs`, `voice.rs`, RNG, bank, capture or `--snap-state`. Line caps: `sfx.rs` 89 to 91,
`catalog.rs` 130 to 132, `terrain_ice_field.rs` 197 (relocate its trailing mod lines to `mod.rs`,
189, so the new method fits), `terrain_hazards.rs` 200 (relocate its trailing test-mod lines for
the new call), `coverage.rs` 253 to 255 (already over), new files about 45 and 70 lines. Proof:
pinned red-then-green with the five production files restored byte-identically, an unpiped gate
log from the coordinator, and assertions that a cracked cell starts one `IceCrack`, a broken
cell one `IceBreak`, a no-harm tick none, the lists empty and no sim state, RNG, event or digest moved.

## 4. Blockers and facts for the coordinator

- Confirm HEAD, branch and `git status --short` at dispatch. HEAD is PR #186's tip and PR #186 is
  OPEN, so branch from freshly merged `main` after it lands. Never revert the HUD report edit,
  `crops/` or the briefs.
- One lane runs no gate: targeted tests only; the full gate, digest check and CI watch belong to
  the coordinator. Every CI mention carries its run URL.
- Only rank 1 is dispatch-ready. Rank 2 serializes after rank 1 (same `route.rs`/`names.rs`);
  rank 3 needs the owner's word. Do not parallelize `route.rs` writers.
- Cheapest larger phase if rank 1 is declined: the shared flying-props pool closing blast-flung
  peels (`c3:11182`, module 1075 `:102-118`, reach `radius*1.2`, speed 420) and the flying-hat pool
  (`c3:11284-11312`, `:2556-2609`, `:27135-27193`). Files (`2026-12-16-row58-residuals-feasibility.md`
  §2-3): `sim/world.rs`, `sim/explosion.rs`, a new peel step beside `sim/terrain_peel.rs`,
  `battle/effects/{pool,draw}.rs`, `sim/snapshot_rebuild.rs`, editor paths.
  Estimate 200-300 lines over 6-8 files plus a render channel and capture; needs its own brief.
  Spark, deflect, duck, full `alight`, live meat ramp and placement chime stay deferred.
- Do not re-dispatch reports 22-28 or PR #163-#186: every bounded slice there has landed.
- Keep rows 4/11/28/36/44/58/75/78, Spark, deflect, duck, full `alight`, flying props and
  WaterShock out of this dispatch. PARITY counts and buckets stay fixed; rank 1 changes wording
  only. No gate, test suite, build or capture was run in this audit; no completion claim is made.

Report path: `docs/reports/2026-12-18-next-slice-feasibility-29.md`.
Summary: one new bounded slice remains. The sim collects ice cracked/broken cells
(`sim/terrain_ice_field.rs:28-31,95-104`) but never drains them; the bundle emits `IceCrack` and
`IceBreak` from those same lists (`c3:6529-6560`) and the port's events and route arms already
exist (`audio/catalog.rs:25-26`, `route.rs:234-241`). Bridge two `Sfx`, drain once per tick and emit
at the bundle's magnitudes, with a fail-on-old test compiling against `04c888c`. The 2026-12-15
sound-set audit wrongly called these inert. Report 28's rank 1 landed as PR #186; WaterShock stays
owner-blocked and the flying-props pool stays the cheapest larger phase.
