# 2026-12-16 — Barrel shot-puncture fuse arm

Implementation of `docs/briefs/2026-12-16-barrel-shot-puncture-fuse.md`. Base `74eff67`
(`origin/main`); the branch `fix/barrel-shot-puncture` was at `1f565ae` when work began.
One tree, no worktree, no GUI launch, no commit or push. All citations `c3:N` are lines in
`docs/research/assets/c3e6031.pretty.js`.

## 1. Factual errors found in the brief and the feasibility report

- Brief: "current branch is `fix/barrel-shot-puncture` at `74eff67`" is wrong. Branch name
  is right; `git rev-parse HEAD` was `1f565aed25cb54d3563b0aaddfe00bc59edfc9db`
  (`docs: next residual slice feasibility`), one commit above base `74eff6737ab2ae9e9c5313f16acda0d838e1f703`.
  No source was edited at the stale base.
- Feasibility §2 fail-on-old method (`docs/reports/2026-12-16-next-slice-feasibility.md:71-74`)
  is not sufficient as written: `git show HEAD:src/sim/blasts.rs` has
  `apply_barrel_shot(w, seed)` with two arguments and `barrel_state::arm(w, pos)` with two,
  so the new four-argument tests cannot compile against it. The proof below instead restores
  only the old *behaviour* behind the new signature (3.5 s, no RNG) and compiles all new tests
  unchanged.
- Feasibility line 66, "Already-armed barrels keep the shorter timer", misstates the bundle.
  `onPunctured` tests `o = u.aimY[i] > 0` and short-circuits, so a later shot neither re-arms
  nor shortens an armed barrel; the `A()` min rule (`:18249-18254`) belongs to burn/damage/
  landing, not to this callback. The implementation early-returns on an armed barrel, so the
  existing fuse is unchanged. The port's `arm` keeps its min rule for touch and the chain.
- Feasibility line 132 advises "prefer a constant and a signature change over a new module",
  but the generalized function pushed `blasts.rs` to 213 lines. The repo's 200-line cap forced
  the new `src/sim/barrel_shot.rs` module (40 lines); `blasts.rs` is 182 again.
- The old production doc comment in `src/sim/blasts.rs` claimed the shot arm "needs penetration
  and armour-at-impact state this port has no counterpart for". That was false, as the
  feasibility §0.2 says; the comment is replaced with the bundle transcription. PARITY row 58
  carried the same claim and is corrected.
- Verified as correct: `c3:18235-18244` gate and fuses, `c3:6362` `p.pen > tt`, `c3:18109`
  density 2, `c3:3866-3868` arrow's three-argument call, and the 211/270/540 f32 tick counts.

## 2. Production change

- `src/sim/barrel_state.rs`: `BARREL_FUSE 3.5` unchanged; new `BARREL_SHOT_FUSE_FAST 4.5`,
  `BARREL_SHOT_FUSE_SLOW 9.0`, `BARREL_SHOT_GATE 0.6` with bundle citations; `arm(w, pos,
  seconds)` now takes the fuse length and keeps the existing min rule.
- `src/sim/terrain_consts.rs`: `BARREL_DENSITY 2.0` (`c3:18109`), the extracted literal beside
  `BARREL_RADIUS`.
- `src/sim/barrel_shot.rs` (new, re-exported from `blasts::apply_barrel_shot`): the arm
  decision transcribed from `onPunctured`:
  `(!e || !(o || rng.next() >= 0.6)) && (o || (aimY = time + (n ? 4.5 : 9)))`.
  An absent or non-barrel terrain does nothing; an already-armed centre returns before any
  RNG draw; a shot draws one `next_f32` and skips when the roll is `>= 0.6`; the fuse is 4.5 s
  when `penetration > 2` and 9 s otherwise; an arrow (`is_shot = false`) skips the gate and
  always takes 9 s.
- `src/sim/projectile_step.rs:121` passes `true, p.penetration`;
  `src/sim/projectile_arrow.rs:85` passes `false, 0.0`. Touch stays `BARREL_FUSE` and the 70 px
  chain still calls `chain_arm`, both unchanged. No new world state: uses `World::barrel_fuses`,
  `World::rng` and `Projectile::penetration`.

## 3. Executed fail-on-old proof

Scratch copy of the finished `src/sim/barrel_shot.rs` at a private `mktemp -d` path; checksum
before and after the proof:
`258e2a2e7a40174ddfcdadcd085f2602ad1efe54245364c91021ffdb9e9780a4`.

Overwrote only `apply_barrel_shot` with the pre-slice behaviour (always `arm(..., 3.5)`, no
RNG), behind the new four-argument signature so the new tests compile unchanged. No `git
reset`, `checkout`, `stash` or `clean` was used.

- `cargo test --lib barrel_shot_fuse_tests` exited 101:
  `test result: FAILED. 0 passed; 5 failed; 0 ignored; 0 measured; 1560 filtered out`.
  Exact assertion lines: `a_penetrating_shot_arms_the_4_5_second_fuse` left `Some(3.5)` right
  `Some(4.5)`; `penetration_at_the_density_boundary_takes_9_seconds` left `Some(3.5)` right
  `Some(9.0)`; `an_arrow_arms_9_seconds_without_a_gate_roll` left `Some(3.5)` right `Some(9.0)`;
  `shot_gate_skip_leaves_the_barrel_unarmed_and_draws_one_rng` left `Some(3.5)` right `None`;
  `an_already_armed_barrel_keeps_its_timer_after_a_later_shot` left `Some(3.5)` right `Some(4.5)`.
