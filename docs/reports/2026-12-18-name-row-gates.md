# 2026-12-18: bundle name-row gates (Bounce, Raise, Teleport, BulletHit)

Implementation of `docs/briefs/2026-12-18-name-row-gates.md`. One tree, no worktree.
No commit, push, tag or PR. No gate run: the full gate and CI watch belong to the
coordinator. No GUI launch, capture, `--snap-state`, background shell, sleep or polling.

## 0. Factual checks and errors found

1. Brief line 13 names branch `fix/name-row-gates` on merged #178 base `34a2f29` with a tree equal to PR head `8558a02`. Branch and base check out. HEAD is `024bcf9` (a docs commit on top of `34a2f29`), `git diff 34a2f29 HEAD -- src/audio/` is empty, and object `8558a02` is absent from this clone, so the tree-equals-PR-head claim cannot be verified here. The feasibility report already records that stale HEAD/CI wording in its section 0.1.
2. Brief rank 1 lists `BulletHit` among controls that keep their current voice, gain and preset, but rank 3 of the same brief makes `BulletHit` a named row. The Bounce control test therefore uses `Bow`, `BowDraw`, `ArrowHit` and `HatOff`, which stay unnamed, and the `BulletHit` control lives in the spell/hit module. No assertion was relaxed.
3. The feasibility report's line-cap estimate (`names.rs 219 -> ~225`, section 3) covers rank 1 alone. With ranks 2 and 3 in the same wave, the actual count is 264; exact counts are recorded in section 8.
4. No error found in the report's bundle lines, row values, code paths, reachability claims, test targets or fail-on-old recipe. Every bundle line used below was read back from `docs/research/assets/c3e6031.pretty.js` before the edits.

## 1. Bundle rows verified

- `c3:7194-7203`: `v()` order is `volume, max, priority, jitter`; the fourth argument defaults to 0.08 (`:7198-7200`).
- `c3:7224`: `"grenade-bounce": v(0.1215, 2, 2, 0.1)`, so volume 0.1215, max window 2, priority 2, jitter 0.1. `:7497-7498` names it on the `Bounce` arm with gain `0.25 + 0.75 * min(1, n)`.
- `c3:7217`: `raise: v(0.25, 1, 7, 0.04)`; `:7556-7557` names it on the `Raise` arm with no gain fold.
- `c3:7218`: `teleport: v(0.3, 2, 6, 0.08)`; `:7558-7559` names it on the `Teleport` arm.
- `c3:7208`: `bullet-hit: v(0.3, 2, 4)` with the default jitter 0.08; `:7455-7458` names it for a non-`T(e)` body with gain `min(1.3, 0.6 + 0.4 * n)`. The `hit-solid` branch stays unmodelled, as before this slice.
- Preset representatives at `src/audio/presets.rs:117-118,135-136,156-157`: Hit 0.25 / priority 3 / window 2 / jitter 0.10, Arrow 0.20 / 3 / 2 / 0.08, Spell 0.30 / 5 / 1 / 0.08.
- All four banks are non-empty (`voice.rs:96-99` zero-sample list), so none of the new layers is dropped by `route::layered`, including for a known brush.

## 2. Production changes

- `src/audio/voice.rs`: added `GrenadeBounce`, `Raise`, `Teleport`, `BulletHit`; mapped them to `Preset::Arrow`, `Preset::Spell`, `Preset::Spell` and `Preset::Hit`; left `empty()` untouched.
- `src/audio/names.rs`: `COUNT` 12 to 16, four `Id` variants, four `Rows` constants, four no-budget `GATES` rows (`gated(row, None, false, false)`) in the same `Id` order, and four `Voice::gate()` arms.
- `src/audio/route.rs`: `Bounce`, `BulletHit`, `Raise` and `Teleport` now build one `Named` layer each; the existing size folds stay at `0.25 + 0.75 * min(1, n)` and `min(1.3, 0.6 + 0.4 * n)`. `Spell`, `Ricochet`, `Who::NONE` and every other arm are untouched.
- `src/audio/tests.rs` wires `bounce_name_row.rs`; `src/audio.rs` wires `name_rows_spell_hit.rs` at the `audio` module level so `tests.rs` stays under the 200-line cap.
- No `Sfx`, `Preset`, emitter magnitude, gain law, RNG draw, sim path or golden digest change.

