# 2026-12-18: Strike animal-call random gates

Implementation of `docs/briefs/2026-12-18-strike-random-layer-gates.md`. One tree, no worktree, no commit, push, tag or PR. No full gate run; the coordinator owns it.

## 0. Factual checks and corrections

1. Brief line 13 calls `10ba8d8` the "current source". PR #176 merged as `c8c88e4`; HEAD at edit time was `50dc841`, the feasibility-19 report commit on `fix/strike-random-gates`. `git diff --stat 10ba8d8 HEAD` listed only that report and this slice's brief, so both production files were byte-identical to the named fail-on-old base. The base is valid; the wording is stale.
2. Feasibility-19 section 2 lists only `tests/route.rs:21-29`, `tests/risen_voice.rs:90` and the two random-0.0 two-layer tests as affected. It missed `src/audio/tests/emit.rs:57-82`: `every_named_melee_arm_sounds_with_its_own_preset` asserted the first started voice's preset. With the gate live, a low sim draw makes the Rat call (Roar) outrank RatBite (Bite), so it reddened. Fixed by reading the preset on the named base voice; the mapping assertion still checks the same voice-to-family pairs.
3. Feasibility-19 prescribes Boar `random = 0.0, size = 1.0` at `tests/risen_voice.rs:90`. The risen Boar is undead, so draw 0.0 also satisfies the zombie extra `t && n < 0.2` (`arms_combat.rs:16`) and yields `[Boar, Zombie]`. Draw 0.3 clears the extra and stays under the boar 0.45 gate; that is what the corrected assertion uses.
4. Feasibility-19 says tests pin "each six gates" and Snake/Slime size gains. `Voice::Giant` and `Voice::Slime` are empty bank names (`voice.rs:97-111`), and `layered` (`route.rs:120-137`) drops empty named voices for every known brush. Neither the Giant call nor Slime's gain is observable through `Route::voices()` or the mixer. Tests pin the five audible gates and Snake's gain and rate; the Giant branch is fixed in production by inspection and Slime's gain law is unchanged by this slice.
5. Feasibility-19's line-cap estimate says `route.rs 240 unchanged`. That file was already over the 200-line cap at 240; this slice swaps one token at line 235 and adds no line. `emit.rs` was already over at 208 and grew to 214, recorded in section 6.
6. Feasibility-19 says "wired at `tests.rs:194`". Actual wiring is `#[path]` at `tests.rs:192` and `mod strike_random_gate;` at `:193`.

## 1. Bundle behavior and production change

The Strike IIFE `(b,t,e,n,o)` is called `(b,y,n,o,l)` at `c3:7560-7561` and `:7619`. Outer `L(t,e,n,o)` (`c3:7419`) receives `s.size[e]` as its size argument and `Math.random()` as its random argument at `:8156-8161`. Inside the IIFE, `e` is that size and `n` is that random draw.

- Zombie extra `t && n < 0.2` at `:7562`; Giant `n < 0.15` at `:7579`; Ape `n < 0.3` at `:7584`; Boar `n < 0.45` at `:7590`; Rat `n < 0.5` at `:7594`; Alligator `n < 0.25` at `:7601`.
- Snake and SnakeSnap gains at `:7607-7608` and Slime gain at `:7613` use `e`, the size. No `...r` on Cheetah, Giant, Snake, Slime, Dragon or Frog.
- `Event::Strike` at `route.rs:235` now passes the existing `random` argument: `arms_combat::strike(who, size, random)`. `arms_combat.rs:14` takes `random: f32`. The six gates at `:16`, `:34`, `:41`, `:48`, `:55` and `:65` read `random`; the false size-gated comment at `:11-13` is corrected. Gains at `:74-91`, every voice name, gain, rate, delay, key, preset and the Trample arm stay byte-identical.
- Live melee strikes emit size 1.0 (`sim/attack.rs:116-124`) and Giant swings size 2.0 (`sim/giant_swing.rs:35-36`). Both were above every old magnitude threshold, so these calls almost never sounded; now each appears when the event draw falls under its bundle threshold.

## 2. Foreground test results

`cargo fmt` and `cargo fmt --check` both clean; no unrelated file was reformatted.

- `cargo test strike_random_gate`: 4 passed, 0 failed, 0 measured, 1670 filtered out.
- `cargo test audio::`: 155 passed, 0 failed, 0 ignored, 0 measured, 1519 filtered out. Covers the new module, the corrected `route_tests`, `risen_voice_tests` and `emit` assertions, and all other audio, mixer, gate, shock and battle routing tests.

Seven pre-existing compiler warnings in unrelated test files remain; none comes from the new module.

## 3. Fail-on-old evidence

