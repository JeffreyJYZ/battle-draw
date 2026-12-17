# 2026-12-17: swept bullet hit push and stun

Implementation of `docs/briefs/2026-12-17-bullet-hit-push-stun.md`, the bounded
rank-2 slice recommended by `docs/reports/2026-12-17-next-slice-feasibility-11.md`.
One tree, no worktree, branch `fix/bullet-hit-push-stun` at `e19ae14`. No commit,
push, tag, PR, full gate, `scripts/gate.sh`, GUI launch or capture.

## 1. Production summary

A swept bullet hit now applies the bundle's `B.p` push and damage-based stun.
`src/sim/projectile_hit.rs` gains `bullet_hit_push` plus its three constants,
and `src/sim/projectile_step.rs` calls it once immediately after
`damage::apply_cause` returns `blocked` (`c3:6386`). The helper:

- returns early when `w.units[j].stance.climb > 0` (`c3:11238`);
- normalises the shot segment `to - from` and calls `explosion::knockback`
  (`c3:11236-11242`) with push `1 * damage * blocked` (`BULLET_PUSH` 1.0 at
  `c3:6394`) and stun `if damage >= 50 { 0.22 * blocked } else { 0 }`
  (`c3:6395`);
- delegates the `push / max(0.25, mass)` division and the stun `max` to the
  existing shared helper, so no physics is duplicated.

The call site is in the shared sweep only. Plasma still bursts and returns
before it, arrows and flames dispatch to their own paths earlier, and lobbed
grenades skip the unit-hit arm. Damage, cause, hit count, sound kind, shield
density and penetration arithmetic are byte-identical. No new `Unit` or
`Projectile` state, no data or asset change, no draw-path change.

`src/sim/mod.rs` hooks `#[cfg(test)] mod bullet_push_tests;` beside the other
sim test modules. The new `src/sim/bullet_push_tests.rs` drives production
`projectile_hits`.

## 2. Bundle lines verified

- `docs/research/assets/c3e6031.pretty.js:6386`: `l = Object(B.h)(t, Y, p.damage[e], c)`.
- `:6387`: `h = Math.sqrt(F)`, where `F = N*N + I*I` and `N`, `I` are `vx*dt`,
  `vy*dt` (`:6294-6298`). The port's `to - from` is the same vector.
- `:6389-6395`: `Object(B.p)(t, Y, N/h, I/h, 1*d*l, d >= 50 ? 0.22*l : 0)`.
- `:10913-10915`: export `p` resolves to `et`.
- `:11236-11242`: `et`: `if (u.climb[e] > 0) return; l = push / max(0.25, u.mass[e]);`
  `vx += n*l; vy += o*l; c > stun && (stun = c)`.
- `assets/data/unit-stats.json:4`: Sniper `damagePerHit` 70, jitter 10, so every
  shot is at or above the 50 threshold; `:2` Soldier 30 is the below-threshold
  case; `:5` Roman `block` 0.65 and `mass` 1.4 give `blocked = 0.35`.
- `src/sim/damage.rs:72-95,195`: `apply_cause` returns the same shield
  multiplier `m = 1 - shield_block(...)`, so `blocked` is the bundle's `l`.

The brief's `c3:6389-6395` citation and feasibility-11's rank-2 citations are
correct.

## 3. Targeted tests

No full gate was run here. `cargo fmt` then `cargo fmt --check` were clean;
`--check` was also clean after the final restore.

| Command | Result |
|---|---|
| `cargo test sim::bullet_push_tests` | 5 passed, 0 failed |
| `cargo test sim::bullet_submerged_tests` | 4 passed, 0 failed |
| `cargo test a_bullet_stops_at_a_wall` | 1 passed, 0 failed |
| `cargo test a_lobbed_projectile_bounces_off_a_wall_at_half_speed` | 1 passed, 0 failed |
| `cargo test penetration_` | 7 passed, 0 failed |
| `cargo test sim::projectile_path_tests` | 6 passed, 0 failed |
| `cargo test shield_facing` | 3 passed, 0 failed |
| `cargo test eye_shot_arrow_blinds` | 1 passed, 0 failed |
| `cargo test sim::roman_shield_block_tests` | 2 passed, 0 failed |
| `cargo test sim::determinism_tests` | 1 passed, 0 failed after re-record |

