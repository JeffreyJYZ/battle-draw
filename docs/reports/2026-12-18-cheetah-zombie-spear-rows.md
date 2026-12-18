# 2026-12-18: CheetahHit, ZombieBite and Spear named gate rows

Implementation of `docs/briefs/2026-12-18-cheetah-zombie-spear-rows.md`. One tree, no worktree. No commit, push, tag, PR, gate or `scripts/gate.sh` run. Full gate and CI watch are left to the coordinator.

## 1. Production summary

Three reachable named voices now carry their own gate rows instead of falling back to their preset's representative. All edits are in `src/audio/names.rs`: `COUNT` 18 to 21, three appended `Id` variants, three `Rows` constants, three `GATES` entries and three `Voice::gate()` arms. The `Id` variants are appended after `RatBite` and the `GATES` entries are appended in the same order, so every existing discriminant index into `GATES` and `Gates::asked` is unchanged (`gates.rs:97`, `mixer.rs:130`, `mixer/play.rs:65-76`). No budget or exemption was added: all three entries are `gated(row, None, false, false)`.

- `Voice::CheetahHit` (`voice.rs:40`, named by Hurt at `route/arms.rs:63-64`) now reads `v(0.2, 2, 3, 0.08)` at priority 3 and volume 0.2, instead of Roar's `0.5/10/1/0.05` (`presets.rs:151-153`).
- `Voice::ZombieBite` (`voice.rs:14`, named by Strike at `route/arms_combat.rs:17-22`) now reads `v(0.17, 2, 3, 0.08)` at priority 3 and volume 0.17, instead of Bite's `0.3/6/2/0.08` (`presets.rs:119-120`).
- `Voice::Spear` (`voice.rs:16`, named by Strike at `route/arms_combat.rs:25-26`) now reads `v(0.187, 2, 3, 0.08)` at volume 0.187 and jitter 0.08, instead of Hit's `0.25/3/2/0.1` (`presets.rs:117-118`). Priority 3 and the two-start window are unchanged.

Presets, gain folds, rate, delay, layer counts, RNG draws, the `size < 0.4` Hurt drop gate, the `random < 0.2` extra Zombie call and the Ninja 0.9 gain / 1.1 rate fold stay byte-identical. No other voice, preset, row, sim, emitter or asset was touched.

## 2. Bundle lines verified before editing

Read from `docs/research/assets/c3e6031.pretty.js`, `v()` argument order volume / max / priority / jitter (`:7194-7204`):

- `:7230` `"boar-hit": v(0.2, 2, 3, 0.08)` and `:7231` `"cheetah-hit": v(0.2, 2, 3, 0.08)`, both without `perSecond`, `burst` or `always`. Cheetah is named in Hurt at `:7510`.
- `:7248` `spear: v(0.187, 2, 3, 0.08)` and `:7249` `"zombie-bite": v(0.17, 2, 3, 0.08)`, both without a budget or exemption. Spear is named for Roman and Cavalry at `:7566-7568` and for Ninja at `:7572` as `o("spear", 0.9, 1.1)`. Zombie-bite is named for an undead Zombie or person at `:7563-7564`.
- The three rows sit outside the budget block `:7225-7280`, so no `perSecond` value was invented.

All three values quoted by the feasibility report (§2 ranks 1 to 3) match the bundle exactly. The report's rank-1 recommendation to dispatch alone was a scope recommendation, not a factual error; the brief widened scope to ranks 1 to 3 because all three have verified values in the same bounded file.

## 3. Foreground tests

All runs were foreground. `cargo fmt` then `cargo fmt --check` both passed with no output.

- `cargo test --lib cheetah_zombie_spear_rows`: `ok. 4 passed; 0 failed; 0 ignored; 0 measured; 1688 filtered out; finished in 0.04s`.
- `cargo test --lib audio::`: `ok. 173 passed; 0 failed; 0 ignored; 0 measured; 1519 filtered out; finished in 0.75s`. This includes the pre-existing `boar_rat_audio_rows`, `name_rows_spell_hit`, `name_tests`, `route_tests`, `gates`, `strike_random_gate`, `hatoff_gain_delay` and `shot_sniper_row` modules. No assertion was relaxed and no test was removed.

The new module is `src/audio/tests/cheetah_zombie_spear_rows.rs`, wired by one `mod` block appended after `audio.rs:468`. It names no `Id`, `Gate`, `Rows`, `COUNT` or other symbol added by this slice, so it compiles against the pre-slice source. Its four tests pin each added row's voice, preset, priority and gain band, plus the Roman/Ninja rate and gain fold, the Zombie extra-call gate and controls for Boar, Giant, Soldier, Alligator and Rat, and the `size < 0.4` drop gate.

## 4. Fail-on-old evidence

