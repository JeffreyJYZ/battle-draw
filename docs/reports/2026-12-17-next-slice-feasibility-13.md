# 2026-12-17: thirteenth residual slice feasibility (read-only)

Implementation of `docs/briefs/2026-12-17-next-slice-feasibility-13.md`. One tree, no worktree. HEAD `5f94f24` (PR #168), branch `main`; `git status --short` showed only the untracked brief. `c3` = `docs/research/assets/c3e6031.pretty.js`. No source, test, data, PARITY, asset, brief or existing report was touched; no gate, test suite, build, capture, commit or push was run.

## 0. Factual checks and errors found

1. Brief line 3 checks out: `git log --oneline -8` ends at `5f94f24` (#168), then #167 push/stun, #166 swept-bullet submerged, #165 arrow submerged, #164 arrow `Block`, #163 Roman `block 0.65`. Line 28 checks out: `PARITY.md:11-18,22` gives 124 rows, 81 match / 36 differs / 1 missing / 6 invented; the 37 differs-or-missing rows are 23 accepted divergence / 10 accepted by rule / 4 deliberate additions, **Open: none**. PARITY has no open bucket; no count or status may move.
2. Brief line 11 is accurate but incomplete. Feasibility-12 rank 2 does need `suppression` and `flinch_at`, but `flinchAt` is read only by the duck animation (`c3:24201-24203`) and `rg -n duck src` finds no port channel. A `flinch_at` stamp would have no consumer, so the faithful arm needs a new render channel. Only the morale half is a bounded sim phase.
3. Feasibility-12 rank 3's "about 19 files" is stale. `rg -o 'Projectile \{' src | wc -l` finds 57 explicit literals, and `Projectile` has no `wild` or `deflects` (`src/sim/projectile.rs:28-72`).
4. Three feasibility-12 errors were already corrected by the landed rank-1 report (`2026-12-17-bullet-frozen-aquatic-skip.md:132-143`): `f = 0.05` is at `c3:11956`, not `:11952`; `mk_unit(id, team, def, pos)`, not `mk_unit(def, team, pos)`; rustfmt made `projectile_hit.rs` 199 lines, not ~193. None is repeated in this brief.
5. **New correctness finding, absent from PARITY and every report:** direct-hit morale shock reads the wrong source. `c3:11018` applies `h.morale.hitShock * m`, the morale table's value; `src/sim/damage.rs:120` reads `UNIT_DEFS[...].hit_shock`, a field `assets/data/unit-stats.json` never declares. The correct values already sit in `src/sim/morale_table.rs` and `src/sim/morale_table_nonbreak.rs`, but no production code reads them (`rg -n hit_shock src` finds only definitions and `morale_table_tests.rs:41`). Details in rank 1.
6. **Second new finding:** `src/sim/damage.rs:19` declares `STOP_THRESHOLD = 45.0` and nothing reads it. The bundle's `stopAt` arm (`c3:11017`, victim and attacker stamped at damage >= 45, read by the render spring at `c3:25995-25996`, `:26665`) has no `Unit` field or consumer. Render-channel work, not a sim slice; record as deferred.
7. The brief's visual-defect lead (line 13) is exhausted under this scope, as in feasibility-11/12: those items are capture-scale art questions with no code-testable sim path here.

## 1. Assessment

A bounded slice remains, smaller than either feasibility-12 follow-on. The cheapest fix needs no new state: reuse the morale table values the port already carries. A second phase reuses the existing `hatless` bit and `HatOff` sound for the bullet hat knock. Near-miss morale suppression is bounded only without the duck channel; Dragon/Giant deflect remains infrastructure. No candidate needs new art or a capture.

## 2. Ranked next three candidate slices

### 1. Direct-hit morale must use the extracted `hitShock` (recommended)

- Bundle: `c3:11018` `u.morale[e] = Math.max(0, u.morale[e] - h.morale.hitShock * m)`, with `m` the shield term from `c3:10995-10998`. Nonzero declarations: Alligator `0.02` (`c3:2148`), Rat `0.03` (`:13883`), Cavalry `0.02` (`:15594`), Ape `0.03` (`:17290`), Snake `0.02` (`:20826`), Boar `0.02` (`:22518`), Cheetah `0.03` (`:23166`); other visible blocks are 0, including the shared backline block (`:12397`) inherited by the Ant (`:14751`). Extraction: `docs/research/SIM-EXTRACTION.md:38,208`.
- Production: `src/sim/damage.rs:120` in `apply_cause_with` reads `UNIT_DEFS[w.units[target].def].hit_shock.unwrap_or(0.0)`; `unit-stats.json` has no `hitShock` key, so every body reads 0 except the Ant (`Some(0.25)`, `src/sim/defs_table.rs:72`) and the hill (`Some(0.0)`, `:122`). The Ant `0.25` contradicts `c3:14751` and is unsupported. `src/sim/defs.rs:70` owns the field, with no other reader. Replace the line with `super::morale_table::for_unit(&UNIT_DEFS[w.units[target].def].name).hit_shock`, then remove the dead field and its two assignments. `for_unit` already returns the right values from `morale_table.rs:130-148` and `morale_table_nonbreak.rs:48-59`; `unit_mk.rs:34` seeds morale from the same table. No `UnitDef { ... }` literal exists outside the struct (`rg UnitDef \{ src`).
- Live change: Ape, Rat and Cheetah lose 0.03 morale per landed blow; Cavalry, Snake, Boar and Alligator lose 0.02; the Ant loses 0 instead of 0.25; zero-declaration bodies are unchanged. The drop scales by `blocked`, so a shield-facing target loses less. HP, sound, flash, sway, stun and penetration are untouched. Morale can cross break/rally thresholds sooner, so the golden digest may move; re-record `GOLDEN` only if determinism goes red, as #167 did.
- Tests: new `src/sim/hit_shock_tests.rs`, wired with `#[cfg(test)] #[path = ...]` in `src/sim/mod.rs` (179 lines, adding two stays under 200). Drive production `damage::apply_cause` with a known attacker and a high-HP target so it survives; assert `before - after == declared_shock * blocked` against named constants transcribed from c3. Cases: seven nonzero brushes, Ant-zero, Soldier-zero, a Roman shield-facing Ape at `blocked = 0.35`, and clamp-at-zero. The oracle must not call `for_unit`, so a wrong table is caught too.
- Fail-on-old: compiles against `5f94f24`. The test reads only `damage::apply_cause`, `World`, `mk_unit`, `defs::index_of`, `Unit::morale` and `damage::shield_block`; it must not name the removed field. Red on the seven nonzero cases and Ant; Soldier and unblocked controls stay green.

### 2. Bullet hat knock state and sound (`c3:6397`, existing consumers)

- Bundle: after push, `d >= 50 && l > 0.5 && Object(B.o)(t, Y, N/h, I/h)` (`c3:6397`); `B.o` is `At` (`c3:11284-11312`): return when `!c.hat || u.hatless[e]`, else set `hatless = 1` and emit `HatOff`. `look.hat` is true for Grenadier (`:4933`), Roman (`:5583`), Soldier (`:12410`), Mage (`:19177`), Sniper (`:20504`) and Archer (`:22298`); Knight (`:15939`) is not a port brush and Necromancer declares `!1` (`:18352`).
- Production: `Unit::hatless` (`src/sim/unit.rs:137`) and `Sfx::HatOff` (`src/audio/sfx.rs:52`, routed at `audio/route.rs:163`) already exist and are driven by blasts (`src/sim/explosion.rs:181-188`). The bullet step at `src/sim/projectile_step.rs:137-139` has `blocked` and `p.damage` but never calls the arm. There is no `hat` def flag (`src/sim/defs.rs:30-132`).
- Change: add one defaulted bool to `UnitDef`, a `hat_for(name)` helper beside `aquatic_for` (`src/sim/defs_flags.rs:66-68`, re-exported at `defs_table.rs:11-14`), and one gated call after `bullet_hit_push`. Skip the flying-hat pool: `explosion.rs:181-182` records it as absent.
- Live change: a Sniper (70) or Ape (60) shot at a hatted body knocks its hat off and plays `HatOff`; a Soldier (30) shot, a shield-facing Roman (`blocked = 0.35`), and any hatless brush do not. HP and push stay as landed.
- Tests: new `src/sim/bullet_hat_knock_tests.rs` driving `projectile_step` with the six hatted brushes plus Piranha and Roman controls; assert `hatless` and the last sound.
- Fail-on-old: compiles if the test reads no new symbol and asserts on `hatless` only; red on the two qualifying shots, green on controls. Larger than rank 1 by one def field, six data rows, one helper.

### 3. Near-miss morale suppression (`c3:6335-6338`), sim-only phase

- Bundle: `else if (y < z) { const n = M + 10; A < n*n && Object(B.x)(t,e) }`; `B.x` is export `x` (`c3:10910-10912`) resolving to `tt` (`c3:11228-11235`): `morale = max(0, morale - f.c[u.type[e]].morale.suppression); flinchAt = time`. Twelve defs declare `suppression`; only Cavalry `0.01` (`c3:15595`) and Ape `0.02` (`c3:17291`) are nonzero.
- Production: no `suppression` on `Morale` (`src/sim/morale_table.rs:10-32`), no `flinch_at`, no duck consumer; `first_hit` (`src/sim/projectile_hit.rs:28-64`) returns only the nearest hit, discarding near-miss geometry.
- Bounded phase: add `suppression` to `Morale` and its table rows, add a near-miss detector in `projectile_hit.rs`, apply the drop at rank 1's morale write. Omit `flinch_at`/duck and record them as deferred. Files: `morale_table.rs`, `morale_table_nonbreak.rs`, `projectile_hit.rs`, `projectile_step.rs`, new test.
- Live change: Cavalry and Ape lose 0.01 / 0.02 morale when a shot passes within `radius + 10` px without hitting and before the wall; direct hits, damage and push are unchanged. No RNG spend. Ordinary volleys change, so the golden digest may move.
- Tests: near-miss, direct-hit, far-miss and zero-suppression controls; fail-on-old compiles if the test reads no new symbol and omits `flinch_at`; red only on the two suppression cases.

### Still infrastructure: Dragon/Giant deflect

`c3:3500-3505` rolls from the off-centre impact; `:3507-3537` reflects, scales velocity and damage by 0.7, halves `pen`, sets `passed` and `wild = 1`; gate at `:3501`, call at `:6368-6371`, declarations Dragon (`:1448`) and Giant (`:21361`), wild mask at `:6300`. `rg deflects|wild src` finds nothing. A `wild` field ripples 57 `Projectile { ... }` literals, `deflects` needs a def flag, and the RNG draw must precede the direct-hit draw. Not a one-file slice.

## 3. Recommendation

Dispatch **rank 1 alone**. One writer owns `src/sim/damage.rs` (`:120`), `src/sim/defs.rs` (field removal), `src/sim/defs_table.rs` (two assignments removed), the new `src/sim/hit_shock_tests.rs`, and two lines in `src/sim/mod.rs`. No second writer, no worktree, no new state, no data or asset change. Line-cap estimate: `damage.rs` 196, `defs.rs` 195 -> 194, `defs_table.rs` 131 -> 129, `mod.rs` 179 -> 181, tests about 110 lines. Proof before any completion claim: a pinned red-then-green log with `damage.rs` restored byte-identically for red, the gate log unpiped by the coordinator, a determinism re-run (re-record `GOLDEN` only if red), and an assertion that no HP or sound changed. PARITY row 7 wording narrows; it closes no row and moves no count or bucket (81/36/1/6, 23/10/4, Open none). No capture: morale is sim-visible.

## 4. Blockers and facts for the coordinator

- Rank 1 is a correctness fix. Do not "fix" it by editing `unit-stats.json`: the bundle carries these values in the morale table, not the def block.
- Before dispatch, re-verify the port's Ninja `hit_shock 0.02` (`morale_table.rs:147`) against `c3:22826`; its citation names only breakAt and oddsWeight. Include it in the test only if the shared block it spreads carries 0.02.
- Rank 2 needs a `hat` def flag but reuses `hatless` and `HatOff`; do not add the flying-hat pool.
- Rank 3 is bounded only without `flinch_at`/duck; a render channel makes it a separate brief. The full deflect arm needs its own brief for `wild` and `deflects`.
- Still deferred: `stopAt` render spring, wall raycast and jitter puff (`c3:6303`, `:6410-6420`), oil, away-from-fire blind guard, flock filters, pose channels, live meat ramp, barrel burn/hp, blast peels and flying hats, row 75, row 78, `onPunctured` (`c3:6373-6382`, Slime callback at `:23528`; Barrel at `:18235` has no port brush).
- No gate, test suite, build or capture was run in this lane. No completion claim is made here.

Report path: `docs/reports/2026-12-17-next-slice-feasibility-13.md`.
Summary: three bounded slices remain. Rank 1 fixes direct-hit morale shock reading the dead `UnitDef::hit_shock` instead of the morale table's extracted `hitShock` (`c3:11018`), with no new state and a fail-on-old test that compiles against `5f94f24`. Rank 2 ports the bullet hat knock using the existing `hatless` bit and `HatOff` sound. Rank 3 is the sim-only half of near-miss morale suppression; its `flinch_at`/duck half has no port consumer. Deflect stays infrastructure at 57 `Projectile` literals. A bounded slice does remain.
