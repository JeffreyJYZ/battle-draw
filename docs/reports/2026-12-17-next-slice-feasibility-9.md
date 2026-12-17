# 2026-12-17 — ninth residual slice feasibility (read-only)

Implementation of `docs/briefs/2026-12-17-next-slice-feasibility-9.md`. One tree, no worktree.
HEAD `9a62ab22a1d0332d6e79afd5199dba06d35e5f3a` (PR #162, flame ice steam); `git status --short`
showed only the untracked brief before this report. Bundle citations are lines in
`docs/research/assets/c3e6031.pretty.js` (`c3`). No source, test, PARITY, asset, brief or existing
report was touched; no gate, build, capture, commit or push was run.

## 0. Factual checks and errors

1. Brief line 3 checks out: `git log -8` ends at #162 on `9a62ab2`. Feasibility-8's rank 1 landed
   as #162, so its "dispatch rank 1" recommendation is fully superseded, like feasibility-7's.
2. Brief line 28 checks out. `PARITY.md:11-18,188` gives 124 rows, 81 match / 36 differs / 1
   missing / 6 invented; 37 = 23 accepted divergence + 10 accepted by rule + 4 deliberate
   additions, **Open: none**. No count or status may move.
3. **New finding, absent from every prior report: the Roman's shield block value is wrong.**
   `c3:5549` declares `shield: { arc: 0.5, block: 0.65, brace: 40 }`; `assets/data/unit-stats.json:5`
   carries `block: 0.5`. The bundle's damage applier reads `m = 1 - R(...)` with `R = r.block`
   (`c3:10995-10998`, `:11028-11039`), so a shield-facing Roman takes `0.35 * base`, not `0.5 * base`.
   Reachable with shipped data: Roman is the only shielded paintable def (the other bundle shield,
   Knight `block 0.55` at `:15931`, is `unpaintable` and absent from the port).
4. **Factual error in a prior report and in PARITY:** `docs/reports/2026-12-16-core-stats-audit.md:226`
   states "`arc: 0.5, block: 0.5, brace: 40` at `c3:5525` through `:5530`". Those lines do not contain
   the shield declaration (they are the Roman's faction/radius/mass); the declaration is `:5549` with
   block **0.65**. PARITY row 5 (`PARITY.md:28`) repeats the `:5525-5530` citation and calls the row
   `match`. The bad citation is likely the source of the bad JSON value. Both need wording correction;
   counts and the row's `match` status do not change once the value is fixed.
5. **Second consequence worth flagging:** with `block = 0.5`, the port's `blocked < 0.5` branches
   (`src/sim/projectile_step.rs:142`, `src/sim/projectile_arrow.rs:78`) are dead (m = 0.5 exactly).
   Fixing the value to 0.65 makes them live. The bullet branch then matches the bundle
   (`c3:6401`: `l < 0.5 ? Ricochet`), but the arrow branch does not: `c3:3898-3904` emits
   `X.d.Block` for `x < 0.5`, not `X.d.Ricochet`. The comment at `projectile_step.rs:138-141` cites
   `:3898-3904` as "ricochet" and is wrong about the arrow arm. `Sfx::Block` is declared
   (`src/audio/sfx.rs:44`) and maps to a silent route (`src/audio/route.rs:208`), so this is audible.
6. **Resolved lead from feasibility-8:** its arrow `submerged` follow-on said `v` was unpinned. The
   radius scale is `v = 2.2` at `c3:12302`; the depth function `x` is `c3:12305-12310` with
   constants `f = 0.05`, `l = 0.45`, `h = 1`, `y = 4`, `w = 26` (`c3:11952-11956`, `:12302-12304`).
   `deepWalker` is declared true for Dragon (`c3:1440`), Giant (`:21354`), Zombie (`:15222`) and
   risen zombies via `:5145`, with ZombieAlligator overridden false (`:5775`). The follow-on is
   still not the smallest slice (new def field plus helper), but its blocker is now fully specified.
7. No other factual error was found in the brief or the prior feasibility/decomposition reports.
   Feasibility-8's flame hit-order lead stays accurate and is not recommended below.

## 1. Assessment

One bounded, code-reachable mismatch is smaller than either feasibility-8 follow-on: the Roman's
shield block value. It needs no new field, asset, draw channel, state or capture: one JSON value
drives every existing consumer of `damage::apply_cause` / `apply_blast`. A one-line follow-on in the
arrow path fixes the now-live sound. The arrow `submerged` predicate and flame grid-cell hit order
remain real but larger; every other nominated arm still lacks a write path, a published channel or a
permitted capture.

## 2. Ranked next three candidate slices

### 1. Roman shield block 0.5 to 0.65 (recommended)

- Bundle: `c3:5549` (`block: 0.65`); `c3:11028-11039` (`R` returns `r.block`); `c3:10995-10998`
  (`m = 1 - R`). Only Roman is a shielded paintable def; Knight (`:15931`) is `unpaintable`.
- Production: `assets/data/unit-stats.json:5`, Roman row, `"block":0.5` -> `0.65`. No code change.
  `src/sim/defs.rs:15-21` deserializes `block` directly; `src/sim/damage.rs:100-119` computes
  `m = 1 - shield_block` for blows and `apply_blast` does the same.
- Live change: a shield-facing Roman takes 35% of a blow or blast instead of 50%; the trample
  brace recoil and `hit_shock` scale identically; `blocked < 0.5` becomes live in both shot paths.
- Tests: extend `src/sim/battle_tests_damage.rs` (pattern at `:28-49`). Drive production
  `damage::apply` on a Roman with the attacker inside the arc, assert hp loss equals
  `base * SHIELDED_MULT` with a local oracle `0.35`, and assert the returned multiplier is `0.35`;
  keep a behind-the-shield control at full damage. Add a `src/sim/blast_shared_arms_tests.rs` case
  asserting the same multiplier for an owner `-1` blast at the centre. No hand-set hp multiplier.
- Fail-on-old: compiles against `9a62ab2` unchanged (data-only change; no new symbol). Red on the
  0.35 assertions because old data yields 0.5; both control cases stay green.

### 2. Arrow shield-block sound should be `Block`, not `Ricochet` (follow-on to 1)

- Bundle: `c3:3895` `x = B.h(...)`; `c3:3898-3904` `x < 0.5 ? X.d.Block : X.d.ArrowHit`.
- Production: `src/sim/projectile_arrow.rs:75-87`; change the `blocked < 0.5` arm from
  `crate::audio::Sfx::Ricochet` to `crate::audio::Sfx::Block`. Only reachable after rank 1 makes
  `blocked < 0.5` true. `Sfx::Block` maps to a silent Hit route (`src/audio/route.rs:208`), so a
  shielded arrow hit becomes quiet where the bundle is quiet; unshielded hits keep `ArrowHit`.
- Tests: new case in `src/sim/projectile_arrow_*_tests.rs` using the `w.sounds.written()` /
  `kind_name` pattern (`projectile_arrow_landing_tests.rs:61-74`), a Roman facing the arrow, assert
  one sound of kind `Block`; an unshielded control asserts `ArrowHit`.
- Fail-on-old: compiles against `9a62ab2` (`Sfx::Block` exists); red on old because the sound is
  `Ricochet`. Strictly sequential after rank 1, same ownership family.

### 3. Arrow end-point skip should use `submerged`, not `wet`

- Bundle: `c3:3851` skips with `t.water.submerged(u, e, O.c[u.type[e]])`; definition at
  `c3:12258-12262`: `!(deepCells == 0 || !deepWalker || z > 0) && x(depthAt) >= radius * v`.
  `v = 2.2`, `x` at `c3:12302-12310`; `deepWalker` set at `:1440`, `:21354`, `:15222`, `:5145`
  and the ZombieAlligator override `:5775`.
- Production: `src/sim/projectile_hit.rs:108` uses `super::damage::wet` (`damage_wet.rs:13-24`,
  `WET_DEPTH 0.05`), which skips any shallow-wet body. The port has `WaterField::deep_cells()`
  (`terrain_mask_field_query.rs:21`) and `depth_at` (`:38`) but no `x` helper and no `deep_walker`
  def field. Needs `defs.rs` + `unit-stats.json` + a new pure helper + `projectile_hit.rs`.
- Live change: an arrow landing near a body in shallow or moderate water hits where it now passes
  through; deep-walking bodies (Dragon, Giant, Zombie and risen zombies) stay skipped in deep water.
- Tests: new `at_point` module; a shallow-wet body currently skipped is the fail-on-old case, plus a
  deep-water deep-walker control and a dry control.
- Fail-on-old: compiles if the test drives production `at_point` on existing data and does not read
  the new def field. Larger than ranks 1-2: four files.

A fourth candidate, flame grid-cell hit order (`c3:3618-3634` vs `projectile_hit.rs:96-99`), stays
high risk: reproducing `cellStart`/`items` order needs a grid-build seam and a proven tile match.

## 3. Recommendation

Dispatch rank 1 alone. One writer owns `assets/data/unit-stats.json` (one value) plus
`src/sim/battle_tests_damage.rs` and optionally `src/sim/blast_shared_arms_tests.rs`; no second
writer, no worktree, no new state or asset. Line-cap estimate: one data line, roughly 25 added test
lines; no production source file changes, so no source cap is approached. Rank 2 is a sequential
follow-on in the same ownership family; rank 3 is a separate lane.

Proof before any completion claim: a pinned red-then-green log with the JSON value restored
byte-identically for the red run, an unpiped `scripts/gate.sh` log with its `test result:` lines,
and PARITY row 5 wording only (the bad `:5525-5530` citation corrected to `:5549` and the block
value stated). Counts stay 81/36/1/6 and buckets 23/10/4, Open none. No capture: damage and sound
kind are sim-visible through `w.sounds`.

## 4. Blockers and facts for the coordinator

- Every residual row is an accepted bucket. Rank 1 narrows row 5's shield wording and activates two
  already-present sound branches; it closes no row and moves no PARITY status or count.
- Do not "fix" the block value in code by changing `damage.rs`'s `1 - shield_block`; the bug is the
  data value. `R` at `c3:11038` returns `r.block` verbatim, so `1 - block` is correct.
- Do not emit a Ricochet for a shielded arrow after rank 1: `c3:3899` names `Block`. The bullet arm
  (`c3:6401`) genuinely is `Ricochet`, so the two paths must differ.
- The Knight shield at `c3:15931` (`block 0.55`) is not a second slice: Knight is `unpaintable`
  (`:15907`) and has no port brush.
- Do not dispatch rank 3 before pinning the `deepWalker` set against the port's risen-def template;
  all `v`/`x` constants are now recorded in §0 item 6.
- Perch redirect, stuck-arrow decal, oil, cosmetic blind marker, away-fire, full `alight`, row 28
  phases 2/3, flock filters, pose channels, live meat ramp, Barrel triggers/peels/flying hats,
  row 75 and row 78 still lack a write path, a published channel or a permitted capture, or are
  accepted/test-only. The wall raycast still needs a wall grid (`c3:1127-1154`).
- No gate, test suite, build or capture was run in this lane, per the brief. No completion claim
  about any implementation is made here.

Report path: `docs/reports/2026-12-17-next-slice-feasibility-9.md`.
Summary: one bounded new slice remains and it is smaller than both feasibility-8 follow-ons. The
Roman's shield block is `0.65` in the bundle (`c3:5549`) but `0.5` in `assets/data/unit-stats.json:5`,
so a shield-facing Roman takes 50% instead of 35% damage; one data line, a fail-on-old damage test
that compiles against `9a62ab2`, and no new state. Fixing it also makes the `blocked < 0.5` sound
branches live, where the arrow should emit `Block` rather than `Ricochet`. Feasibility-8's rank 1
landed as #162; its arrow `submerged` follow-on now has `v = 2.2` and the full `deepWalker` set
pinned, but is larger.
