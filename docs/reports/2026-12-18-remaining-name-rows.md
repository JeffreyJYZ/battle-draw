# 2026-12-18: remaining reachable own-name rows

Implementation of `docs/briefs/2026-12-18-remaining-name-rows.md`. One tree, no worktree. No commit, push, tag, PR, full gate, `scripts/gate.sh`, GUI launch, capture or background shell. Only the listed production, test, PARITY and this report file were written. The pre-existing `M docs/reports/2026-12-14-hud-pass.md` and `?? crops/` were left untouched.

## 0. Factual checks, errors found, scope resolution

- Brief line 13 says "current source is PR #181 head `5a02ff8`". At dispatch HEAD was `e3d3585 docs: twenty-fourth residual slice feasibility`, one docs commit above the merge `18a0d30`. `git show 5a02ff8:src/audio/names.rs` and the working file had the same SHA-256 before editing, so the production source was byte-identical to that ref. Not a blocker.
- Feasibility report line 7 says `gh pr view 181` gives `state=OPEN`, Linux `pending`, macOS `skipping`. Re-read now: `state=MERGED`, `mergedAt=2026-12-18T03:03:44Z`, `mergeCommit=18a0d306be4f2ed7d02323568fd0a664053308de`, `headRefOid=5a02ff8…`. The report was committed on top of that merge, so the claim is stale at its own commit. Its other line-7 facts and all quoted bundle values checked out.
- Feasibility report line 36 says the three `hit-solid` arms at `c3:7457`, `:7461` and `:7527` are "reached with `Who::NONE`". Only `:7461` is. The bundle's `T(t)` at `c3:7409-7414` is `t >= 0 && c.c[t].prop === true`, so `:7457` (BulletHit) and `:7527` (ArrowHit) need a prop source. `:7461` is `e < 0`, which `Who::NONE` satisfies. The port's call sites (`sim/projectile_step.rs:77`, `:164`, `sim/projectile_arrow.rs:89`, `:105`) do pass `Who::NONE`, so those three arms land on `bullet-hit`, `ricochet` and `arrow-hit` here, not `hit-solid`. This is a factual error in the feasibility report. It does not affect this lane: `hit-solid` is a deferred class-(b) routing/key fix, explicitly out of scope under brief line 22.
- Feasibility report §3 recommends "Dispatch rank 1 alone". Brief line 8 supersedes that and directs all verified own-name rows from the exhaustive audit. All 11 class-(a) rows are the same five-block `names.rs` pattern and every value was re-verified against `c3:7205-7356`, so all 11 were implemented. No class-(b), (c), infrastructure or divergence row was touched.

## 1. Production change

`src/audio/names.rs` only:

- `COUNT` 21 to 32.
- 11 `Id` variants appended after `Spear`: `CheetahBite`, `SnakeBite`, `SnakeSnap`, `Club`, `ApeSmash`, `Gorilla`, `Gator`, `Boar`, `Horse`, `Zombie`, `Rat`.
- 11 `Rows` constants with exact `v(volume, max, priority, jitter)` values and `c3` citations.
- 11 `gated(Rows::…, None, false, false)` entries in `GATES`, in `Id` order. No new `perSecond`, `burst` or `always`.
- 11 `Voice::gate()` arms.

Exact values, all from `docs/research/assets/c3e6031.pretty.js`:

| Name | Bundle line | Own row | Arm and fold |
|---|---|---|---|
| `cheetah-bite` | `c3:7274` | `v(0.25,2,5,0.08)` | Cheetah Strike `:7574`, one layer |
| `snake-bite` | `:7275` | `v(0.154,2,4,0.1)` | Snake Strike `:7607`, `min(1.3,0.8+0.2*e)`, `R(e)` |
| `snake-snap` | `:7276` | `v(0.27,2,4,0.12)` | Snake Strike `:7608`, same fold, 0.09 s delay |
| `club` | `:7266` | `v(0.3,1,4)`, jitter 0.08 by default (`v()` at `:7194-7204`) | Giant Strike `:7578` |
| `ape-smash` | `:7268` | `v(0.35,1,6,0.08)` | Giant Strike `:7577` gain 1.2 rate 0.75, Ape Strike `:7583` |
| `gorilla` | `:7285` | `v(0.35,1,5,0.06)` | Ape Strike `:7584`, Ape Death `:7646` |
| `gator` | `:7286` | `v(0.3,1,4,0.05)` | Alligator Strike `:7601`, Death `:7652` |
| `boar` | `:7287` | `v(0.28,1,4,0.1)` | Boar Strike `:7590`, Trample `:7627`, Death `:7644` |
| `horse` | `:7289` | `v(0.25,1,3,0.06)` | Mounted Trample `:7630`, Death `:7650` |
| `zombie` | `:7290` | `v(0.2,1,2,0.1)` | Undead Strike call `:7562`, Death call `:7660` |
| `rat` | `:7293` | `v(0.15,1,1,0.12)` | Rat Strike call `:7594` |

