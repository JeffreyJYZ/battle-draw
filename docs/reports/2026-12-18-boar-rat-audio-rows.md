# 2026-12-18: Boar Ignite gain and Boar/Rat name rows

Implementation of `docs/briefs/2026-12-18-boar-rat-audio-rows.md`. One tree, no worktree. No commit, push, tag, PR, capture, GUI launch, background shell, full gate or `scripts/gate.sh` was run. The HUD report edit and `crops/` belong to another lane and were not touched.

## 1. Factual errors found in the brief and feasibility report

1. **Stale branch and HEAD (brief line 13, feasibility §0.1).** At dispatch `git branch --show-current` was `fix/boar-rat-audio` and `git log -1 --oneline` was `3b094e1 docs: twenty-second residual slice feasibility`, not `fix/name-row-gates` / `370235f`. `git merge-base --is-ancestor 370235f HEAD` exits 1: `370235f` is the unmerged PR-head object, while merged #179 is `8ade039` in this history. The brief's "branch will be created" was already done. The source is nevertheless byte-identical: `git rev-parse 370235f^{tree}` and `git rev-parse 8ade039^{tree}` both print `2086bdab0ae7aecee1194233619be3f549e6d56d`; only the report commit sits above `8ade039`. The fail-on-old recipe was executed against the `370235f` file blobs and is therefore valid.
2. **Inconsistent row field order (feasibility §1 lines 42-43, §2 ranks 2/3).** "Roar `0.5/10/1/0.05`" and "Bite `0.3/6/2/0.08`" write volume/priority/max/jitter, while the bundle's `v(...)` and every other citation in that report use volume/max/priority/jitter. The numbers are right, the written order is not. Bundle: Roar `v(0.5,1,10,0.05)` (`src/audio/presets.rs:151-153`), Bite `v(0.3,2,6,0.08)` (`:119-120`). This implementation writes explicit `v(...)` form in code, PARITY and this report.
3. **Superseded recommendation (feasibility §3).** "Dispatch rank 1 alone" is overtaken by brief line 3, which authorises ranks 2/3 when exact verified values share the bounded files. All three were verified and landed here.
4. **Minor line-cap estimate (feasibility §3).** `src/audio.rs:464 -> 466` was predicted; the actual wiring adds a blank line plus three `mod` lines, so `464 -> 468`. No cap was breached.
5. No bundle value, code path, test target or fail-on-old recipe in the feasibility report was otherwise wrong. `c3:7230`, `:7278`, `:7548`, `:7594` and the emitter paths were re-read before editing.

## 2. Production changes

- `src/audio/route/arms.rs:116`: `Layer::new(Voice::BoarHit)` now carries `.gain(1.1)`. This is the rank-1 literal. The `ignite` layer's `min(1.2, 0.6 + 0.4n)` gain and `R(n)` rate, the person's `scream` gate, layer counts, preset, key, delay and every other `l(...)` literal in `c3:7419-7698` are unchanged.
- `src/audio/names.rs:54` `COUNT` 16 -> 18; `:74-77` new `Id::BoarHit` / `Id::RatBite` appended after `BulletHit` so all existing `Id` indices stay stable; `:194-209` new `Rows::BOAR_HIT` and `Rows::RAT_BITE`; `:255-258` two `gated(..., None, false, false)` entries; `:283-284` two `Voice::gate()` arms. No budget or exemption was added, so no new RNG draw exists on the play path.
- `src/audio.rs:465-468`: one `#[cfg(test)] #[path = "audio/tests/boar_rat_audio_rows.rs"] mod boar_rat_audio_rows;` wiring.
- New `src/audio/tests/boar_rat_audio_rows.rs` (107 lines): four tests. They name no new symbol, so they compile against the old source and fail on values.

Bundle lines re-read from `docs/research/assets/c3e6031.pretty.js`:

| Claim | Bundle line | Port line |
|---|---|---|
| Boar Ignite names `boar-hit` at gain 1.1 | `:7542-7548`, `l("boar-hit", 1.1)` | `arms.rs:114-117` |
| `boar-hit` own row `v(0.2, 2, 3, 0.08)` | `:7230`; named at `:7511` | `names.rs:194-201`, `:255-256` |
| `rat-bite` own row `v(0.14, 2, 2, 0.12)` | `:7278`; named at `:7594` | `names.rs:202-209`, `:257-258` |
| Roar / Bite representatives replaced | `presets.rs:151-153` / `:119-120` | `mixer.rs:126-139` reads the new rows |