- `cargo test --lib barrel_fuse_tests` exited 101:
  `test result: FAILED. 3 passed; 1 failed; 0 ignored; 0 measured; 1561 filtered out`.
  `a_shot_arms_the_fuse_and_detonates_only_after_it_expires` failed "the shot did not arm the
  bundle's 9 s fuse" with left `Some(3.5)` right `Some(9.0)`.

Restored from the scratch copy; `shasum -a 256 src/sim/barrel_shot.rs` printed
`258e2a2e7a40174ddfcdadcd085f2602ad1efe54245364c91021ffdb9e9780a4` again, byte-identical.
After restore: `test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 1560 filtered out`
and `test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 1561 filtered out`, both exit 0.

## 4. Tests and pins

- `src/sim/barrel_shot_fuse_tests.rs` (new, 120 lines) owns the five new fail-on-old cases:
  gate skip (seed 1 first draw 0.691) with one RNG draw, `pen 3` 4.5 s, boundary `pen 2` 9 s,
  arrow 9 s with no gate draw (seed 8 first draw 0.883), and an armed barrel unchanged by a
  later shot. Ticks: 4.5 s = 270, 9 s = 540 decrements of `SIM_DT` in f32; 269/539 leave a
  positive residue.
- `src/sim/barrel_fuse_tests.rs`: the shot case now uses seed 0 (draw 0.124, below the gate),
  places its body 40 px away so touch cannot shorten the shot fuse, and asserts 9 s / 540
  ticks. Touch, 211-tick fixed fuse and 70 px chain assertions are unchanged.
- `src/sim/barrel_shot_tests.rs`: the two 211-pass loops were re-recorded to 212. The shot
  now arms 9 s, so the first `apply_barrels` pass decrements from 9 s before the body on the
  barrel shortens the fuse to 3.5 s; 211 passes from impact leave one decrement outstanding.
  The debug print confirmed `[(centre, 9.0)]` after the shot and `[(centre, 3.5)]` after one
  pass. No pin, radius, damage or falloff assertion was relaxed.
- `cargo test --lib --no-run` exit 0; `cargo fmt` and `cargo fmt --check` clean.
- `cargo test --lib barrel_shot_tests` after the re-record:
  `test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 1561 filtered out`, exit 0.
- The first full gate run exited 101 with exactly these two failures in the untouched pinned
  cases: `a_second_shot_finds_the_barrel_gone` line 128 "assertion failed" and
  `a_shot_that_reaches_a_barrel_detonates_it` line 93 "the shot barrel stayed in the world",
  `test result: FAILED. 1546 passed; 2 failed; 17 ignored`. That was a stale tick count, not a
  production defect; the 212-pass re-record above is the fix and the final gate is below.

## 5. PARITY wording and scripted counts

`PARITY.md` row 58 and the row-58 bucket line now record the landed shot arm with citations
`c3:18235-18244`, `:18239`, `c3:6362`, `:18109`, `:3866-3868`, correct the false armour-at-impact
claim, and move shot out of the deferred list (ram, burn and hp/landing stay deferred). Status
`differs` and bucket `accepted divergence` are unchanged, as required for an accepted arm.

Scripted recount from `PARITY.md`: section 2 rows 124, `match` 81 / `differs` 36 / `missing` 1 /
`invented` 6; section 3 rows 37, prefix-matched buckets 23 accepted divergence, 10 accepted by
the rule, 4 deliberate additions. All four figures match the brief.

## 6. Performance

The arm path adds one `w.barrel_fuses.iter().any` (O(fuses)) per puncturing shot and one
`next_f32` for an eligible shot. `prune` and `tick_fuses` remain O(terrains + fuses) with no
per-body rescan; `chain_arm` is unchanged. Longer shot fuses do not extend the touch-armed
barrels in `four_thousand_strokes`, which runs three ticks with no projectile phase. Fresh
timing after the final gate: `cargo test --lib sim::robustness_tests::four_thousand_strokes --
--exact` gave `test result: ok. 1 passed` in 30.25 s, wall 30.80 s (`FOURK_EXIT=0`), compared
with 54 s for the HEAD control and 37 s for the earlier fuse-slice fix
(`docs/reports/2026-12-16-barrel-fuse-slice-performance.md:15-17`). No stall returned.

## 7. Gate

Gate command: `scripts/gate.sh > /tmp/bd-barrel-shot-puncture-gate.log 2>&1; echo GATE_EXIT=$?`
run in the background; the complete output is the log named there. Result block:

```
GATE_EXIT=0
test result: ok. 1548 passed; 0 failed; 17 ignored; 0 measured; 0 filtered out; finished in 212.05s
test result: ok. 48 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 44.46s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

The first (failing) gate ran the library in 253.81 s; the final green run took 212.05 s.
No GUI capture was taken or needed; timing and RNG gates are sim-visible.

Line caps: `barrel_state.rs` 112, `blasts.rs` 182, `barrel_shot.rs` 40,
`projectile_step.rs` 184, `projectile_arrow.rs` 112, `barrel_fuse_tests.rs` 169,
`barrel_shot_tests.rs` 181, `barrel_shot_fuse_tests.rs` 120, `terrain_consts.rs` 39,
this report under 200.
Report path: `docs/reports/2026-12-16-barrel-shot-puncture-fuse.md`.
