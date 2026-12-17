# 2026-12-17 — arrow shield-block sound (`Block`, not `Ricochet`)

Implementation of `docs/briefs/2026-12-17-arrow-block-sound.md`, the bounded
rank-2 follow-on from `docs/reports/2026-12-17-next-slice-feasibility-9.md`.
Branch `fix/arrow-block-sound`, HEAD `274c12d`, one tree, no worktree. No
commit, push, tag or PR. No GUI launch, capture, probe, full gate or
`scripts/gate.sh` run in this lane.

## Production summary

A shield-facing arrow in the bundle names `Block`, while a shield-facing bullet
names `Ricochet`. With the Roman's `block = 0.65` now landed (#163), the
`blocked < 0.5` branches are live, so the arrow branch was wrong.

- `src/sim/projectile_arrow.rs`: the `ft` body-hit arm now emits
  `crate::audio::Sfx::Block` when `blocked < 0.5`; an unblocked hit keeps
  `ArrowHit`. Sound size stays `1.0` and the `45 * blocked` / `0.1 * blocked`
  knockback, damage, hit count and arrow removal are unchanged. A comment
  records the `c3:3899` vs `c3:6401` split.
- `src/audio/sfx.rs`: added the `Block` ring variant. It did not exist at HEAD.
- `src/audio/catalog.rs`: `Sfx::Block` maps to `Event::Block`, which is already
  one of the four silent events (`src/audio/route.rs:208`,
  `Route::silent(Preset::Hit)`). No new preset or voice is introduced.
- `src/sim/projectile_step.rs`: the shared step's `blocked < 0.5` arm keeps
  `Ricochet` for bullets and flames. Only its comment was wrong: it cited the
  arrow arm (`c3:3898-3904`) as ricochet. The citation now points at the bullet
  arm (`c3:6400-6406`) and sends arrow readers to `projectile_arrow.rs`.
- `src/audio/tests/coverage.rs`: the new variant was added to the completeness
  array in `no_sfx_reaches_the_three_inert_family_choices`. It is deliberately
  absent from `every_sfx_the_sim_can_emit_plays`, which asserts audibility and
  must not include a silent event.

Arrows never reach `projectile_step.rs`'s body-hit arm: `step_one` dispatches
them to `arrow_path::step` (`src/sim/projectile_step.rs:46-49`), so no projectile
mechanic outside the arrow sound changed.

## Bundle lines (verified in `docs/research/assets/c3e6031.pretty.js`)

- `c3:3895`: `const x = Object(B.h)(t, l, p.damage[e], c, h, m);` - the shield
  multiplier the sound gate reads.
- `c3:3898-3904`: `t.sounds.emit(x < 0.5 ? X.d.Block : X.d.ArrowHit, n, o, 1,
  u.type[l])`; `c3:3899` is the `Block` name, `c3:3902` is magnitude `1`.
- `c3:6400-6401`: `l < 0.5 ? X.d.Ricochet : f ? X.d.ArrowHit : X.d.BulletHit`
  for the bullet/flame path. `c3:6404` is `f ? 0.5 : Math.min(1.5, d / 30)`.
- `c3:5549`: Roman `shield: { arc: 0.5, block: 0.65, brace: 40 }`;
  `c3:10995-10998` and `c3:11028-11039` give `m = 1 - R` with `R = r.block`.

## Deterministic tests

New module `src/sim/projectile_arrow_block_sound_tests.rs` (170 lines),
registered in `projectile_arrow.rs`. It drives production `step` for arrows and
production `projectile_hits` for bullets, then counts ring events by kind name.
Fixtures put a shooter at x=150 and a Roman facing +x at x=100, so the attacker
is inside the shield arc and `m = 0.35 < 0.5`; an unshielded Soldier target is
the control. Roman eye-shot is 0 (`defs_flags.rs:84-86`), so no blind arm fires.