Reach checks: `src/audio/catalog.rs:109` maps `Sfx::Ignite` to `Event::Ignite`; `src/sim/fire.rs:132-140` emits it on first ignition with the burning body's own brush; `arms.rs:61-62` names `BoarHit` on Hurt; `arms_combat.rs:53-59` names `RatBite` on each Rat strike with the call gated on `random < 0.5`.

## 3. Foreground test results

All commands ran in the foreground with no pipes and no background shells.

| Command | Result |
|---|---|
| `cargo fmt && cargo fmt --check && cargo test -q boar_rat_audio_rows` | 4 passed, 0 failed, 1684 filtered out, 0.02 s; format check clean |
| `cargo test -q audio::` | 169 passed, 0 failed, 1519 filtered out, 0.73 s |
| `cargo test -q fire` | 34 passed, 0 failed, 1654 filtered out, 0.62 s |
| `cargo test -q boar_rat_audio_rows && cargo fmt --check` after restore | 4 passed, 0 failed; format check clean |

The compiler printed pre-existing unused-import / unused-variable warnings in `src/battle/chrome_controls_tests.rs`, `src/dev/e2e_hover_tests.rs`, `src/visuals/tests/arm_layer.rs` and `src/battle/terrain_ice_stroke_tests.rs`. None is in a file owned by this slice; no warning was introduced here.

Assertions: Boar Ignite resolves to one `BoarHit` layer at gain 1.1 for sizes 0.5/1.0/2.0; Boar Hurt starts at priority 3 with gain in `0.2 * 1.2 * [0.85, 1.15]`; Rat Strike at draw 0.9 starts one `RatBite` layer at priority 2 with gain in `0.14 * [0.85, 1.15]`. Controls: a person's Ignite has one `Scream` at draw 0.0 and no voice at 0.9, priority 6 and gain in `0.12 * [0.85, 1.15]`; Giant Hurt keeps priority 5 / `0.25 * 1.2`; Alligator Strike keeps `GatorBite` priority 6 / `0.3`; the Rat's optional call still fires two layers at draw 0.0.

## 4. Fail-on-old proof

Production files were copied to a private temp dir, their checksums recorded, then replaced byte-for-byte with `git show 370235f:<file>` blobs. The four new tests ran against that old source, then both files were copied back and verified with `shasum -a 256 -c`. The restore was wired as an `EXIT` trap as well as an explicit step; no reverted production was left behind.

Old checksums (match `370235f`):

```
97d35e5c4cf758f897285cc554b3397784124926ae04c4248d2ec25de1ba4a68  src/audio/route/arms.rs
4ef1d50186dea9a9590be38e53a1cf2e04a78dc54e1ad27d391b1e561e4aa996  src/audio/names.rs
```

Red output, `cargo test -q boar_rat_audio_rows` (exit 101):

```
running 4 tests
audio::boar_rat_audio_rows::boar_ignite_names_boar_hit_at_gain_1_1 --- FAILED
audio::boar_rat_audio_rows::boar_hurt_uses_its_own_name_row --- FAILED
audio::boar_rat_audio_rows::rat_strike_uses_its_own_name_row --- FAILED
thread 'audio::boar_rat_audio_rows::boar_ignite_names_boar_hit_at_gain_1_1' (60398580) panicked at src/audio/tests/boar_rat_audio_rows.rs:42:9:
boar-hit ignite gain 1 at 0.5
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace
thread 'audio::boar_rat_audio_rows::boar_hurt_uses_its_own_name_row' (60398579) panicked at src/audio/tests/boar_rat_audio_rows.rs:57:5:
assertion `left == right` failed: boar-hit priority
  left: 10
 right: 3
thread 'audio::boar_rat_audio_rows::rat_strike_uses_its_own_name_row' (60398582) panicked at src/audio/tests/boar_rat_audio_rows.rs:72:5:
assertion `left == right` failed: rat-bite priority
  left: 6
 right: 2
failures:
    audio::boar_rat_audio_rows::boar_hurt_uses_its_own_name_row
    audio::boar_rat_audio_rows::boar_ignite_names_boar_hit_at_gain_1_1
    audio::boar_rat_audio_rows::rat_strike_uses_its_own_name_row
test result: FAILED. 1 passed; 3 failed; 0 ignored; 0 measured; 1684 filtered out; finished in 0.02s
```

