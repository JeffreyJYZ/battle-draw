# 2026-12-18: remaining audio routing and key fixes

Implementation of `docs/briefs/2026-12-18-audio-routing-key-fixes.md` from the bounded slice recommended by `docs/reports/2026-12-18-next-slice-feasibility-25.md`. One tree, no worktree. Foreground commands only. No commit, push, tag, PR, capture, GUI launch or full gate. Full gate and CI watch are left to the coordinator; they were not run here.

## 0. Brief verification and factual errors

- HEAD at dispatch was `8ec0745 docs: twenty-fifth residual slice feasibility` on `fix/audio-routing-keys`, one docs-only commit above PR #182's head `4f8c132`. `git diff 4f8c132 -- src` was empty, so the source tree equals `4f8c132` exactly; the fail-on-old base was exact. This is a state nuance, not a brief error.
- No factual error found in the brief or the feasibility report. Verified against the local bundle: `v()` argument order is `volume, max, priority, jitter` (`docs/research/assets/c3e6031.pretty.js:7194-7203`); the four rows are `hit-solid v(0.15,2,2,0.12)` (`:7210`), `arrow-hit v(0.16,2,2,0.12)` (`:7213`), `hat-off v(0.22,2,4,0.15)` (`:7233`), `flop v(0.18,1,1,0.15)` (`:7283`), each a plain row with no `perSecond`, `burst` or `always` flag (`:7205-7242`).
- Arm lines verified: Ricochet `e < 0` names `hit-solid` (`:7459-7462`); `T(e)` is `t >= 0 && c.c[t].prop` (`:7409-7414`), so every live `Who::NONE` emitter takes the false branch. ArrowHit's non-`T(e)` arm names `arrow-hit` (`:7527-7528`), hat-off `min(1.2,0.6+0.4n)` at +0.08 s (`:7496`), flop `l("flop", 0.8)` (`:7688`).
- Emitters verified: all three Ricochet call sites pass `Who::NONE` (`src/sim/projectile_step.rs:72-78`, `:156-164`, `src/sim/projectile_flame.rs:141-151`), as do all five ArrowHit sites (`projectile_arrow.rs:80-90`, `:100-106`, `:113-127`, `projectile_step.rs:159`, `projectile_expire.rs:86`). `Sfx::Flop` is a Piranha dry landing (`toss.rs:133`), `Sfx::HatOff` comes from `bullet_hat_knock.rs:28` and `explosion.rs:187`. All four banks are non-empty (`AUDIO.md:74-79`: hit-solid 3, flop 2, arrow-hit 1, hat-off 1), so each change is audible.
- Scope nuance: rank 3 needed `route/delay.rs`'s existing one-caller helper to take a named `Voice` instead of `(Event, Preset)`. That is a signature change to an existing helper, not new state, asset or infrastructure, so all four fixes were implemented in this lane. Feasibility-25's per-rank line estimate (rank 1 only) is not the four-fix total; measured totals are in section 6.

## 1. Production summary

Each direct arm now names its bundle sound, owns its gate row and limiter key, and keeps its preset, size-fold gain, rate, delay, layer count, RNG draw and emitter magnitude.

| Name / bundle line | Own row (vol/max/prio/jitter) | Route arm before | Route arm after | Key before to after |
|---|---|---|---|---|
| `flop` `c3:7283`, named `:7688` | `0.18/1/1/0.15` | `route.rs:229` `plays_with(Thud, 0.8, 1)` | `Named::new(Layer::new(Voice::Flop).gain(0.8))` | `Event(Flop)` to `Voice(Flop)` |
| `arrow-hit` `c3:7213`, named `:7528` | `0.16/2/2/0.12` | `:176` `plays_with(Arrow, min(1,n+0.3), 1)` | `Layer::new(Voice::ArrowHit).gain(min(1,n+0.3))` | `Event(ArrowHit)` to `Voice(ArrowHit)` |
| `hat-off` `c3:7233`, named `:7496` | `0.22/2/4/0.15` | `:178` `delay::delayed(HatOff, Arrow, fold, 0.08)` | `delay::delayed(Voice::HatOff, fold, 0.08)` | `Event(HatOff)` to `Voice(HatOff)` |
| `hit-solid` `c3:7210`, named `:7461` | `0.15/2/2/0.12` | `:174` `plays_with(Hit, min(1,n+0.2), 1)` | `Layer::new(Voice::HitSolid).gain(min(1,n+0.2))` | `Event(Ricochet)` to `Voice(HitSolid)` |