All 11 `Voice` variants already existed (`voice.rs:14-35`) and none is an empty bank (`voice.rs:108-123`, `AUDIO.md:63-85`), so no `voice.rs`, `route.rs`, `arms*.rs`, `death.rs`, `presets.rs`, `sim`, RNG, preset, gain, rate or delay literal changed. Every layer keeps its `Preset`, `Layer::gain`, `Layer::rate`, `Layer::delay`, `Key::Voice` limiter key, layer count and RNG gate. Only the row fields the mixer reads (`mixer.rs:126-139`, `mixer/play.rs:57-110`) changed: volume, priority, max window and jitter.

`src/audio.rs` gained one `#[cfg(test)] mod` after `cheetah_zombie_spear_rows`.

`src/audio/tests/params.rs` was updated, not relaxed: `starts_are_rank_sorted_not_arm_ordered` used to assert the old preset priorities `[Roar 10, Heavy 4]` for an Ape's strike. That is now wrong, because ape-smash and gorilla read their own rows. The test still proves rank ordering, now against `GATES[voice.gate()].row.priority` for `ApeSmash` and `Gorilla`, so it asserts the mixer starts the higher-priority row first instead of pinning stale representatives. No assertion was removed or weakened.

## 2. Tests and foreground results

New `src/audio/tests/remaining_name_rows.rs` (176 lines, four tests):

- `every_added_row_reads_its_bundle_values`: exact tuple `(volume, priority, max_window, jitter)` for all 11 rows, plus `per_second == None`, `burst == false`, `always == false`.
- `bite_hit_and_snake_rows_fire_from_their_strike_arms`: Cheetah, Snake's two layers, Giant's ape-smash + club; checks names, presets, priorities 5, 4/4 and 6/4, Snake's 1.0 gain, `R(1.0)` rate and 0.09 s snap delay, the Giant 1.2/0.75 fold and the empty Giant call exclusion.
- `roar_rows_fire_from_their_named_arms`: Ape/Gorilla, Alligator/Gator, Boar strike and trample, mounted Horse, undead Zombie, Rat; checks names, priorities 6/5, 6/4, 4, 4/4, 4/3, 3/2 and 2/1, and each gain band.
- `neighbouring_rows_and_arm_gates_stay_put`: gator-bite 6/0.3, rat-bite 2/0.14, cheetah-hit 3/0.2 and the Rat `random < 0.5` call gate unchanged.

No test names a new `Id` variant, new `Row` constant or new `Gate` symbol. It uses `Voice::gate()`, `GATES` and the public route/mixer test accessors, all present at `5a02ff8`, so it compiles against the old source.

Foreground commands, all run in this tree:

- `cargo fmt` then `cargo fmt --check`: clean, exit 0, before and after every edit. Import order included.
- `cargo test --lib remaining_name_rows`: 4 passed, 0 failed, 0.04 s first run, 0.05 s after restore.
- `cargo test --lib audio::`: 177 passed, 0 failed, 0 ignored, 0.77 s (includes `name_tests`, `params`, `route_battle`, `strike_random_gate`, `cheetah_zombie_spear_rows`, `boar_rat_audio_rows`). The first run had one red, `audio::params::starts_are_rank_sorted_not_arm_ordered`, `[6,5]` against `[10,4]`; the `params.rs` expectation was corrected as described above and the rerun is green.
- `cargo test --lib sim::`: 667 passed, 0 failed, 9 ignored, 142.78 s. No sim source changed.
- Seven pre-existing compiler warnings in `battle/chrome_controls_tests.rs`, `dev/e2e_hover_tests.rs`, `visuals/tests/arm_layer.rs` and `battle/terrain_ice_stroke_tests.rs` are unrelated and were not edited.

The full gate and `scripts/gate.sh` were not run. They are left to the coordinator.

## 3. Fail-on-old evidence

Production was temporarily restored from `5a02ff8` while the new test, `audio.rs` mod wiring and `params.rs` stayed in place:

- new `names.rs` SHA-256 before restore: `07a64252870ce9fac54e32a19cd458a1a55db7540403cb4c2f9fe13e3bbe23db`
- old `names.rs` SHA-256 during red: `a7be0df27b89e83c5665d9d9dbfebf21a68c9b41728e274dd1f5bdf6a2bce7d7` (same as `git show 5a02ff8:src/audio/names.rs`)
- SHA-256 after restore: `07a64252870ce9fac54e32a19cd458a1a55db7540403cb4c2f9fe13e3bbe23db`, byte-identical to the pre-red file. No reverted production was left behind.