- `a_shield_facing_arrow_sounds_block_not_ricochet`: exactly one `Block`, zero
  `Ricochet`, arrow consumed.
- `a_shield_facing_bullet_keeps_ricochet`: exactly one `Ricochet`, zero `Block`.
- `an_unblocked_arrow_keeps_arrow_hit`: one `ArrowHit`, zero `Block` or
  `Ricochet`.
- `an_unblocked_bullet_keeps_bullet_hit`: one `BulletHit`, zero `Ricochet`.

Targeted results, all green after the fix:

```text
cargo test --lib block_sound_tests
test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 1610 filtered out; finished in 0.00s

cargo test --lib projectile_arrow
test result: ok. 11 passed; 0 failed; 0 ignored; 0 measured; 1603 filtered out; finished in 0.00s

cargo test --lib roman_shield_block_tests
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 1612 filtered out; finished in 0.00s

cargo test --lib audio::coverage
test result: ok. 12 passed; 0 failed; 0 ignored; 0 measured; 1602 filtered out; finished in 0.09s
```

`cargo fmt` then `cargo fmt --check` were clean, including import order.

## Fail-on-old evidence

Temporarily reverted only the production emit arm in `src/sim/projectile_arrow.rs`
from `Sfx::Block` back to `Sfx::Ricochet`, the exact old behavior at `274c12d`
(`projectile_arrow.rs:79`). The new tests do not name `Sfx::Block`, so the tree
compiles unchanged. Checksums (`shasum -a 256`):

```text
fixed, before revert   6f156a0d28ccd5f85ce8e92434a1c72a8db039a7d38a26ee40b30bec16e9a3f9
old-behavior revert    3ed6f02c63ed9fa1fb74d3d4249a8d12a3cad435f7547d92fe87db9820e5b8b7
restored, after revert 6f156a0d28ccd5f85ce8e92434a1c72a8db039a7d38a26ee40b30bec16e9a3f9
```

Red run, exact decisive output from `cargo test --lib block_sound_tests -- --nocapture`:

```text
running 4 tests

thread 'sim::projectile_arrow::block_sound_tests::a_shield_facing_arrow_sounds_block_not_ricochet' (57474546) panicked at src/sim/projectile_arrow_block_sound_tests.rs:76:5:
assertion `left == right` failed: blocked arrow lost its Block
  left: 0
 right: 1
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace
test sim::projectile_arrow::block_sound_tests::a_shield_facing_bullet_keeps_ricochet ... ok
test sim::projectile_arrow::block_sound_tests::an_unblocked_bullet_keeps_bullet_hit ... ok
test sim::projectile_arrow::block_sound_tests::an_unblocked_arrow_keeps_arrow_hit ... ok
test sim::projectile_arrow::block_sound_tests::a_shield_facing_arrow_sounds_block_not_ricochet ... FAILED

test result: FAILED. 3 passed; 1 failed; 0 ignored; 0 measured; 1610 filtered out; finished in 0.00s
```

After restoring, the checksum matched the original byte-for-byte and
`cargo test --lib block_sound_tests` was 4/4 green again. No reverted production
was left behind.

## PARITY wording and scripted counts

`PARITY.md` row 4 (section 2 and its section 3 bucket) and the pre-section-2
narrative now record the landed sound fix: `c3:3899` `Block` for a shield-facing
arrow, `c3:6401` `Ricochet` for bullets, the new `Sfx::Block` mapping to silent
`Event::Block`, the corrected shared-step citation and the four pinned cases.
Row 4 stays `differs` (accepted divergence); no status moved.

The two count scripts from `docs/reports/2026-12-16-record-consistency.md:69-70`
produced identical output before and after the PARITY edit:

```text
  36 differs
   6 invented
  81 match
   1 missing
  10 accepted by the rule
  23 accepted divergence
   4 deliberate addition
```

So 124 rows with 81 match / 36 differs / 1 missing / 6 invented, and buckets
23 / 10 / 4 = 37, open 0.