The step, penetration and arrow block-sound modules are nested under
`sim::projectile_step` / `sim::projectile_arrow`, so their earlier module-path
filters selected zero tests; the name filters above run the real fixtures. No
test was skipped or relaxed. The new module pins a 70-damage push of 70 and stun 0.22, a
30-damage push of 30 with zero stun, the inclusive 50 threshold, the
shield-scaled Roman case (push 17.500002, stun 0.077) and a `climb > 0` victim
that takes damage but no push or stun. Every expected value is an independent
local transcription of the bundle numbers; the test reads no new production
symbol. The seven pre-existing compiler warnings in unrelated test files were
present before this slice and were not changed.

## 4. Fail-on-old evidence

Checksums before the temporary revert and after the byte-identical restore:

```
a37090876f27a205bfa4b2b9643371855867f5e1a670ef87fb16d612ab2f0c10  src/sim/projectile_step.rs
b67f0288f199cd01982c7c9d210ad9c7e048e13b65e195d1d953bf28b63ef6d3  src/sim/projectile_hit.rs
```

With only the `bullet_hit_push(w, j, from, to, p.damage, blocked);` call removed
from the final production shape, `cargo test sim::bullet_push_tests` compiled
and failed exactly on the push/stun cases:

```
running 5 tests
test sim::bullet_push_tests::climbing_body_takes_damage_but_no_push_or_stun ... ok
test sim::bullet_push_tests::stun_threshold_is_inclusive_at_fifty ... FAILED
test sim::bullet_push_tests::light_bullet_pushes_without_stun ... FAILED
test sim::bullet_push_tests::shield_scales_push_and_stun_by_blocked ... FAILED
test sim::bullet_push_tests::heavy_bullet_pushes_and_stuns ... FAILED

---- sim::bullet_push_tests::stun_threshold_is_inclusive_at_fifty stdout ----
thread 'sim::bullet_push_tests::stun_threshold_is_inclusive_at_fifty' (58114550) panicked at src/sim/bullet_push_tests.rs:93:5:
stun at 50 0
---- sim::bullet_push_tests::light_bullet_pushes_without_stun stdout ----
thread 'sim::bullet_push_tests::light_bullet_pushes_without_stun' (58114548) panicked at src/sim/bullet_push_tests.rs:85:5:
push 0, want 30
---- sim::bullet_push_tests::shield_scales_push_and_stun_by_blocked stdout ----
thread 'sim::bullet_push_tests::shield_scales_push_and_stun_by_blocked' (58114549) panicked at src/sim/bullet_push_tests.rs:102:5:
push 0, want 17.500002
---- sim::bullet_push_tests::heavy_bullet_pushes_and_stuns stdout ----
thread 'sim::bullet_push_tests::heavy_bullet_pushes_and_stuns' (58114547) panicked at src/sim/bullet_push_tests.rs:77:5:
push 0, want 70

test result: FAILED. 1 passed; 4 failed; 0 ignored; 0 measured; 1625 filtered out; finished in 0.00s
```

The control stayed green and all four push/stun cases went red. After restoring
the call, the two checksums matched the pre-revert pair and
`cargo test sim::bullet_push_tests` was 5 passed, 0 failed. Captured output
files were removed in the same turn. No production file was left reverted.

## 5. Golden trajectory

`sim::determinism_tests::golden_trajectory_is_the_same_on_every_platform`
went red on the first green run:

```
golden trajectory digest fc1b6369baa50c3d · 40 units · 1200 ticks · done=false · winner=None · macos aarch64
  left: 18166222827683122237
 right: 16299128640109751920
```

