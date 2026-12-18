# 2026-12-18: Giant Throw starts only the throw layer

Implementation of `docs/briefs/2026-12-18-giant-throw-single-layer.md`, the bounded
rank-1 slice from `docs/reports/2026-12-18-next-slice-feasibility-27.md`. One tree,
no worktree, no commit, no push, no PR, no capture, no GUI launch, no full gate.

## 0. Factual errors and corrections

1. **Stale HEAD and branch in brief line 13 and feasibility report §0(1) (report
   lines 10-13) and §4 (lines 124-126).** They call the source PR #184 head `5871aad`
   on `fix/grenadier-throw-sound`, still awaiting merge. At dispatch HEAD was `b39b1c1`
   (`docs: twenty-seventh residual slice feasibility`) on `fix/giant-throw-single-layer`,
   on top of the squash merge `6d98823` (`Grenadier and Giant launch emit Throw with named rows (#184)`).
   `git merge-base --is-ancestor 5871aad HEAD` exits 1, so `5871aad` is not on this branch,
   but `git diff --stat 5871aad HEAD -- src` is empty and `git show 5871aad:src/audio/route.rs`
   hashes to `d63ec2a04f2f4399d18e3837fbb388b153d90efc9fb66ea8a4a18e9e1bfced7c`, the pre-red file.
   The fail-on-old pin stays valid; only the HEAD/branch wording is wrong.
2. **Stale line-cap estimates in feasibility report §3 (lines 115-116).** It predicts
   `route.rs` 272 to about 275 and `throw_rows.rs` 143 to about 155; measured after
   `cargo fmt`: 278 and 172. Both caps still hold (throw_rows under 200, route.rs over at HEAD).
3. **Bundle citations and the correctness finding check out.** `c3:7529-7533` reads exactly
   as the report says, including `c3:7532`: `return b === h.e.Grenadier ? [l("grenade-pin"), t] : [t];`.
   The Giant takes the single `[t]` arm. `c3:7214` `throw: v(0.22, 1, 3)`, `c3:7216`
   `"grenade-pin": v(0.2, 1, 3, 0.06)`, `c3:7416-7418` `R(n)`, `c3:5080` Grenadier magnitude 1
   and `c3:21441` Giant magnitude 2 all match. The ring carries `who` at `src/audio/events.rs:92-109`,
   the mixer routes it at `src/audio/mixer/frame.rs:44-54`, and `src/sim/voices.rs:26-33` resolves a Giant to `Brush::Giant`.
   The brief's `events.rs:92-109` is correct but omits the `src/audio/` path.
4. **Report 26 §2 rank 2 and the landed report §2 remain wrong as recorded.** That text says the Giant "gains one `throw` layer" on a port arm that previously started two for every brush; feasibility report §0(3) already corrects it. No prior report was edited here.

## 1. Bundle evidence

- `c3:7529-7533`: `case f.d.Throw` returns `[l("shuriken-throw")]` for a Ninja,
  builds `const t = l("throw", Math.min(1.4, n), R(n))`, then returns
  `[l("grenade-pin"), t]` only for a Grenadier and `[t]` for every other brush,
  Giant included.
- `c3:7214`: `throw: v(0.22, 1, 3)`. With `v()`'s 0.08 default jitter
  (`c3:7194-7200`) the port row is `0.22/3/1/0.08`. `c3:7216`:
  `"grenade-pin": v(0.2, 1, 3, 0.06)` is `0.2/3/1/0.06` (`src/audio/names.rs:360-374`).
- `c3:7416-7418`: `R(n) = min(1.25, max(0.6, 1/sqrt(max(0.2,n))))`.
- `c3:5080`: a Grenadier's launch emits `Throw` at magnitude 1
  (`src/sim/attack_fire.rs:139-148`). `c3:21441`: a Giant's release emits
  `Throw` at magnitude 2 (`src/sim/giant_throw.rs:167-169`).

## 2. Production change

