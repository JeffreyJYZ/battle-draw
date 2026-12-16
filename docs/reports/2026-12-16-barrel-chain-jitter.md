# 2026-12-16 — Barrel chain-arm jitter

Implementation of `docs/briefs/2026-12-16-barrel-chain-jitter.md`, the bounded rank-1 slice
from `docs/reports/2026-12-16-next-slice-feasibility-2.md`. One tree, no worktree, no commit,
no push, no GUI launch. All actions were read from source, the extracted bundle and test logs.

## 0. Base and factual corrections

- Production base is `90ef86c` (PR #149). `git rev-parse --short HEAD` at execution is `d8b86b7`,
  a docs-only commit on `fix/barrel-chain-jitter` whose parent is `90ef86c` and which adds the
  brief and the feasibility report. So the brief's "branch at `90ef86c`" is stale at execution
  but the production bytes it names are the ones edited here. `git merge-base --is-ancestor
  90ef86c HEAD` returned 0.
- The bundle citations in the brief check out exactly. `c3:18220-18223` is `onDamaged`:
  `u.hp[i] > 0 || ((u.hp[i] = 1), A(t, i, 0.15))`. `c3:18249-18254` is `A`:
  `n = t.time + e * t.rng.range(0.6, 1.4)` with the shorter-of-existing min rule. Multiplying
  `0.15 * [0.6,1.4)` gives `[0.09,0.21)` s, 6-13 `SIM_DT` decrements at 1/60. The bundle has no
  explicit barrel-to-barrel call, so the port's 70 px chain stays a bounded stand-in, not a
  transcription.
- The feasibility report's corrected details were confirmed, not contradicted: the shot
  short-circuit (`c3:18237-18242`), the `aimX = 2/1` oil-pour consumer (`c3:18206`), the RNG
  placement (`mine_state::chain_arm`), the `arm` min rule, the 200-line cap and the unchanged
  PARITY counts all match the code. Its "`barrel_fuse_tests.rs` is 169 lines today" was true at
  `90ef86c`; the file is 192 after re-recording, still under the cap.
- No other factual error was found in the brief or the feasibility report.

## 1. Production

- `src/sim/barrel_state.rs` adds `BARREL_CHAIN_FUSE = 0.15`, `BARREL_CHAIN_JITTER_LO = 0.6`
  and `BARREL_CHAIN_JITTER_HI = 1.4` beside `BARREL_FUSE`, each cited to `c3:18220-18223` and
  `:18249-18254`. `chain_arm` still collects in-range barrel centres once in terrain order
  (`O(terrains)`), then draws one `w.rng.range(0.6,1.4)` per neighbour and passes
  `0.15 * roll` to the existing `arm` (`O(fuses)`). No new state field, no per-body rescan.
- `arm`'s min rule is untouched: a barrel already armed by touch (3.5 s) or shot (4.5/9 s) keeps
  the shorter jitter fuse, as the feasibility report requires.
- Touch still arms `BARREL_FUSE = 3.5` (`src/sim/blasts.rs:69`). Shot still arms 4.5 s above
  density 2 and 9 s otherwise through `src/sim/barrel_shot.rs`. The 70 px reach still uses
  `specials::BARREL_BLAST_RADIUS`. `mine_state.rs`, `specials.rs` and every other fuse path are
  byte-unchanged.
- `src/sim/blasts.rs` wires the new test module and updates two comments; no behaviour change.

## 2. Tests

New `src/sim/barrel_chain_jitter_tests.rs` (180 lines) drives `apply_barrels` and
`apply_barrel_shot` only, reading the public `w.barrel_fuses` table:

- `chain_arm_fuse_lies_in_the_bundle_jitter_bounds`: seed 1's neighbour fuse is in
  `[0.09,0.21)` and equals `0.15 * Rng::new(1).range(0.6,1.4)` exactly.
- `chain_arm_jitter_differs_across_rng_outcomes`: seeds 1 and 8 give different fuses, both in
  bounds.
- `chain_arm_draws_one_rng_per_neighbour_in_terrain_order`: two neighbours at +/-60 px are
  armed with seed 1's first two ordered draws, proving one draw per neighbour in terrain order
  before `barrel_death` consumes the blast draws.
- `direct_touch_still_arms_the_fixed_3_5_second_fuse`: touch arms 3.5 s on pass 1, no blast,
  detonation on pass 212, one `Explosion`.
- `shot_puncture_rules_stay_4_5_and_9_seconds`: penetrating shot 4.5 s, arrow 9 s.
- `chain_reach_stays_within_70_px`: a 70 px neighbour arms, a 71 px barrel does not.

`src/sim/barrel_fuse_tests.rs::the_70px_chain_arms_neighbours_through_the_same_fuse` was
re-recorded, not relaxed: its second loop changed from 211 passes to the exact seed-1 jitter
tick count derived from the bundle formula, with a strict `(6..=13)` window check, an early-blast
assertion still at one `Explosion`, and the final two-blast and damage assertions unchanged.

## 3. Fail-on-old proof

New production `src/sim/barrel_state.rs` was saved to a scratch copy with
`shasum -a 256 = 6c6dec17c1e72165d7ab54ac689c5efb7875c5c3da85d6be253101d52bff0f89`.
Only that file was then replaced with `git show HEAD:src/sim/barrel_state.rs` (old fixed-3.5 s
`chain_arm`), checksum `fdb051bb8f6c3ecc6e1a5ae6d520289062b7ed1d26136e5146a544ac8ea04e62`,
and both targeted suites were run against it.

Exact failing output (`cargo test barrel_chain_jitter`, exit 101):

```
test result: FAILED. 3 passed; 3 failed; 0 ignored; 0 measured; 1565 filtered out; finished in 0.00s
two seeds gave the same chain fuse: 3.5
chain fuse 3.5 is outside the bundle's 0.09..0.21 s window
assertion `left == right` failed: wrong first ordered draw
  left: Some(3.5)
 right: Some(0.17295569)
```

Exact failing output (`cargo test barrel_fuse_tests`, exit 101):

```
test result: FAILED. 3 passed; 1 failed; 0 ignored; 0 measured; 1567 filtered out; finished in 0.00s
the chained barrel never detonated
```

Production was then restored from the scratch copy and the checksum re-read as
`6c6dec17c1e72165d7ab54ac689c5efb7875c5c3da85d6be253101d52bff0f89`, byte-identical to the
pre-proof file. Both targeted suites passed on the restored production:

```
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 1565 filtered out; finished in 0.00s
test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 1567 filtered out; finished in 0.00s
```

## 4. PARITY

`PARITY.md` row 58 now records the landed `A(0.15)` chain jitter with bundle lines, the one-draw
per neighbour rule, the unchanged touch/shot fuses, and the stand-in caveat that the bundle has
no explicit barrel-to-barrel call. Its remaining deferred arms are named: burn (`c3:18161`),
landing (`:18245-18247`) and hp/landing fuses. The section 3 bucket row 58 wording was updated
from "fixed-3.5 s touch and chain" to "fixed-3.5 s touch, jittered 70 px chain" and section 5
records the deferred arms. Status stays `differs`, bucket stays `accepted divergence`.

Script check over the section 2 table and section 3 bucket labels:
`rows=124 counts={"match":81,"differs":36,"missing":1,"invented":6}
buckets={"accepted divergence":23,"accepted by the rule":10,"deliberate addition":4}`.
All counts unchanged. A first script pass read 22/9/4 because section 3 rows 87 and 88 carry
their bucket text merged into the "why" cell; prefix matching corrected it to 23/10/4, so the
brief's 23/10/4 = 37 is right.

## 5. Performance

`cargo test four_thousand_strokes -- --nocapture` passed in `30.75 s` of test time (cached
compile, `test result: ok. 1 passed`). The feasibility report asked
for a fresh measurement because shorter chain fuses change how long bodies survive; there is no
stall. This is a `cargo test`-wrapped, cache-warm figure and is not directly comparable to the
earlier direct-binary 37 s / 54 s control pair in
`docs/reports/2026-12-16-barrel-fuse-slice-performance.md`; the honest claim is "no stall,
30.75 s under cargo".

## 6. Gate

`scripts/gate.sh > /tmp/bd-barrel-chain-jitter-gate.log 2>&1; echo GATE_EXIT=$?` ran in the
background to completion: `GATE_EXIT=0` (covers `cargo fmt --check`, `cargo clippy`, `cargo test`
and `cargo build --release`). All three `test result:` lines:

```
test result: ok. 1554 passed; 0 failed; 17 ignored; 0 measured; 0 filtered out; finished in 213.79s
test result: ok. 48 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 44.82s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

Separate `cargo fmt` and `cargo fmt --check` both exited 0 before the gate; targeted test
exits were 0 after the byte-identical production restore. No commit, tag, push or PR.