Both production files were copied to a scratch dir, restored from `git show 10ba8d8:<path>`, tested, then copied back. `shasum -a 256` before and after matched for both files, and `diff` of the two checksum files printed nothing.

New gate test against `10ba8d8` production:

```
test audio::tests::strike_random_gate::non_gated_arms_ignore_the_draw ... ok
test audio::tests::strike_random_gate::the_empty_giant_call_leaves_its_audible_layers_unchanged ... ok
test audio::tests::strike_random_gate::snake_gain_and_rate_still_read_size ... ok
test audio::tests::strike_random_gate::animal_calls_switch_on_the_draw_at_both_sizes ... FAILED
thread '...' panicked at src/audio/tests/strike_random_gate.rs:33:13:
Zombie low draw, size 1: [ZombieBite]
test result: FAILED. 3 passed; 1 failed; 0 ignored; 0 measured; 1670 filtered out
```

Checksums, identical before and after restore:

```
e54acb1150c4ff43b7232f7a182bf6fad2c70c04b9ba67fcbef1436347d3781a  src/audio/route.rs
ede4d9d32987e776a5ca30fff563cfc8aadd5a44df6d6c34f4f187133d13a40e  src/audio/route/arms_combat.rs
```

Corrected existing assertions against the same old production:

- `cargo test audio::route_tests` exited 101. `a_strike_layers_its_voices` failed at `src/audio/tests/route.rs:27`: left `[Heavy]`, right `[Heavy, Roar]`; `7 passed; 1 failed`.
- `cargo test audio::risen_voice_tests` exited 101. `kept_boar_is_unchanged_by_the_risen_resolution` failed at `src/audio/tests/risen_voice.rs:92`: left `[]`, right `[Boar]`; `2 passed; 1 failed`.
- The same byte-identical checksum comparison held for both files after this second run.

Only the new gate assertions and the two corrected size-gating assertions go red on old production; every control stays green.

## 4. PARITY wording and scripted counts

`PARITY.md:131` (row 80, section 2) now records that the six Strike animal calls gate on the event draw at `c3:7560-7619`, `:8160`, at the bundle's 0.20/0.15/0.30/0.45/0.50/0.25 thresholds, with Snake/Slime gains still on size `e` (`:7607`, `:7613`), and that the Giant call is an empty bank voice. `PARITY.md:187` (row 80, section 3) carries the same bucket wording in short form. No status, count or bucket moved.

Awk over `| <id> | ... | status |` rows, section 2 lines 48-176: 124 rows, `match 81`, `differs 36`, `missing 1`, `invented 6`. Section 3 lines 177-223: 37 rows, accepted divergence 23, accepted by the rule 10, deliberate additions 4, open 0.

## 5. Performance notes

One extra `f32` argument flows from `Event::route` into the Strike arm. The draw is the ring's existing fourth argument (`c3:8160`, `route.rs:158`); no RNG draw, state field, allocation, sound, preset, limiter key, emitter magnitude, sim digest or capture changed. Each branch still names the same fixed set of layers; only whether an already-defined animal call is named changes.

## 6. Line caps

| File | Before | After | Note |
|---|---|---|---|
| `src/audio/route.rs` | 240 | 240 | Pre-existing over cap; one token swapped, no growth |
| `src/audio/route/arms_combat.rs` | 129 | 129 | Comment and six gates swapped in place |
| `src/audio/tests.rs` | 193 | 195 | Two wiring lines |
| `src/audio/tests/route.rs` | 188 | 189 | One comment line added |
| `src/audio/tests/risen_voice.rs` | 91 | 93 | Two comment lines added |
| `src/audio/tests/emit.rs` | 208 | 214 | Pre-existing over cap; six lines for the named-voice preset lookup |
| `src/audio/tests/strike_random_gate.rs` | new | 108 | Under cap |

`PARITY.md` and this report are docs, not source or test files.

## 7. Scope and gate

No full gate or `scripts/gate.sh` was run, as the brief requires. The coordinator runs it in the main session. `docs/reports/2026-12-14-hud-pass.md`, `crops/`, `docs/briefs/2026-12-18-strike-random-layer-gates.md`, `docs/reports/2026-12-18-next-slice-feasibility-19.md` and all other reports and source files were left untouched. No commit, push, tag or PR was made.

Changed files: `src/audio/route.rs`, `src/audio/route/arms_combat.rs`, `src/audio/tests.rs`, `src/audio/tests/strike_random_gate.rs` (new), `src/audio/tests/route.rs`, `src/audio/tests/risen_voice.rs`, `src/audio/tests/emit.rs`, `PARITY.md`, `docs/reports/2026-12-18-strike-random-layer-gates.md` (new).
