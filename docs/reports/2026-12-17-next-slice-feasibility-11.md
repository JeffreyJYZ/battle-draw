# 2026-12-17 — eleventh residual slice feasibility (read-only)

Implementation of `docs/briefs/2026-12-17-next-slice-feasibility-11.md`. One tree, no worktree.
HEAD `30a5487` (PR #165, arrow life-end `submerged`); `git status --short` showed only the
untracked brief before this report. Bundle citations are lines in
`docs/research/assets/c3e6031.pretty.js` (`c3`). No source, test, data, PARITY, brief, existing
report or asset was touched; no gate, test suite, build, capture, commit or push was run.

## 0. Factual checks and errors found

1. Brief line 3 checks out. `git log -5` ends at `30a5487` (#165); #164 is `Sfx::Block`, #163 is
   Roman `block 0.65`. Feasibility-10's rank 1 landed as #165, so its "dispatch rank 1" line is
   superseded, as are the recommendation lines of feasibility-7 through -9.
2. Brief line 28 checks out. `PARITY.md:11-22,159,189-190,198` gives 124 rows, 81 match /
   36 differs / 1 missing / 6 invented; 37 differs-or-missing = 23 accepted divergence +
   10 accepted by rule + 4 deliberate additions, **Open: none**. No count or status may move.
3. **Error in brief line 13: the named visual defects are not in `2026-12-13-field-pass-2.md`.**
   That report (`:29-50`) lists four different items: Grenadier bomb invisible, Necromancer skull
   speck, ambiguous katana, arm shelves. The listed items come from other reports: red team blue
   (`2026-12-13-field-pass.md:209-211`), wall seam ticks (`:193`, `:242`), trees as clones/gap
   (`:196-199`), Dragon two forms (`:206-208`) and Grenadier bandolier
   (`2026-12-13-silhouette-audit.md:20`). "Ghost lines" appears in no report at all. All are
   capture-scale art questions, not code-testable sim slices without new art or a 1x capture.
4. **Error in brief line 7: field-pass-2 has no correction report.** The only two files are
   `docs/briefs/2026-12-13-field-pass-2.md` and `docs/reports/2026-12-13-field-pass-2.md`, which
   is self-labelled the coordinator's own reading of the stalled look-pass lane (`:3-6`).
5. No other factual error was found in the brief or the prior feasibility/decomposition reports.
   `docs/reports/2026-12-17-arrow-submerged.md:8-12` correctly flagged its own HEAD as the
   docs-only `bd1f642`; #165 is now on main, so that caveat is resolved.
6. **New correctness finding, absent from every prior report:** the generic bullet sweep applies
   neither the bundle's `submerged` skip nor its hit push/stun. Both are reachable with shipped
   data and need no new state or art. Details in ranks 1 and 2 below.

## 1. Assessment

Two bounded, code-reachable mismatches remain in the shared bullet sweep, plus one larger deflect
family. The smallest reuses the `submerged` helper that #165 just landed, but the bundle calls it
in the swept bullet path as well as at the arrow's final point; the port only calls it in the
latter. The push/stun arm is a bigger behaviour change but still one production file and one new
test module. Every other nominated lead still needs state the port does not carry, a published
draw channel, geometry regeneration or a capture this brief forbids.

## 2. Ranked next three candidate slices

### 1. Swept bullet hits must skip submerged deep-walkers (recommended)

- Bundle: `c3:6268` sets `f = d.deepCells > 0`; `c3:6325` then skips a body with
  `d.submerged(u, e, O.c[u.type[e]])` before the segment test. Definition at `c3:12258-12262`:
  `!(deepCells == 0 || !deepWalker || z > 0) && x(depthAt) >= radius * v`, with `v = 2.2`
  (`c3:12302`), `x` at `c3:12305-12310`, `f/l/h/d = 0.05/0.45/1/0.75` (`c3:11952-11956`),
  `deepWalker` Dragon (`:1440`), Giant (`:21354`), Zombie (`:15222`), all risen (`:5145`).
- Production: `src/sim/projectile_hit.rs:27-56` `first_hit` skips dead, same-team, airborne and
  `passed` bodies at `:34` but has no `submerged` skip. `submerged` already exists at
  `projectile_hit.rs:125-133` and folds the `deep_cells == 0` gate, so one `continue` on
  `submerged(w, j)` inside the loop is the whole production change.
- Live change: a Soldier or Sniper bullet whose swept segment crosses a Zombie (or other
  deep-walker) in sufficiently deep water passes through instead of hitting; Zombie radius 8.63
  needs `x >= 18.99`, reachable above depth ~0.79 where `x` approaches its 26 ceiling. Dragon and
  Giant (radius 19) can never be submerged because `v*radius = 41.8 > 26`, so they are controls.
  Dry bodies, shallow water, arrows, flames, plasma and grenades are unchanged.
- Tests: new `src/sim/bullet_submerged_tests.rs`, hooked with `#[cfg(test)] #[path]` beside
  `projectile_hit.rs`. Reuse the `at_point_tests.rs:66-74` water fixture and the independent
  `bundle_x` oracle at `:29-40`. Drive production `first_hit` with a bullet `from/to` segment:
  (a) deep-water Zombie, team 1, `z = 0` -> `None`; (b) same Zombie on dry ground -> `Some(j)`;
  (c) deep-water Soldier (non-deep-walker) -> `Some(j)`; (d) deep-water risen non-Zombie ->
  `None`. Keep `projectile_step.rs` untouched so wall/penetration fixtures stay byte-identical.
- Fail-on-old: compiles against `30a5487` unchanged: `first_hit`, `submerged`, `World`, `Projectile`
  and the water fixture all exist at HEAD. Red only on (a) and (d), where old `first_hit` returns
  a hit; the dry and non-walker controls stay green. No new production symbol is read by the test.

### 2. Generic bullet hits must apply `B.p` push and the `d >= 50` stun (next)

- Bundle: `c3:6386-6398`: `l = B.h(t, Y, damage, owner)` then
  `B.p(t, Y, N/h, I/h, 1*damage*l, damage >= 50 ? 0.22*l : 0)`. `B.p` is export `p` of module
  399 (`c3:10913-10915`), defined at `c3:11236-11242`: `push / max(0.25, mass)` along the unit
  direction, stun via `max`, with an early return when `climb > 0`. `N/h, I/h` is the shot
  direction (`h = sqrt(N²+I²)`, `c3:6294-6298`).
- Production: `src/sim/projectile_step.rs:134-164` calls `damage::apply_cause` (which returns the
  same shield multiplier `blocked`) and then only spends penetration. `sway::kick_hit`
  (`src/sim/sway.rs:102`) moves `anim.sway`, never `Unit::vel`; `explosion::knockback`
  (`src/sim/explosion.rs:65-73`) is used by the arrow path (`projectile_arrow.rs:76`), flame and
  blast, but not by the bullet path. So a bullet hit moves neither victim velocity nor stun.
- Live change: a Soldier bullet (damage ~30) pushes the victim by `damage*blocked/mass` with zero
  stun; a Sniper bullet (70 +/- 10, always >= 50, `unit-stats.json:4`) adds `0.22*blocked` stun.
  A shield-facing Roman (`block 0.65`) scales both by the returned `blocked`. HP, damage cause,
  sound kind and penetration arithmetic stay as they are.
- Tests: new `src/sim/bullet_push_tests.rs`. Set `hp` high to avoid a kill, fire a non-plasma
  `blast = 0` shot, assert `vel.x == damage*blocked/mass` and `stun == 0.22*blocked` for 70,
  `stun == 0` for 30, a Roman shield control at `0.35`, and a `climb > 0` control at zero push.
  Fail-on-old compiles against `30a5487` (`vel`, `stun`, `explosion::knockback` all exist); red on
  every push/stun assertion, controls green. Risk: this changes physics, so re-run seeded
  determinism, but no existing test pins a bullet-hit victim's velocity.
- Not included: `c3:6397`'s deterministic hat knock (`B.o` = `At`, export at `c3:10937-10939`,
  definition `:11284-11311`). The port has `Unit::hatless` but no `hat` flag on `UnitDef`, so a
  faithful gate cannot be written without a new def field. Defer with rank 3.

### 3. Deflection for `deflects` bodies (real, needs new projectile state)

- Bundle: `c3:3500-3505` rolls `rng.next() < h` where `h` comes from the off-centre impact;
  `c3:3507-3537` reflects the shot, scales velocity and damage by 0.7, halves `pen`, sets
  `passed`, emits `Ricochet` at magnitude 1 and increments hits. Called at `c3:6368-6371` before
  the direct-hit arm. `deflects: !0` is declared for Dragon (`c3:1448`) and Giant (`:21361`).
- Production: no `deflect` symbol exists anywhere in `src/`; `Projectile` has `passed`
  (`src/sim/projectile.rs:56`) but no `wild` flag (`c3:3531`). Adding it ripples every explicit
  `Projectile { ... }` literal, as the full-`alight` family did. RNG must be placed before the
  direct-hit draw to keep order. Code-reachable, but infrastructure rather than a one-file slice.

## 3. Recommendation

Dispatch rank 1 alone. One writer owns `src/sim/projectile_hit.rs` (one `continue` in `first_hit`)
and the new `src/sim/bullet_submerged_tests.rs`; no second writer, no worktree, no new `Unit` or
`Projectile` state, no data or asset change. Line-cap estimate: about 2 production lines in a
160-line file, roughly 90 lines of tests; `at_point_tests.rs` is unchanged. Proof before any
completion claim: a pinned red-then-green log with `first_hit` restored byte-identically for the
red run, the full gate log run unpiped by the coordinator, and PARITY row 4 wording only. The new
skip narrows row 4's bullet-path text; it closes no row and moves no count or bucket (81/36/1/6,
23/10/4, Open none). No capture: `first_hit` is sim-visible.

