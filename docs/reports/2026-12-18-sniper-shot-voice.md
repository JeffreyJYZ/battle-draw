# 2026-12-18: Sniper Shot uses the bundle's `shot-sniper` row

Implementation of `docs/briefs/2026-12-18-sniper-shot-voice.md`, the rank-1 slice of
`docs/reports/2026-12-18-next-slice-feasibility-20.md`. One tree, no worktree. No commit,
push, tag, PR, GUI launch, capture, background shell, sleep or full gate was run. At dispatch:
HEAD `2ba8708` on `fix/sniper-shot-voice`; PR #177 is merged as `c8d4844`, and fail-on-old is
pinned at its PR head `1399e99`.

## 1. Facts checked before editing

- Bundle: `c3e6031.pretty.js:7206` is `"shot-rifle": v(0.2645, 2, 4)`, `:7207` is
  `"shot-sniper": v(0.35, 1, 6, 0.05)`; `:7453-7454` is
  `case f.d.Shot: return [b === h.e.Sniper ? l("shot-sniper") : l("shot-rifle")]`.
  `v()`'s order is `volume / max / priority / jitter` (`presets.rs:109-112`), so the Sniper
  row is volume 0.35, max 1, priority 6, jitter 0.05; the rifle row is 0.2645 / 2 / 4,
  with the preset's 0.08 jitter (`presets.rs:125-134`). Neither shot name has a `perSecond`
  entry; the bundle's budgets are at `:7225-7280`.
- Routing: `route.rs:162` was `Shot => self.plays(Preset::Shot)` for every brush. Shot was
  an unnamed `Layer::of_event` with `Key::Event(Shot)` and no voice.
- Reachability: `Sfx::Launch` maps to `Event::Shot` (`catalog.rs:97`);
  `sim/attack_fire.rs:139-148` emits it at size 1 with `who` from `sim/voices.rs:26-34`;
  `Brush::from_name("Sniper")` is `source.rs:56`; the Sniper has a magazine and projectile
  in `assets/data/unit-stats.json:4`. Risen bases resolve through `risen_from` in that helper.
- Wiring: `Mixer::row` (`mixer.rs:128-139`) reads a named voice's gate row when it has one,
  else the preset representative; `start_voice` (`mixer/play.rs:61-111`) takes priority,
  volume, jitter and the window from that row. The mixer's take/gain stream is unchanged.

**Factual errors found.** None in the feasibility report's bundle lines, code paths, rows,
test targets or fail-on-old recipe. Three precision notes, not behaviour errors:

1. The brief's line 13 says "current source is PR #177 head `1399e99`"; at dispatch the
   checkout was the post-merge `2ba8708`, with `c8d4844` (#177) already an ancestor. The
   feasibility report's "PR #177 is still OPEN" (section 4) was true at its audit and is now
   superseded by the merge, not wrong at the time.
2. Report line 70 says the Sniper `voice.is_some()` **and** priority-6 assertions go red on
   old code. In the executed run the first assertion panics and ends the test, so the
   priority assertion is never reached; only the first red is observable.
3. Report line 72 names only PARITY rows 131 and 187 as wording edits. Rows 79 and 130 also
   said "11 gated rows/names", which the new 12th gated name makes stale, so those two
   wording sites were updated too. No table count, status or bucket moved.

## 2. Production change

- `src/audio/route.rs`: import `Brush`; the `Shot` arm now branches on
  `who.brush == Brush::Sniper` and returns
  `Named::new(Layer::new(Voice::ShotSniper)).route(who)`. Every other brush, including
  `Who::NONE`, keeps `self.plays(Preset::Shot)`, `Key::Event(Shot)` and the rifle row.
- `src/audio/voice.rs`: `Voice::ShotSniper` maps to `Preset::Shot` and is not in `empty()`,
  so its bank gate does not silence it.
- `src/audio/names.rs`: `COUNT` 11 -> 12; `Id::ShotSniper`; `Rows::SHOT_SNIPER` =
  `{volume 0.35, priority 6, max_window 1, jitter 0.05}`; a `GATES` entry with no budget,
  no `burst` and no `always`; and the `Voice::gate()` arm. On a Sniper launch the mixer
  therefore starts one Shot-preset layer at priority 6, gain `0.35 * jitter` and a
  name-keyed one-start window instead of priority 4, `0.2645` and the shared rifle window.
- No emitter, `Sfx`, `Preset`, gain fold, sim RNG or other event arm was changed. WaterShock,
  wall Spark, deflect, flinch, `wild`, full alight and gain folds stay deferred as briefed.

## 3. Foreground test results

All commands ran in the foreground. `cargo fmt` then `cargo fmt --check` left no diff and
no check output.

| Command | Result |
|---|---|
| `cargo test --lib shot_sniper_row` | 3 passed, 0 failed, 1674 filtered out, 0.02 s |
| `cargo test --lib audio::` | 158 passed, 0 failed, 0 ignored, 1519 filtered out, 1.91 s |
| `cargo test --lib golden_trajectory_is_the_same_on_every_platform` | 1 passed, 0 failed, 0.03 s |

The seven compiler warnings in these runs are pre-existing and in unrelated files
(`battle/chrome_controls_tests.rs`, `dev/e2e_hover_tests.rs`, `visuals/tests/arm_layer.rs`,
`battle/terrain_ice_stroke_tests.rs`); none comes from this slice. The golden digest test
confirms the trajectory did not move. No sim test was otherwise changed or relaxed.

## 4. Fail-on-old evidence

The test names no symbol added by this slice (`Event::Shot`, `Mixer`, `play_event_from`,
`started_voices`, `last_voice`, `live_priorities` all exist at `1399e99`), so it compiles
against the pinned PR head. A scripted red-then-green run backed up the three production
files, wrote the `1399e99` versions with `git show`, ran the targeted test, restored the
backups byte-for-byte, touched them to force a rebuild, and ran the test again.

SHA-256 before (new slice) and during red (old `1399e99`):

```
new   d6be901bb65b8a882351f3a3a45d0c5051248f1cb043d90e4e09f475a1a62e57  src/audio/route.rs
new   de81f72669a7025334ef5744854f2d9cb788057d94e8443984f1e3bc73895d21  src/audio/voice.rs
new   e74dbd1dc18f585db4138ad47c5e82415a79be310e152d34aa0cb1f375a6755c  src/audio/names.rs
old   e54acb1150c4ff43b7232f7a182bf6fad2c70c04b9ba67fcbef1436347d3781a  src/audio/route.rs
old   a6864c19ae45d9beb96d62c90ab926969135425fe6e10ee1aeb89cf3f60f2cb6  src/audio/voice.rs
old   cef584cd9e9bd9cbaec0ef0ffa0d5553a06438c292be14c5dceb8625c8084b32  src/audio/names.rs
```

Exact red output (production files at `1399e99`, test module unchanged):

```
running 3 tests
test audio::tests::shot_sniper_row::both_arms_keep_one_shot_preset_layer ... ok
test audio::tests::shot_sniper_row::sniper_shot_uses_the_bundles_own_row ... FAILED
test audio::tests::shot_sniper_row::other_shots_keep_the_rifle_arm ... ok

failures:

---- audio::tests::shot_sniper_row::sniper_shot_uses_the_bundles_own_row stdout ----

thread 'audio::tests::shot_sniper_row::sniper_shot_uses_the_bundles_own_row' (60129521) panicked at src/audio/tests/shot_sniper_row.rs:27:5:
Sniper shot kept the unnamed rifle arm
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace


failures:
    audio::tests::shot_sniper_row::sniper_shot_uses_the_bundles_own_row

test result: FAILED. 2 passed; 1 failed; 0 ignored; 0 measured; 1674 filtered out; finished in 0.03s
```

After restore, all three checksums matched the "new" values above, and the green re-run was
`3 passed; 0 failed; ... finished in 0.02s`. A first inline attempt ended with zsh's
read-only `status` variable, and a later check found those three files back at the old
state; the slice was re-applied, the scripted proof above ran, and a final `rg` confirmed
every `ShotSniper`/`shot-sniper` site plus the new checksums. No production file is left
reverted. Temp backups and the scratch script were deleted in this turn.

## 5. PARITY wording and scripted counts

`PARITY.md` row 80 (section 2, line 131) now records that a Sniper launch names
`shot-sniper` (`c3:7454`) and starts on `v(0.35, 1, 6, 0.05)` at priority 6 and volume 0.35
with a one-start named window, while other guns keep `shot-rifle` (`c3:7206`) at priority 4
and 0.2645; the preset stays Shot and the layer count stays one. Its section-3 clone
(line 187) records the same mapping. Rows 79 (line 130) and 131 were corrected from
"11 gated rows/names" to 12. No status, row, count or bucket moved. "Open: none" is unchanged.

Script-check (`awk` over section 2 and section 3 of `PARITY.md`) after the edit:

```
124 rows  81 match  36 differs  1 missing  6 invented
23 accepted divergence  10 accepted by the rule  4 deliberate addition  = 37
```

## 6. Performance and line caps

The play path gains one branch, one `Voice` variant and one gate row with no budget; no
allocation, new clip, new emitter or new RNG draw was added, and `no_allocation_after_startup`
passes in the audio suite. Targeted tests run in 0.02-0.03 s; each `cargo test` that followed
a production restore recompiled the lib test target (~49-52 s, seven unrelated warnings).
No GUI launch, capture or gate was performed, so no frame-time measurement is claimed.

`wc -l` after `cargo fmt`:

```
247 src/audio/route.rs          (baseline 240, +7; over 200 before this slice)
116 src/audio/voice.rs          (baseline 113, +3)
219 src/audio/names.rs          (baseline 206, +13; over 200 before this slice)
197 src/audio/tests.rs          (baseline 195, +2)
 70 src/audio/tests/shot_sniper_row.rs  (new)
```

`route.rs` and `names.rs` were already over the 200-line cap; their growth is the one
branch plus its citations and the one gate row plus its citations. Splitting either file
would be a broad refactor outside this bounded slice, so the exact growth is recorded here
rather than trimmed.

## 7. Gate hand-off

The full gate and `scripts/gate.sh` were not run, by brief. The coordinator runs them in the
main session; this lane stopped at `cargo fmt`, `cargo fmt --check`, the targeted audio and
golden-digest tests, and the red-then-green fail-on-old proof.

Report path: `docs/reports/2026-12-18-sniper-shot-voice.md`.