`cargo test --lib remaining_name_rows` against the old source compiled and returned exit 101. Exact output lines:

```text
running 4 tests
test audio::remaining_name_rows::every_added_row_reads_its_bundle_values ... FAILED
test audio::remaining_name_rows::bite_hit_and_snake_rows_fire_from_their_strike_arms ... FAILED
test audio::remaining_name_rows::roar_rows_fire_from_their_named_arms ... FAILED
test audio::remaining_name_rows::neighbouring_rows_and_arm_gates_stay_put ... ok

---- audio::remaining_name_rows::every_added_row_reads_its_bundle_values stdout ----
thread 'audio::remaining_name_rows::every_added_row_reads_its_bundle_values' (60655161) panicked at src/audio/tests/remaining_name_rows.rs:18:28:
CheetahBite is not gated

---- audio::remaining_name_rows::bite_hit_and_snake_rows_fire_from_their_strike_arms stdout ----
thread 'audio::remaining_name_rows::bite_hit_and_snake_rows_fire_from_their_strike_arms' (60655160) panicked at src/audio/tests/remaining_name_rows.rs:79:5:
assertion `left == right` failed
  left: [6]
 right: [5]

---- audio::remaining_name_rows::roar_rows_fire_from_their_named_arms stdout ----
thread 'audio::remaining_name_rows::roar_rows_fire_from_their_named_arms' (60655163) panicked at src/audio/tests/remaining_name_rows.rs:117:5:
assertion `left == right` failed
  left: [10, 4]
 right: [6, 5]

test result: FAILED. 1 passed; 3 failed; 0 ignored; 0 measured; 1692 filtered out; finished in 0.02s
```

The three red tests are exactly the added rows. The control test stayed green on old code, proving the slice did not smuggle in a change to gator-bite, rat-bite, cheetah-hit or the Rat call gate. The red run's scratch copy and log were removed in this turn.

## 4. PARITY wording and scripted counts

`PARITY.md` section 2 row 80 changed "21 gated names" to "32 gated names" and recorded the 11 rows with their `v()` values and arm citations. Section 3 row 80 changed "with 21 gated names" to "with 32 gated names" and added the same 11-name citation. A dated paragraph before section 2 records the slice and the 21 to 32 count. Row 80 stays `differs` (accepted divergence); no status, count or bucket moved.

Script check after the edit (`awk` over section 2 lines 57-184 and section 3 bucket lines 189-231):

```text
rows=124
status match=81
status differs=36
status missing=1
status invented=6
buckets 23/10/4/ unknown=
```

That is 124 rows, 81 match / 36 differs / 1 missing / 6 invented; of the 37 differs-or-missing rows, 23 accepted divergence, 10 accepted by the feature-complete rule, 4 deliberate additions, 0 open. The empty `open/` field is no `| open` row; line 230 still reads `**Open: none**`.

## 5. Performance and line caps

- No new allocation at runtime. The 11 gates add 11 `Rows` constants, 11 `Gate` entries and 11 match arms. `Gates.asked` grows from `[f32; 21]` to `[f32; 32]`; `MAX_NAMES` stays 128 and `GATE_STARTS` stays 64. Each new name claims one limiter slot on first use, as every gated name already does.
- Compile time after the source edit was about 25 to 30 s on this checkout; the targeted audio and sim suites add 0.77 s and 142.78 s respectively. No capture, build release or gate timing was taken.
- `wc -l` at end of turn: `src/audio/names.rs` 445 (HEAD 324, +121), `src/audio.rs` 476 (HEAD 472, +4), `src/audio/tests/remaining_name_rows.rs` 176, `src/audio/tests/params.rs` 187 (HEAD 184, +3), `PARITY.md` 283 (HEAD 281, +2).
- Line-cap notes: the new test (176) and the edited existing test (187) are under 200. `names.rs` (445) and `audio.rs` (476) were already over 200 at HEAD (324 and 472), as brief line 19 states; growth was kept to the smallest pattern that preserves the existing five-block style, and the exact counts are recorded here. `PARITY.md` is a document, not a source or test file.

## 6. Changed files

- `src/audio/names.rs`
- `src/audio.rs`
- `src/audio/tests/remaining_name_rows.rs` (new)
- `src/audio/tests/params.rs`
- `PARITY.md`
- `docs/reports/2026-12-18-remaining-name-rows.md` (new)

No commit was created. Full gate is left to the coordinator.