Files:

- `src/audio/voice.rs`: four variants `Flop`, `ArrowHit`, `HatOff`, `HitSolid`; `preset()` maps `Flop` to Thud, `ArrowHit | HatOff` to Arrow, `HitSolid` to Hit. `empty()` unchanged; all four banks are non-empty.
- `src/audio/names.rs`: `COUNT` 32 to 36; four `Id` variants; four `Rows` constants with the bundle values above; four `gated(..., None, false, false)` entries; four `Voice::gate()` arms. No new budget or frame-cap exemption.
- `src/audio/route.rs`: four arms changed at `:174`, `:176`, `:178`, `:229`, with citations updated. No other arm, delay, RNG or emitter touched.
- `src/audio/route/delay.rs`: helper is `delayed(voice: Voice, gain: f32, delay: f32)`, builds `Layer::new(voice).gain(gain).delay(delay)`; the module stays live with its single caller, so no dead module is left.
- `src/audio.rs`: one `#[cfg(test)] #[path = "audio/tests/routing_key_rows.rs"] mod routing_key_rows;` after the existing `remaining_name_rows` wiring.

Live deltas are level and limiter identity only: flop -0.9 dB and priority 4 to 1 with a 2-start/0.1 s window instead of 6 at demand 0; arrow-hit -1.9 dB and priority 3 to 2; hat-off +0.8 dB and priority 3 to 4; hit-solid -4.4 dB and priority 3 to 2. Presets, fold gains, rate, delays, layer counts, RNG and sim paths stay put.

## 2. Test changes

- New `src/audio/tests/routing_key_rows.rs` (149 lines): six deterministic tests. A `level()` helper seeds one event through the mixer's own stream and reads named flag, live priority, jittered gain and layer count; an `arm()` helper reads the route layer's preset, key class, fold, rate and delay. No new `Voice`, `Id`, `Row` or `Gate` symbol is named, so the module compiles on the old source. Tests cover flop at `n=0.35`, arrow-hit across `n=0,0.5,1,1.5`, hat-off across `n=0,0.5,1,1.5,2`, Ricochet across `n=0.5,0.6,1,1.5`, brush-independence for all four, and controls (Bow/BowDraw/Throw stay gain-1 unnamed Arrow arms, Land keeps its Thud fold, BulletHit/Bounce keep their landed rows and priorities).
- `tests/arrowhit_gain.rs`: stale `Key::Event(ArrowHit)` assertion replaced with `voice.is_some()` plus `matches!(key, Key::Voice(_))`; gain, rate, delay, preset and layer assertions unchanged.
- `tests/hatoff_gain_delay.rs`: same generic named-key replacement; gain fold, real 0.08 s mixer offset, rate, delay and neighbouring-arm controls unchanged.
- `tests/name_rows_spell_hit.rs`: the Ricochet control now asserts a name, `Preset::Hit` and the unchanged 0.7 gain, with the `c3:7461` citation; the non-prop BulletHit and preset controls stay.
- `tests/bounce_name_row.rs`: ArrowHit and HatOff moved out of the unnamed control list into named assertions with their gains, preset and hat delay; Bow/BowDraw controls stay.
- `tests/emit_ranged.rs`: emitter level pins updated from the old representatives to the bundle rows (arrow `0.20` to `0.16`, ricochet `0.25` to `0.15` at fold `0.8`), with `c3:7213/:7528` and `c3:7210/:7461` citations. No assertion was weakened or deleted.