## 3. Live behavior

- Bounce: priority 2, base volume 0.1215, jitter 0.1, one named two-start window; at size 0.76 the gain fold is 0.82, as before. Previously priority 3, volume 0.2, jitter 0.08 and an event key.
- Raise: priority 7, volume 0.25, jitter 0.04, one named one-start window, gain/rate/delay 1/1/0.
- Teleport: priority 6, volume 0.3, jitter 0.08, one named two-start window, gain/rate/delay 1/1/0.
- BulletHit: priority 4, volume 0.3, jitter 0.08, one named two-start window; the size fold, rate, delay and layer count stay.
- Preset grouping is unchanged (Arrow, Spell, Spell, Hit), so `tests/coverage.rs` preset assertions still hold. No new `perSecond` budget, `burst` or `always` flag.

## 4. Foreground tests

`cargo fmt` then `cargo fmt --check`: clean, including import order. The first compile failed with `E0689` on ambiguous float literals in the two new tests; adding `0.76_f32` and `0.5_f32` fixed it, and the final tree compiles and is formatted.

New modules:

- `cargo test -q audio::tests::bounce_name_row`: 3 passed, 0 failed, 1681 filtered out.
- `cargo test -q audio::name_rows_spell_hit`: 4 passed, 0 failed, 1680 filtered out.

Existing targeted modules, all green:

- `audio::route_tests` 8, `audio::name_tests` 9, `audio::coverage` 12, `audio::params` 8, `audio::gate_tests` 10, `audio::route::layer::tests` 3.
- `audio::tests::hatoff_gain_delay` 3, `audio::tests::arrowhit_gain` 3, `audio::tests::shot_sniper_row` 3.

Seven compiler warnings are emitted from `src/battle/chrome_controls_tests.rs`, `src/dev/e2e_hover_tests.rs`, `src/visuals/tests/arm_layer.rs` and `src/battle/terrain_ice_stroke_tests.rs`. They were present at dispatch, come from another lane's files and were not touched.

## 5. Fail-on-old proof

The three production files were copied to a private session-temp directory, replaced byte-for-byte with `git show 34a2f29:<file>` output, the two new test filters were run, and the files were then copied back and checked with `shasum -a 256 -c`. The temporary directory was removed in the same turn.

Old production checksums, matching `34a2f29`:

```
d6be901bb65b8a882351f3a3a45d0c5051248f1cb043d90e4e09f475a1a62e57  src/audio/route.rs
de81f72669a7025334ef5744854f2d9cb788057d94e8443984f1e3bc73895d21  src/audio/voice.rs
e74dbd1dc18f585db4138ad47c5e82415a79be310e152d34aa0cb1f375a6755c  src/audio/names.rs
```

Red output against old production, final module layout:

```
cargo test -q audio::tests::bounce_name_row
audio::tests::bounce_name_row::bounce_uses_the_bundles_own_name_row --- FAILED
audio::tests::bounce_name_row::bounce_row_is_not_brush_conditional --- FAILED
panicked at src/audio/tests/bounce_name_row.rs:29:9: Bounce kept the unnamed Arrow arm
panicked at src/audio/tests/bounce_name_row.rs:48:9: Who { brush: Unknown, prop: false, undead: false, wet: false } dropped the named row
test result: FAILED. 1 passed; 2 failed; 0 ignored; 0 measured; 1681 filtered out
Exit code: 101

cargo test -q audio::name_rows_spell_hit
audio::name_rows_spell_hit::bullet_hit_uses_the_bundles_own_name_row --- FAILED
audio::name_rows_spell_hit::raise_uses_the_bundles_own_name_row --- FAILED
audio::name_rows_spell_hit::teleport_uses_the_bundles_own_name_row --- FAILED
panicked at src/audio/tests/name_rows_spell_hit.rs:54:9: body hit kept the unnamed Hit arm
panicked at src/audio/tests/name_rows_spell_hit.rs:31:5: Raise kept the unnamed Spell arm
panicked at src/audio/tests/name_rows_spell_hit.rs:41:5: Teleport kept the unnamed Spell arm
test result: FAILED. 1 passed; 3 failed; 0 ignored; 0 measured; 1680 filtered out
Exit code: 101
```