- `src/audio/route.rs:179-189`, the `Throw` arm: the `throw` layer is built once
  with `size.min(1.4)` gain and `size_rate(size)` rate. A Grenadier still gets
  `GrenadePin` pushed before it, so two named layers start. Every other brush,
  including Giant and `Who::NONE` (`Brush::Unknown`), gets `Named::new(thrown)`
  with the single `throw` layer. No new `Voice`, `Id`, `Row`, `Gate`, preset,
  delay, state, RNG draw or asset. `names.rs` row count stays 38. `Bow`,
  `BowDraw`, every `Shot`, all other arms, emitter sizes, the Giant's arc and
  every sim path stay byte-identical.
- Live effect: a Giant's thrown body starts one `throw` layer at priority 3,
  volume 0.22, gain `min(1.4,2)=1.4`, rate `R(2)≈0.707`, instead of an extra
  `grenade-pin` layer at priority 3, volume 0.2, gain 1, rate 1. The Grenadier
  keeps both named rows.

## 3. Foreground test results

All commands were foreground, unpiped and inside this repo. No full gate and no
`scripts/gate.sh` were run, by brief. Pre-existing warnings in
`chrome_controls_tests.rs`, `e2e_hover_tests.rs`, `arm_layer.rs` and
`terrain_ice_stroke_tests.rs` are unchanged; no new warning came from this change.

| Command | Result |
| --- | --- |
| `cargo fmt` then `cargo fmt --check` | exit 0, no output |
| `cargo test --lib throw_rows` | 5 passed, 0 failed |
| `cargo test --lib routing_key_rows` | 6 passed, 0 failed |
| `cargo test --lib coverage` | 12 passed, 0 failed |
| `cargo test --lib giant_tree` | 4 passed, 1 ignored (pre-existing bench) |
| `cargo test --lib attack_fire` | 12 passed, 0 failed |
| `cargo test --lib throw_rows` after red proof and restore | 5 passed, 0 failed |
| `cargo test --lib arrowhit_gain` | 4 passed, 0 failed |
| `cargo test --lib hatoff_gain_delay` | 4 passed, 0 failed |

Tests are deterministic: the mixer is seeded with `set_state(0)`, the route is
read through `Event::route`, and row values come from `GATES` via `Voice::gate`.
No assertion was relaxed or deleted; the three that encoded the old "two layers
for every brush" behavior were corrected. `bow_and_shot_arms_stay_put`, the
no-source `m.play(Sfx::Throw)` case and `Bounce`'s landed fold stay controls.
PR #185 CI was red on two existing gain-1 controls: `arrowhit_gain.rs:46-50` and
`hatoff_gain_delay.rs:59-64` still listed `Event::Throw` at gain 1, while the
verified no-source arm folds to gain 0.5 at n=0.5 (`c3:7531-7532`). Both drop
`Throw` from the gain-1 list and add explicit single-layer folded-gain/no-delay
assertions; unrelated Bow, BowDraw, Shot and Bounce assertions are unchanged.

## 4. Fail-on-old evidence

Checksums taken before the red run, after restoring old `route.rs`, and again
after putting the fixed file back (SHA-256):

```
69dcfa92d475a9fd94ef8f8bca4e24aad96405f0aa043cbb968ebc7304ddbab4  fixed route.rs before red
d63ec2a04f2f4399d18e3837fbb388b153d90efc9fb66ea8a4a18e9e1bfced7c  old route.rs from git show 5871aad:src/audio/route.rs
69dcfa92d475a9fd94ef8f8bca4e24aad96405f0aa043cbb968ebc7304ddbab4  fixed route.rs after restore
```

Only `src/audio/route.rs` was restored. The new tests name only symbols present
at `5871aad`, so the red run compiled and the failure comes entirely from the
old two-layer arm. Verbatim red output:

```
running 5 tests
test audio::throw_rows::bow_and_shot_arms_stay_put ... ok
test audio::throw_rows::throw_rows_follow_the_source_brush ... FAILED
test audio::throw_rows::throw_names_two_gated_arrow_layers ... ok
test audio::throw_rows::throw_folds_size_gain_and_rate ... ok
test audio::throw_rows::the_throw_sfx_starts_layers_by_brush ... FAILED

failures:

---- audio::throw_rows::throw_rows_follow_the_source_brush stdout ----

thread 'audio::throw_rows::throw_rows_follow_the_source_brush' (61318561) panicked at src/audio/tests/throw_rows.rs:112:9:
assertion `left == right` failed: Throw layer count moved for Who { brush: Giant, prop: false, undead: false, wet: false }
  left: 2
 right: 1
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace

---- audio::throw_rows::the_throw_sfx_starts_layers_by_brush stdout ----

thread 'audio::throw_rows::the_throw_sfx_starts_layers_by_brush' (61318558) panicked at src/audio/tests/throw_rows.rs:157:9:
assertion `left == right` failed: Throw start count for Who { brush: Giant, prop: false, undead: false, wet: false }
  left: 2
 right: 1


failures:
    audio::throw_rows::the_throw_sfx_starts_layers_by_brush
    audio::throw_rows::throw_rows_follow_the_source_brush

test result: FAILED. 3 passed; 2 failed; 0 ignored; 0 measured; 1705 filtered out; finished in 0.02s

error: test failed, to rerun pass `--lib`
```

Controls inside the red run stayed green: `bow_and_shot_arms_stay_put`,
`throw_names_two_gated_arrow_layers` and `throw_folds_size_gain_and_rate`
(Grenadier two-row behavior). After the restore, the checksum matched and the
same command was green again (5 passed). No reverted production file remains.

## 5. PARITY wording and scripted counts

Wording only, no status, count or bucket move:

- `PARITY.md:58` dated note: `c3:7532` names only `throw` for a Giant, so the
  route is brush-conditional; Giant starts one layer, Grenadier keeps both.
- `PARITY.md:143` row 80 table: a Giant's magnitude-2 `Throw` now starts only
  the named `throw` layer because every brush but Grenadier takes `[t]`;
  arc and RNG draws unchanged.
- `PARITY.md:199` section-3 clone: same brush-conditional route recorded.

Script check by section boundaries (`awk -F'|'`, section 2 lines 61-188,
section 3 lines 190-235, bucket labels normalised at `:`):

```
section2 rows 124 : invented 6 match 81 differs 36 missing 1
section3 bucket rows 37 : accepted by the rule 10 accepted divergence 23 deliberate addition 4 open 0
```

That is 124 rows, 81 match / 36 differs / 1 missing / 6 invented; 37
differs-or-missing rows in buckets 23/10/4 = 37, Open none.

## 6. Performance notes

No production path allocates, draws a sim RNG value or adds a name row. The arm
adds one `Brush` equality check and, for Giant and no-source callers, builds one
`Layer` instead of two. `Route::list` still fills the fixed `[Layer; MAX_LAYERS]`
array, now one slot for a Giant and two for a Grenadier. The mixer starts one
voice per Giant release instead of two; a Grenadier shot still starts two, both
on non-budgeted rows with no extra `start_voice` draw. Cold targeted compile
20.43 s, red recompile 7.01 s, restored recompile 5.71 s, warm targeted runs
0.02-0.12 s. No capture, GUI run or benchmark.

## 7. Line caps

| File | HEAD | Final |
| --- | --- | --- |
| `src/audio/route.rs` | 272 | 278 (already over at HEAD) |
| `src/audio/tests/throw_rows.rs` | 143 | 172 (under cap) |
| `src/audio/tests/arrowhit_gain.rs` | 51 | 64 (under cap) |
| `src/audio/tests/hatoff_gain_delay.rs` | 68 | 80 (under cap) |
| `PARITY.md` | 287 | 287 (wording only, no lines added) |
| `docs/reports/2026-12-18-giant-throw-single-layer.md` | new | see final `wc -l` |

No file was trimmed of code, comments or tests to meet a cap. `route.rs` grew by six formatted lines; `throw_rows.rs` grew by 29 lines for the brush-conditional and Giant cases.
`src/audio.rs` (484) was not touched.

## 8. Scope and files changed

The full gate and `scripts/gate.sh` were **not** run, by brief; the coordinator runs them. The HUD report edit in `docs/reports/2026-12-14-hud-pass.md`, `crops/` and all existing briefs and reports were left untouched.

- `src/audio/route.rs`
- `src/audio/tests/throw_rows.rs`
- `src/audio/tests/arrowhit_gain.rs` (PR #185 control fix)
- `src/audio/tests/hatoff_gain_delay.rs` (PR #185 control fix)
- `PARITY.md`
- `docs/reports/2026-12-18-giant-throw-single-layer.md` (new)