Worktree source was saved and checksummed, then `src/audio/names.rs` was temporarily replaced with `git show HEAD:src/audio/names.rs`, leaving the new test module in place. `HEAD` is the merged #180 base plus the feasibility document; the source files in the diff between the PR head `e7bed80` and `HEAD` are byte-identical, so this is the same pre-slice source the brief names.

- Pre-restore SHA-256: `a7be0df27b89e83c5665d9d9dbfebf21a68c9b41728e274dd1f5bdf6a2bce7d7`.
- Old `names.rs` SHA-256: `c656d6304fe8dd2a3eef93d46fd7af00532d3e4dcc1ef36b06f093db7ab626c5`.
- `cargo test --lib cheetah_zombie_spear_rows` on old source: exit `101`, `test result: FAILED. 1 passed; 3 failed; 0 ignored; 0 measured; 1688 filtered out; finished in 0.04s`. The control test stayed green.
- Exact failures:
  - `cheetah_hurt_uses_its_own_name_row` at `cheetah_zombie_spear_rows.rs:48`: `assertion left == right failed: cheetah-hit priority`, `left: 10`, `right: 3` (Roar representative).
  - `zombie_strike_uses_its_own_name_row` at `:73`: `assertion left == right failed: zombie-bite priority`, `left: 6`, `right: 3` (Bite representative).
  - `spear_strike_uses_its_own_name_row` at `:90`: `spear gain 0.26259002 at state 0` (Hit representative 0.25 with jitter, outside the `0.187 * [0.85, 1.15]` band).
- Restore SHA-256: `a7be0df27b89e83c5665d9d9dbfebf21a68c9b41728e274dd1f5bdf6a2bce7d7`, matching the pre-restore value. Production was restored byte-identically and the green audio run above was executed after the restore. No reverted production was left in the tree.

## 5. PARITY wording and scripted counts

`PARITY.md` section 1 gained one paragraph recording the three rows and the 18 to 21 gated-name change. Section 2 row 79 changed "All 18 gated rows" to "All 21 gated rows" and its `names.rs:77-288` citation became `names.rs:77-324`; row 80 changed "The 18 gated names" to "The 21 gated names", its citation likewise, and its text now names the three new rows with their bundle values and cites `c3:7231`, `:7249`, `:7248`. Section 3 row 80 now records the three rows and 21 gated names. No status, count or bucket row moved.

Scripted count over `PARITY.md` after the edits: section 2 has 124 rows with `match=81`, `differs=36`, `missing=1`, `invented=6`; section 3 has `accepted divergence=23`, `accepted by the rule=10`, `deliberate addition=4`, `open=0`, total 37. Counts and buckets are unchanged.

## 6. Performance and line caps

Three extra `Gate` structs in a static array and three match arms add no allocation, no per-frame work for voices that do not name these sounds, and no new RNG draw. The audio module's 173 tests finish in 0.75 s and the four new tests in 0.04 s, so no measured performance regression.

`wc -l`: `src/audio/names.rs` 288 to 324 (+36), `src/audio.rs` 468 to 472 (+4), `src/audio/tests/cheetah_zombie_spear_rows.rs` 148, `PARITY.md` 279 to 281. The new test module is under the 200-line cap. `names.rs` and `audio.rs` were already over the cap at HEAD; the growth is the unavoidable minimum for three enum variants, three row constants, three gate entries and three match arms plus one `mod` block. Nothing was trimmed to hide it.

## 7. Factual errors and slips

- Brief line 13 calls `e7bed80` the current source and says the branch will be created from the merged #180 base when ready. At dispatch the checked-out branch `fix/cheetah-zombie-spear-rows` was at `faed9fa` with parent `2a072b9`, the squash-merge of #180, and `git merge-base --is-ancestor e7bed80 HEAD` exits 1. `e7bed80` is the unmerged PR head, not the current source. The relevant source files are byte-identical between `e7bed80` and `HEAD`, so the fail-on-old proof is unchanged in substance.
- No other factual error was found in the brief or the feasibility report. All quoted bundle rows, citations, presets, representatives, code paths and test targets checked out.
- Slip in this lane: the first green run, `cargo test --lib cheetah_zombie_spear_rows`, was piped through `tail -40` despite the brief forbidding piped test runs. It printed all four passing test lines and the result line, so no evidence was lost, and no later test run was piped. Reported here rather than left unrecorded.

## 8. Files changed

- `src/audio/names.rs`
- `src/audio.rs`
- `src/audio/tests/cheetah_zombie_spear_rows.rs` (new)
- `PARITY.md`
- `docs/reports/2026-12-18-cheetah-zombie-spear-rows.md` (new)

Pre-existing unrelated work in `docs/reports/2026-12-14-hud-pass.md`, `crops/`, the briefs and the feasibility report was not touched.
