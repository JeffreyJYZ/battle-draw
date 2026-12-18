# 2026-12-18: Grenadier Throw sound and named rows

Implementation of `docs/briefs/2026-12-18-grenadier-throw-sound.md`: bounded rank 1 from
`docs/reports/2026-12-18-next-slice-feasibility-26.md` plus its verified rank-2 Giant follow-on.
One tree, no worktree, no commit, no push, no PR, no capture, no GUI launch, no gate.

## 0. Factual errors found in the brief and the feasibility report

1. **Stale HEAD and branch.** Brief line 13 and feasibility §0(1) (report line 10) say the source is
   PR #183 head `97b50c3` on `fix/audio-routing-keys`. At dispatch HEAD was `fb94bc2`
   (`docs: twenty-sixth residual slice feasibility`) on `fix/grenadier-throw-sound`; PR #183 was
   squash-merged as `dd186bf`. `git cat-file -t 97b50c3` is a commit, but
   `git merge-base --is-ancestor 97b50c3 HEAD` exits 1, so it is not on this branch.
   `git diff --stat 97b50c3 HEAD -- src` is empty, so the `src/` tree is byte-identical to that
   object and the fail-on-old pin remains valid.
2. **Wrong gain fold.** Feasibility §2 rank 1 (report line 70) specifies the `throw` layer gain as
   `(1.4*size).min(1.4)`. The bundle at `c3:7531` is `l("throw", Math.min(1.4, n), R(n))`, i.e.
   `size.min(1.4)`. At the Grenadier's size 1 the right gain is 1.0, not 1.4. Production uses
   `size.min(1.4)`; the test pins 0.5 at size 0.5, 1.0 at size 1 and the 1.4 clamp at size 1.5.
   This error also makes the report's "gain 1.4 at size 1" reading in §2 inconsistent with its own
   line 73, which correctly gives volume 0.22 at size 1.
3. **Stale line-count estimate.** Feasibility §3 (lines 119-121) estimates `names.rs` 489 to about
   501, `voice.rs` 132 to 135, `route.rs` 263 to about 267, `sfx.rs` 82 to 84 and a 60-75-line new
   test. Measured after `cargo fmt`: `names.rs` 490 -> 513, `voice.rs` 132 -> 136, `route.rs`
   263 -> 272, `sfx.rs` 82 -> 85, `throw_rows.rs` 143, `giant_throw.rs` 197 -> 200.
4. **"Tests name no new symbol" is only partly true here.** Feasibility line 85 claims this for the
   fail-on-old tests. `throw_rows.rs::the_throw_sfx_starts_both_layers` and the inert-family pin
   list in `coverage.rs` name `Sfx::Throw`, so a full all-old restore would not compile. The red in
   §4 restores only the behavior files (`route.rs`, `attack_fire.rs`, `giant_throw.rs`) to
   `97b50c3` and keeps `sfx.rs`/`catalog.rs`/`voice.rs`/`names.rs` at the new revision. The failure
   still comes entirely from the old Throw route and the old emitters.
5. **Coverage recommendation applied in part.** Feasibility line 82 says to add `Sfx::Throw` to two
   pin lists in `coverage.rs`. It was added to the inert-family list (lines 189-219) but not to
   `every_sfx_the_sim_can_emit_plays` (lines 127-149): that control asserts exactly one started
   voice for a non-budgeted event, while the new Throw arm starts two. The new `throw_rows.rs`
   test covers the two-layer `play` path instead. No assertion was relaxed or removed.
6. **Bundle citations check out.** `c3:5080`, `c3:7214`, `:7216`, `:7194-7200`, `:7416-7418`,
   `:7529-7533` and `c3:21441` all match `docs/research/assets/c3e6031.pretty.js`. Reports 24 and
   25 wrongly treated `throw`/`grenade-pin` as inert; feasibility §0(4) already corrects that.

## 1. Bundle evidence

- `c3:5072-5084`: the grenade launch branch (`P.a.Grenade`, blast and bounces) ends with
  `t.sounds.emit(X.d.Throw, u.x[i], u.y[i], 1, u.type[i]);`. Magnitude is 1.
- `c3:7214`: `throw: v(0.22, 1, 3)`. `c3:7216`: `"grenade-pin": v(0.2, 1, 3, 0.06)`.
  `v()`'s default jitter is 0.08 (`c3:7194-7200`), so `throw` jitter is 0.08 and `grenade-pin`
  jitter is 0.06. Neither name has a `perSecond`, `burst` or `always` flag in the row table.
- `c3:7529-7533`:
  `case f.d.Throw: if (b === h.e.Ninja) return [l("shuriken-throw")];`
  `const t = l("throw", Math.min(1.4, n), R(n));`
  `return b === h.e.Grenadier ? [l("grenade-pin"), t] : [t];`
  A Giant is not a Ninja or Grenadier here, so it takes the single `[t]` arm.
- `c3:7416-7418`: `R(n) = Math.min(1.25, Math.max(0.6, 1 / Math.sqrt(Math.max(0.2, n))))`.
- `c3:21441`: the Giant's release emits `t.sounds.emit(M.d.Throw, ..., 2, u.type[i]);`.