## 3. Foreground test results

All commands were foreground, scoped to this repo, and no full gate or `scripts/gate.sh` was run.

- `cargo fmt` and `cargo fmt --check`: both exit 0, clean including import order. `git status --short` afterwards showed only the files listed in section 8 plus the other lane's `docs/reports/2026-12-14-hud-pass.md` and `crops/`, which were not touched.
- `cargo test routing_key_rows` (cold target, first build): `6 passed; 0 failed; 0 ignored; 1696 filtered out; finished in 0.09s`. Cold compile took 8m 13s because the target directory had been deleted. Seven pre-existing warnings in unrelated test files are unchanged.
- `cargo test audio::`: `test result: ok. 183 passed; 0 failed; 0 ignored; 1519 filtered out; finished in 1.24s`, plus 0 tests in the binary target.
- `cargo test sim:: -- --quiet`: `test result: ok. 667 passed; 0 failed; 9 ignored; ... finished in 145.74s` (676 lib tests run). Sim paths emit the same sound events with the same magnitudes; no sim RNG draw changed.
- After the fail-on-old restore, `cargo test routing_key_rows -- --quiet`: `6 passed; 0 failed; ... finished in 0.09s`, and `cargo fmt --check` exit 0.

## 4. Fail-on-old proof

Source tree equals `4f8c132` at base. Four production files were copied to a private temp dir and hashed, then restored from `4f8c132` with `git show <rev>:<path>`, leaving the new test module and test wiring in place.

Green SHA-256 before restore:

```
3e22293de46211151332a7cf562637e8c5aa5f2659c0958fadc3c9e81153d70d  src/audio/names.rs
5a7f23d0bf2ae890971a40cb40824fca81aec1cf3289b76c4daf404ce66edb6e  src/audio/voice.rs
85dec91f176059f35f361c61875abb7e2092505af25c2de1e3f8b81b64f0f55c  src/audio/route.rs
c6245575e3d43db8b7c08b8a8d4fb9a5475e1ae0b0d07ef80e3d57ab57e4b520  src/audio/route/delay.rs
```

`cargo test routing_key_rows` on the old source compiled successfully (so the test names no new symbol) and produced:

```
running 6 tests
test audio::routing_key_rows::arrow_hit_reads_its_own_row_across_sizes ... FAILED
test audio::routing_key_rows::ricochet_reads_hit_solid_on_the_live_arm ... FAILED
test audio::routing_key_rows::routing_key_rows_are_not_brush_conditional ... FAILED
test audio::routing_key_rows::flop_reads_its_own_row ... FAILED
test audio::routing_key_rows::hat_off_reads_its_own_row_and_keeps_the_delay ... FAILED
test audio::routing_key_rows::unaffected_arms_and_rows_stay_put ... ok

---- audio::routing_key_rows::arrow_hit_reads_its_own_row_across_sizes stdout ----
thread '...' panicked at src/audio/tests/routing_key_rows.rs:64:9:
ArrowHit n=0 kept the unnamed Arrow arm
---- audio::routing_key_rows::ricochet_reads_hit_solid_on_the_live_arm stdout ----
thread '...' panicked at src/audio/tests/routing_key_rows.rs:104:9:
Ricochet n=0.5 kept the unnamed Hit arm
---- audio::routing_key_rows::routing_key_rows_are_not_brush_conditional stdout ----
thread '...' panicked at src/audio/tests/routing_key_rows.rs:124:13:
Flop lost its name for Who { brush: Unknown, prop: false, undead: false, wet: false }
---- audio::routing_key_rows::flop_reads_its_own_row stdout ----
thread '...' panicked at src/audio/tests/routing_key_rows.rs:45:5:
Flop kept the unnamed Thud arm
---- audio::routing_key_rows::hat_off_reads_its_own_row_and_keeps_the_delay stdout ----
thread '...' panicked at src/audio/tests/routing_key_rows.rs:84:9:
HatOff n=0 kept the unnamed Arrow arm

test result: FAILED. 1 passed; 5 failed; 0 ignored; 0 measured; 1696 filtered out; finished in 0.02s
```