New checksums after restore, both reported `OK` by `shasum -a 256 -c`:

```
7e0301015be5b5df043a7aeb77cfd9a062de58fa3a1ac5c1b7bbf742e6362941  src/audio/route/arms.rs
c656d6304fe8dd2a3eef93d46fd7af00532d3e4dcc1ef36b06f093db7ab626c5  src/audio/names.rs
```

The failing assertion is behavioral, not a build failure: the test module names no new `Id`, `Rows` or `Voice` variant. The control test stays green on old code. The post-restore green run is recorded in section 3.

## 5. PARITY wording and scripted counts

- New section-1 paragraph records all three landed changes with `c3:7542-7548`, `:7230`, `:7278` and the 16 -> 18 gated-name change, and states that no row, count or bucket moves.
- Row 79 (section 2) changed "All 16 gated rows" to "All 18 gated rows"; its `names.rs` citation was refreshed from `:81-184` to `:77-288`.
- Row 80 (section 2) changed "The 16 gated names" to "The 18 gated names", refreshed the same citation, and records the Boar Ignite 1.1 gain, the `boar-hit` row at priority 3 / volume 0.2 and the `rat-bite` row at priority 2 / volume 0.14 with their bundle lines and unchanged folds.
- Section 3 row 80 carries the same wording in short form. No status, row id or bucket moved; "Open: none" is unchanged.
- Script check (temporary `bun` script in the session temp dir, removed after use) parsed section 2 and section 3 of `PARITY.md`:

```
section2 rows 124 {"match":81,"differs":36,"invented":6,"missing":1}
section3 numeric bucket rows 35 {"accepted divergence":21,"accepted by the rule":10,"deliberate addition":4}
with 80b/80c 23 10 4
```

The two non-numeric sub-rows `80b` and `80c` are counted under row 80's accepted-divergence bucket, giving 23/10/4 = 37 differs-or-missing rows.

## 6. Performance and line caps

No allocation on the play path: the gate table is a static array sized by `COUNT`, now 18 entries. A named layer does one gate lookup instead of a preset-spec fallback. Both new rows carry `None` budget and no exemption, so no extra `lcg` draw, frame-cap exemption or window entry is introduced. No RNG, sim state, emitter, asset or digest change. Filtered tests ran in 0.02-0.02 s; no capture or benchmark was run.

`wc -l` after edits:

| File | Lines | Note |
|---|---|---|
| `src/audio/route/arms.rs` | 124 | unchanged; one literal |
| `src/audio.rs` | 468 | 464 -> 468; blank plus three wiring lines, already over cap at HEAD |
| `src/audio/names.rs` | 288 | 264 -> 288 (+24), already over cap at HEAD; `Id`, `Rows`, `GATES` and `gate()` must stay in one file to keep rows in `Id` order, so growth is unavoidable |
| `src/audio/tests/boar_rat_audio_rows.rs` | 107 | new, under 200 |
| `src/audio/tests.rs` | 199 | unchanged |
| `PARITY.md` | 279 | 277 -> 279; documentation, not a source/test cap |

No existing source or test file was split or trimmed, and no assertion was relaxed.

## 7. Scope and changed files

Changed by this lane: `src/audio/route/arms.rs`, `src/audio/names.rs`, `src/audio.rs`, `src/audio/tests/boar_rat_audio_rows.rs` (new), `PARITY.md`, `docs/reports/2026-12-18-boar-rat-audio-rows.md` (new). Pre-existing working-tree files `docs/reports/2026-12-14-hud-pass.md` and `crops/` belong to another lane and were left untouched.

The full gate and CI watch are explicitly left to the coordinator; this lane did not run `scripts/gate.sh` or any full suite.