All four new rows fail without their production change. The two control tests stay green on old code. Neither test names `Voice::GrenadeBounce`, `Voice::Raise`, `Voice::Teleport`, `Voice::BulletHit` or any new `Id`, so the red is behavioral, not a build failure. After restore, `shasum -a 256 -c` reported `OK` for all three files, `cargo fmt --check` stayed clean, and both filters went green (3 and 4 passed). No reverted production was left behind.

## 6. PARITY wording and scripted counts

- New paragraph in section 1 records the four landed rows with their bundle citations and the 12 to 16 gated-name change.
- Row 79 wording changed from "All 12 gated rows" to "All 16 gated rows".
- Row 80 records the four names, their rows and priorities, and the change from 12 to 16 gated names.
- Section 3 row 80 bucket wording records the same four names and priority changes.
- Script check over `PARITY.md` (temporary `bun` script, removed after use): 124 table rows; 81 match, 36 differs, 1 missing, 6 invented. Section 3 has 35 numeric bucket rows (21 accepted divergence, 10 accepted by the rule, 4 deliberate addition); sub-rows `80b` and `80c` are counted under row 80's accepted-divergence bucket, giving the stated 23 / 10 / 4 = 37 differs-or-missing rows with Open none. No status, count or bucket moved.

## 7. Performance and scope notes

No capture, benchmark or full gate was run; those are outside this brief. The gate table grows from 12 to 16 static entries and `gates.rs` sizes its `asked` array from `names::COUNT`, so there is no allocation on the play path. Each named layer does one gate lookup instead of falling back to a preset spec, with no new RNG draw or budget evaluation. Filtered test runs each finished in 0.00 to 0.02 s after the build.

The full gate (`scripts/gate.sh`), clippy and CI watch are left to the coordinator, as briefed.

## 8. Line caps

`wc -l` after the final formatter pass:

| File | Before | After | Note |
|---|---|---|---|
| `src/audio.rs` | 460 | 464 | Already over cap; +4 test-module wiring, unavoidable |
| `src/audio/route.rs` | 247 | 255 | Already over cap; +8 minimal arm changes |
| `src/audio/voice.rs` | 116 | 124 | Under cap |
| `src/audio/names.rs` | 219 | 264 | Already over cap; +45 for four complete rows |
| `src/audio/tests.rs` | 197 | 199 | Kept under cap; second module wired in `audio.rs` |
| `src/audio/tests/bounce_name_row.rs` | new | 70 | Under cap |
| `src/audio/tests/name_rows_spell_hit.rs` | new | 80 | Under cap |

No existing file was trimmed, reflowed or shortened to meet a cap.

## 9. Changed files

- `src/audio/voice.rs`
- `src/audio/names.rs`
- `src/audio/route.rs`
- `src/audio.rs`
- `src/audio/tests.rs`
- `src/audio/tests/bounce_name_row.rs` (new)
- `src/audio/tests/name_rows_spell_hit.rs` (new)
- `PARITY.md`
- `docs/reports/2026-12-18-name-row-gates.md` (new)

Untouched: `docs/reports/2026-12-14-hud-pass.md`, `crops/`, the briefs, the feasibility report and all other reports.

Report path: `docs/reports/2026-12-18-name-row-gates.md`.