## Factual errors found in the brief and feasibility report

1. **`Sfx::Block` does not exist at `274c12d`.** Feasibility report §0 item 5
   (`src/audio/sfx.rs:44`), §2 rank 2 ("compiles against `9a62ab2` (`Sfx::Block`
   exists)") and brief line 26 all assume it exists. `src/audio/sfx.rs:44` is
   `Flame,`; `rg "Block" src/audio` at HEAD found only `Event::Block`
   (`src/audio/catalog.rs:44`) and its silent route (`src/audio/route.rs:208`).
   Emitting `Sfx::Block` at HEAD would not compile. The fix therefore needed
   three supporting edits (`sfx.rs`, `catalog.rs`, the `coverage.rs` pin), not
   the single arrow line the report predicted. The fail-on-old red run above is
   a behavioral revert of the arrow arm, not a literal compile against
   `9a62ab2`.
2. **Brief line 7 points at the wrong emission site.** `src/sim/projectile_step.rs:138-141`
   is a misleading *comment*, not the live arrow sound. Arrows dispatch to
   `projectile_arrow.rs::step` at `projectile_step.rs:46-49`, so changing the
   shared arm would leave the arrow sound untouched and break bullets. Only its
   comment/citation was corrected; production behavior changed in
   `projectile_arrow.rs`.
3. Everything else checked out: `c3:3895`, `:3899`, `:6401` and `:5549` carry
   the cited text; the Roman's 0.65 block is landed; the bullet arm is genuinely
   `Ricochet`; the arrow `submerged` predicate and flame hit-order stay deferred;
   `Event::Block` maps to the silent Hit route at `src/audio/route.rs:208`.

## Performance notes

First targeted compile after the edits took 21.17 s wall; the fail-on-old
recompile took 6.84 s and the restored-tree recompile 6.34 s. Each test group
finished in under 0.10 s. Seven pre-existing unused-import / unused-variable
warnings in unrelated test files (`battle/chrome_controls_tests.rs`,
`dev/e2e_hover_tests.rs`, `visuals/tests/arm_layer.rs`,
`battle/terrain_ice_stroke_tests.rs`) appeared on every run and were not
introduced or changed here.

## Line caps and changed files

`wc -l`: `src/audio/sfx.rs` 79, `src/audio/catalog.rs` 127,
`src/audio/tests/coverage.rs` 248, `src/sim/projectile_step.rs` 185,
`src/sim/projectile_arrow.rs` 162, `src/sim/projectile_arrow_block_sound_tests.rs`
170; `PARITY.md` 249 (documents exempt). `src/audio/tests/coverage.rs` was
already 247 lines at HEAD, so it was over the 200-line cap before this slice;
this change adds one entry to an existing array and does not restructure that
pre-existing file.

Changed or new files:

- `src/sim/projectile_arrow.rs` (arrow emit arm, citation comment, test module)
- `src/audio/sfx.rs` (new `Sfx::Block` variant)
- `src/audio/catalog.rs` (`Sfx::Block` to `Event::Block`)
- `src/audio/tests/coverage.rs` (completeness pin)
- `src/sim/projectile_step.rs` (comment/citation correction)
- `src/sim/projectile_arrow_block_sound_tests.rs` (new tests)
- `PARITY.md` (row 4 and count-narrative wording)
- `docs/reports/2026-12-17-arrow-block-sound.md` (this report)

This lane did not run `scripts/gate.sh` or any full suite. The coordinator ran it in the main session after the lane stopped: `ARROW_BLOCK_SOUND_GATE_EXIT=0`, `FMT_OK`.

`test result:` lines from `/tmp/bd-arrow-block-sound-gate.log`: `ok. 1597 passed; 0 failed; 17 ignored; finished in 82.52s`; `ok. 48 passed; 0 failed; finished in 19.94s`; `ok. 0 passed; 0 failed; finished in 0.00s`.