## 2. Production change

- `src/audio/sfx.rs`: new `Sfx::Throw` beside `Sfx::Launch`.
- `src/audio/catalog.rs`: `Sfx::Throw` maps to the existing `Event::Throw`.
- `src/sim/attack_fire.rs`: the launch selection becomes a three-way match: Archer `Bow`,
  Grenadier `Throw`, every other gun `Launch`. The Grenadier keeps magnitude 1, the same `who`,
  one sound emission, one RNG draw per shot, the same projectile, damage, `shots` stat and
  cooldown.
- `src/audio/route.rs`: `Throw` is split out of `Bow | BowDraw`. It builds two named layers in the
  bundle's order: `GrenadePin` at gain 1, rate 1, then `Throw` at gain `size.min(1.4)` and rate
  `size_rate(size)`. Both use `Key::Voice(_)` and the Arrow preset; neither has samples missing.
  `Bow`, `BowDraw`, `Shot` and every other arm stay byte-identical.
- `src/audio/voice.rs`: `GrenadePin` and `Throw` variants, both mapped to `Preset::Arrow`.
- `src/audio/names.rs`: `COUNT` 36 -> 38, two `Id` variants, two `Rows` constants
  (`0.2/3/1/0.06` and `0.22/3/1/0.08`), two `gated(.., None, false, false)` entries and two
  `gate()` arms. No new budget, frame-cap exemption, preset or delay.
- `src/sim/giant_throw.rs`: one `emit_source(Sfx::Throw, 2.0, ..)` at the top of `launch()`, before
  the velocity writes. No hurl, swing, cooldown or RNG draw moves; the carry and interrupted-hoist
  paths stay silent.
- No `delay.rs`, `Projectile` field, sim RNG draw, golden digest or new preset changes.

## 3. Foreground test results

All commands were foreground, unpiped and inside this repo. Pre-existing warnings in
`chrome_controls_tests.rs`, `e2e_hover_tests.rs`, `arm_layer.rs` and
`terrain_ice_stroke_tests.rs` are unchanged; no warning or error came from this change.

| Command | Result |
| --- | --- |
| `cargo fmt` then `cargo fmt --check` | exit 0, no output |
| `cargo test --lib throw_rows` | 5 passed, 0 failed |
| `cargo test --lib a_grenadier_launch_queues_throw_at_size_one` | 1 passed |
| `cargo test --lib a_soldier_launch_stays_shot_not_throw` | 1 passed |
| `cargo test --lib a_giant_throw_queues_one_throw_at_size_two` | 1 passed |
| `cargo test --lib giant_tree` | 4 passed, 1 ignored (pre-existing bench) |
| `cargo test --lib routing_key_rows` | 6 passed |
| `cargo test --lib coverage` | 12 passed |
| `cargo test --lib audio::` | 188 passed, 0 failed |
| same targeted set after the red proof and restore | all green again |

The new tests are deterministic: the mixer is seeded with `set_state(0)`, the route is read
directly through `Event::route`, and row values come from `GATES` via `Voice::gate`.

## 4. Fail-on-old evidence

Production checksums were taken before the red run, the three behavior files were restored with
`git show 97b50c3:<path> > <path>`, the new tests were run red, then the saved copies were put
back and the same checksums were verified. Restoring `route.rs`, `attack_fire.rs` and
`giant_throw.rs` is exactly the old unnamed `Throw` arm and the old `Launch` emitters; the four
other production files stay new so the tests compile as explained in §0(4).

Red output, verbatim:

```
test audio::throw_rows::throw_folds_size_gain_and_rate ... FAILED
  panicked at src/audio/tests/throw_rows.rs:83:19: index out of bounds: the len is 1 but the index is 1
test audio::throw_rows::throw_rows_are_not_brush_conditional ... FAILED
  assertion `left == right` failed: Throw layer count moved for Who { brush: Unknown, ... }
  left: 1 right: 2
test audio::throw_rows::throw_names_two_gated_arrow_layers ... FAILED
  assertion `left == right` failed: Throw did not keep two layers
  left: 1 right: 2
test audio::throw_rows::the_throw_sfx_starts_both_layers ... FAILED
  assertion `left == right` failed: Sfx::Throw did not start two layers
  left: 1 right: 2
test result: FAILED. 1 passed; 4 failed; 0 ignored; 0 measured; 1705 filtered out

test sim::attack_fire::tests::a_grenadier_launch_queues_throw_at_size_one ... FAILED
  assertion `left == right` failed: expected one Throw, got []
  left: 0 right: 1

test sim::battle::tests::giant_tree_tests::a_giant_throw_queues_one_throw_at_size_two ... FAILED
  panicked at src/sim/battle_tests_giant_tree.rs:180:5: the Giant's throw queued no Throw sound
```

The control inside the red run stayed green: `bow_and_shot_arms_stay_put` passed on the old
route. `routing_key_rows` and `coverage` were verified green after the restore, in the rerun
listed in §3.