With the push call removed, `cargo test sim::determinism_tests` passed at the
old digest, so the drift is caused solely by this slice and not by an earlier
one. The change is intended, so `src/sim/determinism_tests.rs` re-recorded
`GOLDEN` from `0xe232_2324_4623_2e70` to `0xfc1b_6369_baa5_0c3d` with a dated
note. Drawing, seed `0x5eed`, 1200 ticks, 40 units, `done=false` and
`winner=None` are unchanged; no assertion was relaxed. The re-run passed.

## 6. PARITY wording and scripted counts

Row 4's Delta cell records the landed push/stun, its `c3:6389-6395` and
`c3:11238` citations and the five new cases. The section-1 narrative records
the same landing, the unchanged status and the golden re-record. Row 4 stays
`differs` (accepted divergence); no row, count or bucket moved.

Script check after the edits:

```
awk '/^## 2\. Feature parity/{s=2;next} /^## 3\./{s=0} s==2 && /^\| [0-9]+[abc]? \|/{r++; split($0,a,"|"); st=a[4]; gsub(/^ +| +$/,"",st); c[st]++} END{print "rows",r; for(k in c) print k,c[k]}' PARITY.md
rows 124 / match 81 / differs 36 / missing 1 / invented 6

awk '/^## 3\. Buckets/{s=3;next} /^## 4\./{s=0} s==3 && /^\| [0-9]+[abc]? \|/{r++; split($0,a,"|"); b=a[4]; gsub(/^ +| +$/,"",b); if(b ~ /^accepted divergence/) b="accepted divergence"; if(b ~ /^accepted by the rule/) b="accepted by the rule"; c[b]++} END{print "bucket rows",r; for(k in c) print k,c[k]}' PARITY.md
bucket rows 37 / accepted divergence 23 / accepted by the rule 10 / deliberate addition 4
```

`Open: none` is unchanged.

## 7. Facts flagged in the brief or feasibility report

1. Feasibility-11 line 92 says "no existing test pins a bullet-hit victim's
   velocity". Literally true, but it omitted the whole-trajectory golden pin.
   `sim::determinism_tests` went red and had to be re-recorded (section 5).
2. Feasibility-11 line 114 recommends putting the `climb > 0` return "at the
   call site, not in `explosion::knockback`". The return is in the new
   `bullet_hit_push` call-site helper, not in the shared knockback helper, so
   the landed arrow, flame, stomp, toss and blast push paths are unchanged.
3. The new module is hooked with `#[cfg(test)] mod bullet_push_tests;` in
   `src/sim/mod.rs`, not beside `projectile_step.rs`. This matches every other
   sim test module and is a wiring choice, not a report error.
4. Brief lines 13 and 29 check out: branch and HEAD are as named, and the
   scripted PARITY counts and buckets hold after the edits.
5. Rank-3 Dragon/Giant deflect, flame grid-cell order and every other
   divergence row stay deferred.

## 8. Performance and scope notes

- One extra function call and one `sqrt` per struck body in the bullet path;
  no allocation, no new state, no data or asset change.
- `explosion::knockback` is already constant time over the unit's mass, so the
  hit arm stays O(1) beyond the existing loop. Targeted sim tests finish in
  0.00 s; test-target compilation from a cold incremental state took 20 to
  24 s.
- `wc -l`: `projectile_step.rs` 187, `projectile_hit.rs` 192,
  `bullet_push_tests.rs` 116, `determinism_tests.rs` 162, `mod.rs` 177,
  `PARITY.md` 253. All changed source and test files are at or under 200.
- No capture, GUI launch or probe. The push and stun are sim-visible, so a
  capture would add no evidence.
- The lane did not run `scripts/gate.sh`; coordinator ran it in main session after lane stopped: `BULLET_PUSH_GATE_EXIT=0`, `FMT_OK`. Log `/tmp/bd-bullet-hit-push-stun-gate.log`: `ok. 1613 passed; 0 failed; 17 ignored; finished in 94.31s`; `ok. 48 passed; 0 failed; finished in 39.83s`; `ok. 0 passed; 0 failed; finished in 0.00s`.

Report path: `docs/reports/2026-12-17-bullet-hit-push-stun.md`.
