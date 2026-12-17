# 2026-12-17: near-miss morale suppression

Implementation of `docs/briefs/2026-12-17-near-miss-morale-suppression.md`, the rank-1 slice
recommended by `docs/reports/2026-12-17-next-slice-feasibility-14.md`. One tree, no worktree.
Only the files listed at the end were written. No commit, push, tag, PR, capture, GUI launch or
full gate was run.

## 0. Factual checks and errors found

1. **Brief error (line 13, and line 3's base):** the branch is not at `f25ebd9`. HEAD is
   `03d9cb0` ("docs: fourteenth residual slice feasibility"), one commit above `f25ebd9`
   (#170). `git merge-base --is-ancestor f25ebd9 HEAD` returned 0, so `f25ebd9` is the
   production base exactly as the brief intends; the extra commit only adds feasibility-14.
   No production delta; the fail-on-old proof still compiles against `f25ebd9` behaviour.
2. **Feasibility-14 wording (line 69):** it calls both new `mod.rs` lines "`#[cfg(test)]
   #[path]` lines". One is the production `pub mod bullet_near_miss;` and one is the test
   wiring. Feasibility is unaffected; the 184-line estimate is also short (actual 186).
3. **Feasibility-14 estimates (lines 118-119):** `projectile_step.rs` 189 became 195, not
   "about 192" (the call site carries a three-line explanatory comment), tests became 160
   lines, not "about 110", and `mod.rs` 182 became 186, not 184. All four files remain under
   the 200-line cap, so the slice is still bounded.
4. Verified against the bundle: `c3:6335-6337` is the `else if (y < z)` / `n = M + 10` /
   `A < n*n && Object(B.x)(t,e)` arm; `B.x` is export `x` (`c3:10910-10912`), defined as
   `tt` at `c3:11228-11235`, which subtracts `morale.suppression` with a zero clamp and
   stamps `flinchAt`. The nonzero declarations are Cavalry `0.01` (`:15595`) and Ape `0.02`
   (`:17291`); the other ten `c3` declarations (`:1491`, `:2149`, `:5233`, `:5571`,
   `:12398`, `:15268`, `:20827`, `:21400`, `:22519`, `:23167`) and `module466.txt:75` are 0.
   The wall fraction is `z = t.walls.raycast(...)` at `:6303` with `W = z` at `:6305`; the
   port has no such raycast, so `t <= 1` is the bound. `first_hit` still takes `&World`
   (`src/sim/projectile_hit.rs:28`). All of feasibility-14's corrected facts hold.
5. **Feasibility-14 fail-on-old wording (line 85):** "red only on the Ape and Cavalry
   near-miss cases" is accurate at case level. In this run three of four *tests* failed: the
   Ape/Cavalry case, the plasma Ape band case, and the body-behind-a-hit Ape case; the
   zero-control test passed. Every red assertion is an Ape or Cavalry near-miss, as claimed.
6. No stale deferred `onPunctured` wording exists in `PARITY.md`. Its only mention is row
   58's landed Barrel terrain callback (`c3:18235-18244`), distinct from the inert
   unit-brush callback (`c3:6373-6378`) in feasibility-14 finding 7. Nothing was changed for it.
7. The pinned battle did **not** change: `golden_trajectory` still prints
   `fc1b6369baa50c3d` with 40 units, 1200 ticks, `done=false`, `winner=None`. No golden
   re-record, attribution note or assertion relaxation was needed.

## 1. Production

- `src/sim/morale_table.rs` gains `pub fn suppression(name: &str) -> f32`, the name-keyed
  helper beside `for_unit`: Ape `0.02`, Cavalry `0.01`, everything else `0.0`. No `Morale`
  field, constructor signature or data key changed.
- New `src/sim/bullet_near_miss.rs` holds `suppress(w: &mut World, p: &Projectile, from, to)`.
  It reuses `first_hit`'s segment projection and skip predicates: dead, same team,
  airborne, `p.passed`, `submerged(w, j)` and frozen aquatic. A body qualifies when
  `A >= (radius + extra)^2` and `A < (radius + extra + 10)^2` with `extra = 4` for plasma
  and `t <= 1`, then loses `suppression(name)` clamped at zero. Only nonzero brushes enter
  the temporary vector, so the common case allocates nothing. The inner strict bound is
  why a direct-hit body, including a non-nearest body inside the hit radius, takes no
  near-miss charge.
- `src/sim/projectile_step.rs` calls the pass before `first_hit`, gated on `!p.lobbed()`,
  after the wall/barrel handling and before the direct-hit arm. Wall crossings, plasma
  bursts, barrel shots, HP, push, stun, hat knock, sound and RNG draw order are untouched.
- `src/sim/mod.rs` declares the new production module and wires the test module.
- `flinchAt` and the duck render channel (`c3:24201-24203`) are deliberately absent: no
  port consumer exists, so adding them would turn this into a capture-dependent render slice.
  Wall ricochet Spark (new dust channel and capture) and deflect (a `wild` field across 57
  literals) remain deferred, as the brief requires.

## 2. Targeted tests

All run foreground with `cargo test --lib <filter>`; no full gate and no `scripts/gate.sh`.

| Run | Result |
|---|---|
| `cargo test --lib bullet_near_miss` | 4 passed, 0 failed |
| `cargo test --lib hit_shock` | 4 passed, 0 failed |
| `cargo test --lib bullet_hat_knock` | 6 passed, 0 failed |
| `cargo test --lib bullet_push` | 5 passed, 0 failed |
| `cargo test --lib golden_trajectory -- --nocapture` | 1 passed, digest `fc1b6369baa50c3d` |
| `cargo fmt` then `cargo fmt --check` | clean (no output, exit 0) |

`src/sim/bullet_near_miss_tests.rs` drives production `projectile_hits` with a built
`World`, `mk_unit`, `index_of` and a `Projectile`. Its oracles are transcribed constants
(`0.02`, `0.01`, `0.03` `hitShock`, near-miss `10`, plasma `4`); it does not call
`suppression()`. Cases: Ape `0.02` and Cavalry `0.01`; Soldier and Piranha zero; far miss
zero; exact outer boundary `A == (radius + 10)^2` zero; plasma band `radius + 4 .. radius
+ 14` with an outside control; a directly hit Ape taking only `0.03` while a second Ape
behind it still takes `0.02`. No existing assertion was relaxed.

## 3. Fail-on-old evidence

Production was restored to the `f25ebd9` behaviour by removing only the three-line call
block from `src/sim/projectile_step.rs`; the test module, new helper and new module file
stayed present but unreachable from the step. The test compiles against that production.

Before revert, `shasum -a 256 src/sim/projectile_step.rs src/sim/mod.rs` printed:

- `77a4e5990cd398aee154fae3d207ce697def80e1c36a5db9fba2faa873221d6e  src/sim/projectile_step.rs`
- `02be64fc0d87688ee899acfaa73c2daf599c310514718e19fb975c04cf4f6945  src/sim/mod.rs`

`cargo test --lib bullet_near_miss -- --nocapture` on reverted production:

```
running 4 tests
thread 'sim::bullet_near_miss_tests::plasma_band_runs_from_radius_plus_four_to_radius_plus_fourteen' panicked at src/sim/bullet_near_miss_tests.rs:115:5:
plasma near miss lost 0, want 0.02
thread 'sim::bullet_near_miss_tests::ape_and_cavalry_lose_their_exact_suppression' panicked at src/sim/bullet_near_miss_tests.rs:90:5:
Ape lost 0, want 0.02
thread 'sim::bullet_near_miss_tests::a_direct_hit_ape_takes_only_its_shock_and_a_body_behind_still_flinches' panicked at src/sim/bullet_near_miss_tests.rs:156:5:
body behind the hit lost 0, want 0.02
test sim::bullet_near_miss_tests::unlisted_units_near_misses_far_misses_and_the_boundary_lose_nothing ... ok
test result: FAILED. 1 passed; 3 failed; 0 ignored; 0 measured; 1645 filtered out; finished in 0.00s
```

The three red tests are exactly the nonzero near-miss cases; all zero controls and the
direct-hit-only shock stay green. Both files were then copied back byte-identically from a
private temp backup and the same two SHA-256 lines were printed again, matching the first
pair exactly. A re-run of `cargo test --lib bullet_near_miss` after restore returned
4 passed, 0 failed. No reverted production was left behind.

## 4. PARITY wording and counts

- Section 1: the stale "near-miss suppression stays deferred" phrase in the hat-knock note
  now reads "the flying-hat pool, RNG roll and deflect stay deferred; near-miss suppression
  landed later the same day (see below)". A new paragraph records the landed slice, its
  citations, the unchanged counts and the `onPunctured` check.
- Section 2 row 4: the Ours cell names `sim/bullet_near_miss.rs` and
  `sim/bullet_near_miss_tests.rs` with the `0.02` / `0.01` band and the separate pass; the
  Bundle cell adds `:6335-6338`, `:11228-11235`, `:15595`, `:17291`, `module466.txt:75`.
  Row 4 stays `differs` (accepted divergence).
- Section 3 row 4: notes the landed slice and that the bucket is unchanged.

Scripted check after the edits, using the two `awk` pipelines recorded in
`docs/reports/2026-12-17-bullet-submerged-skip.md`:

- Section 2: `rows 124`; `match 81`, `differs 36`, `missing 1`, `invented 6`.
- Section 3: `bucket rows 37`; `accepted divergence 23`, `accepted by the rule 10`,
  `deliberate addition 4`, Open none.

This matches the required 124 rows, 81/36/1/6 and 23/10/4 = 37. No row, count or bucket moved.

## 5. Performance

The pass adds one `O(units)` scan per non-lobbed projectile tick, using the same segment
projection `first_hit` already computes. It spends no RNG, emits no sound or dust, adds no
state and allocates only when an Ape or Cavalry actually qualifies. The pinned 1200-tick
battle hash is unchanged, so no new draw order or per-tick drift was introduced. No capture
was taken; morale is sim-visible and the targeted tests assert the exact deltas.

## 6. Line caps

`wc -l` after the final edit: `bullet_near_miss.rs` 65, `bullet_near_miss_tests.rs` 160,
`morale_table.rs` 181, `projectile_step.rs` 195, `mod.rs` 186. All under 200.

The lane did not run the gate; coordinator ran `scripts/gate.sh` in main session after lane stopped: `NEAR_MISS_SUPPRESSION_GATE_EXIT=0`, `FMT_OK`. Log `/tmp/bd-near-miss-suppression-gate.log`: `ok. 1632 passed; 0 failed; 17 ignored; finished in 261.49s`; `ok. 48 passed; 0 failed; finished in 60.88s`; `ok. 0 passed; 0 failed; finished in 0.00s`.

## 7. Changed files

- `src/sim/bullet_near_miss.rs` (new production module)
- `src/sim/bullet_near_miss_tests.rs` (new tests)
- `src/sim/morale_table.rs` (helper)
- `src/sim/projectile_step.rs` (call site)
- `src/sim/mod.rs` (module declaration and test wiring)
- `PARITY.md` (row 4 wording, citations, bucket note)
- `docs/reports/2026-12-17-near-miss-morale-suppression.md` (this report)

The untracked `docs/briefs/2026-12-17-near-miss-morale-suppression.md` was read only and not
edited. No prior report or brief was touched.