Checksums (SHA-256, before the red run and again after restore):

```
4d3726b3b86c6e394e72be64b0ce1f0226188d65df1f19a5e74077019a4f3c63  src/audio/sfx.rs
36889441adf67cfae75237c7809da6a77a1ccddb557784eab77cb5f39f0fb37d  src/audio/catalog.rs
a6ec3e90805fd96b57eb0fd910991d7ac7744c1c0ec6f246f7152a02199ff72f  src/audio/voice.rs
9ad34d450cfc8aba08f6640bc71396cfde8fdf50c2664e7f854477d552964661  src/audio/names.rs
d63ec2a04f2f4399d18e3837fbb388b153d90efc9fb66ea8a4a18e9e1bfced7c  src/audio/route.rs
217dbffa31ea049b8f68285c8c89edc2aacdce457e5a723c3c3484d09f5e4ddf  src/sim/attack_fire.rs
```

`src/sim/giant_throw.rs` was restored to the saved copy byte-identically at that point
(`1ca9e69dfbdbf45f17c80ea6ab71317e0b2660125622b0501a4086718e1eb2e5`), then shortened by two
lines to meet the 200-line cap. Its final checksum is
`621458cd129fc5a825c9747adc49208b8dea6f8993f6dc6653808df9c18e3ae9`; the only difference is
dropping one inline comment and folding its `c3:21441` citation into the existing `launch()`
doc comment, with no behavior change and a green rerun.

## 5. PARITY wording and scripted counts

Row 80's table text (`PARITY.md:141`), its section-3 clone (`:197`) and a dated note before
section 2 now record the Grenadier's two named rows, the `size.min(1.4)` gain and `R(n)` rate, the
38 gated names, and the Giant's magnitude-2 `Throw`. Bucket wording, statuses and counts are
unchanged.

Script check, by section boundaries (`awk -F'|'`, section 2 = lines 61-188, section 3 = lines
190-235 after the note above was added, normalising bucket labels at `:`):

```
section2 rows 124: invented 6, match 81, differs 36, missing 1
section3 bucket rows 37: accepted by the rule 10, accepted divergence 23, deliberate addition 4
```

That is 124 rows, 81 match / 36 differs / 1 missing / 6 invented; 37 differs-or-missing rows in
buckets 23/10/4, Open none.

## 6. Performance notes

No production path allocates or draws a sim RNG value. `Route::list` still fills a fixed
`[Layer; MAX_LAYERS]`; Throw now fills two of its eight slots. The mixer starts two named voices
per Grenadier shot and one per Giant release instead of one unnamed rifle voice per Grenadier
shot. The two new `Gate` rows have no per-second budget and no frame-cap exemption, so they add no
extra RNG draw in `start_voice`. Cold `cargo test` compile took 24 s; warm targeted runs took
0.1-0.4 s, and the whole 188-test audio module ran in 0.77 s. No capture, benchmark or GUI run.

## 7. Line caps

| File | HEAD | Final |
| --- | --- | --- |
| `src/audio/sfx.rs` | 82 | 85 |
| `src/audio/catalog.rs` | 128 | 129 |
| `src/audio/voice.rs` | 132 | 136 |
| `src/audio/names.rs` | 490 | 513 (already over at HEAD) |
| `src/audio/route.rs` | 263 | 272 (already over at HEAD) |
| `src/audio.rs` | 480 | 484 (already over at HEAD) |
| `src/sim/attack_fire.rs` | 169 | 169 |
| `src/sim/giant_throw.rs` | 197 | 200 |
| `src/audio/tests/throw_rows.rs` | new | 143 |
| `src/audio/tests/routing_key_rows.rs` | 149 | 149 |
| `src/audio/tests/coverage.rs` | 248 | 251 (already over at HEAD) |
| `src/sim/attack_fire_tests.rs` | 59 | 94 |
| `src/sim/battle_tests_giant_tree.rs` | 162 | 187 |

Every file that was under 200 at HEAD stays at or under 200. The first draft of
`giant_throw.rs` reached 202 lines; the `c3:21441` citation was folded into the existing doc
comment to bring it to exactly 200 without dropping the reason. No file was trimmed of code or
tests to meet a cap.

## 8. Scope and files changed

The full gate and `scripts/gate.sh` were not run, by brief; the coordinator runs them. The HUD
report edit in `docs/reports/2026-12-14-hud-pass.md` and `crops/` were left untouched.

- `src/audio/sfx.rs`
- `src/audio/catalog.rs`
- `src/audio/voice.rs`
- `src/audio/names.rs`
- `src/audio/route.rs`
- `src/audio.rs`
- `src/sim/attack_fire.rs`
- `src/sim/giant_throw.rs`
- `src/audio/tests/throw_rows.rs` (new)
- `src/audio/tests/routing_key_rows.rs`
- `src/audio/tests/coverage.rs`
- `src/sim/attack_fire_tests.rs`
- `src/sim/battle_tests_giant_tree.rs`
- `PARITY.md`
- `docs/reports/2026-12-18-grenadier-throw-sound.md` (new)