The four production files were then copied back byte-identically; `diff` of the before and after SHA-256 files printed nothing and the wrapper printed `RESTORED_BYTE_IDENTICAL`. The green rerun in section 3 followed. No reverted production file was left.

## 5. PARITY wording and scripted counts

- Added a chronological note before section 2 recording the four landed rows with `c3` citations and superseding the earlier `Key::Event(HatOff)` wording.
- Section 2 row 80: "32 gated names" to "36 gated names"; added the four direct arms with their rows, named keys and unchanged folds; the hat-off clause now says the named arm uses `Key::Voice(HatOff)`.
- Section 3 row 80 bucket: "32 gated names" to "36 gated names" plus the four named rows and named limiters; hat-off now names its own row.
- Section 3 row 4 bucket: hat-off now names `hat-off` with `Key::Voice(HatOff)` and keeps the Arrow preset.
- Script-check after the edit (awk over section 2 and section 3 tables):

```
section2 rows=124 match=81 differs=36 missing=1 invented=6
buckets accepted_divergence=23 accepted_by_rule=10 deliberate_additions=4 total=37 other=0
```

No status, count or bucket moved; all 37 differs-or-missing rows remain in accepted buckets with Open none.

## 6. Line caps, performance and scope

`wc -l` after formatting (source/test files; house cap 200 except the tables already over cap at HEAD):

```
PARITY.md                               285   (doc, no cap)
src/audio.rs                            480   (476 at HEAD, +4)
src/audio/names.rs                      490   (445 at HEAD, +45; already over cap)
src/audio/route.rs                      263   (255 at HEAD, +8; already over cap)
src/audio/route/delay.rs                 15   (16 at HEAD, -1)
src/audio/voice.rs                      132   (124 at HEAD, +8)
src/audio/tests/arrowhit_gain.rs          51
src/audio/tests/bounce_name_row.rs        72
src/audio/tests/emit_ranged.rs            74
src/audio/tests/hatoff_gain_delay.rs      68
src/audio/tests/name_rows_spell_hit.rs    83
src/audio/tests/routing_key_rows.rs      149   (new)
```

All changed and new test files are under 200 lines; growth in the already-over-cap `names.rs` and `route.rs` is the minimum four blocks and four arms. `PARITY.md` is a doc, not a source/test file.

Performance: no new preset, clip, bank, bed, voice slot or allocation path; `no_allocation_after_startup` stays green. Routing stays a fixed `[Layer; MAX_LAYERS]` array, one layer per arm. The only per-event change is four extra gate-table entries (32 to 36), which are static rows, not runtime work. Measured wall times are in section 3: the cold rebuild was 8m 13s because the target was deleted by user permission; warm recompiles after each source swap were 25.27s, 54.93s (old source) and 46.58s (restored). No GUI launch, capture or `--snap-state` run was used, so no visual claim is made here.

## 7. Changed files

Production: `src/audio/voice.rs`, `src/audio/names.rs`, `src/audio/route.rs`, `src/audio/route/delay.rs`.
Test wiring and tests: `src/audio.rs`, `src/audio/tests/routing_key_rows.rs` (new), `src/audio/tests/arrowhit_gain.rs`, `src/audio/tests/hatoff_gain_delay.rs`, `src/audio/tests/name_rows_spell_hit.rs`, `src/audio/tests/bounce_name_row.rs`, `src/audio/tests/emit_ranged.rs`.
Docs: `PARITY.md`, this report.

Full gate and CI watch are left to the coordinator and were not run in this lane.