## 4. Blockers and facts for the coordinator

- Do not "fix" this by changing `submerged` itself. It is correct from #165 and is shared with
  `at_point`; the defect is that `first_hit` never calls it. Do not pass `DEEP_LEVEL 0.75` as its
  upper bound: the bundle's `h` is 1 (`c3:11954`) and `x` reaches 26 at depth 1 (`:12309`).
- The helper already checks `deep_cells == 0`, so an extra outer `f` gate (`c3:6268`) is redundant;
  adding one is harmless but not needed.
- For rank 2, put the `climb > 0` return at the call site, not in `explosion::knockback`: changing
  the shared helper would also alter the landed flame, arrow, stomp, toss and blast push paths and
  would need its own brief.
- For rank 2, reuse `blocked` from `apply_cause`; do not recompute the shield term. The bundle's
  `B.h` (`c3:10990-11026`) and `apply_cause` probe the same attacker position.
- The brief's visual-defect lead is exhausted under this scope: every item is a capture-scale art
  question or a misattribution (§0 item 3), not a code-testable fix without new art.
- Still deferred for the same reasons as prior feasibility reports: full projectile `alight` and
  arrow kindled arm, perch redirect, stuck-arrow decal, oil, away-from-fire blind guard, cosmetic
  blind marker, row 28 phases 2/3, flock filters, pose channels, live meat ramp, barrel
  burn/hp/landing/ram, blast peels and flying hats, row 75, row 78 and the wall raycast.
- No gate, test suite, build or capture was run in this lane. No completion claim about any
  implementation is made here.

Report path: `docs/reports/2026-12-17-next-slice-feasibility-11.md`.
Summary: after #165, two bounded bullet-path mismatches remain. Rank 1 is the swept bullet hit's
missing `submerged` skip (`c3:6325`, helper at `:12258-12262`): one `continue` in `first_hit`, a
fail-on-old test that compiles against `30a5487`, no new state. Rank 2 is the missing hit push and
`d >= 50 ? 0.22*l : 0` stun (`c3:6389-6395`), reachable with the Sniper's 70 damage. Rank 3 is
the Dragon/Giant deflect arm and needs a new projectile field. Brief line 13 misattributes visual
defects to field-pass-2 and brief line 7 cites a correction report that does not exist.
