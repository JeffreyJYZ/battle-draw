# 2026-12-17: grenade bounce sound

Implementation of `docs/briefs/2026-12-17-grenade-bounce-sound.md`, the bounded
rank-1 slice recommended by `docs/reports/2026-12-17-next-slice-feasibility-15.md`.
One tree, no worktree. Production base `f0d44a2`; working HEAD `e1e986b` is a
docs-only commit one ahead of it, and `git diff --stat f0d44a2 HEAD -- src` is
empty, so the source base is the same. No commit, push, tag or PR. No full gate
or `scripts/gate.sh` was run; the coordinator runs those.

## 0. Factual checks and errors found

1. Bundle lines check out. `c3:3715-3720` emits `X.d.Bounce` on a solid-wall
   rebound at `0.8 * min(1, hypot(vx,vy)/200)` at `p.x[e],p.y[e]` before the
   candidate move; `c3:3781-3786` emits it on a ground rebounce at
   `min(1, hypot(vx,vy)/200)` at `p.x[e]` before `c3:3794-3795` overwrites the
   velocity; the bank voice is `l("grenade-bounce", 0.25 + 0.75*min(1,n))`
   (`c3:7497-7498`). `Event::Bounce` was already routed to `Preset::Arrow`
   (`src/audio/route.rs:163`) and listed in `catalog::ALL`.
2. **Feasibility line-cap estimate is wrong.** §3 projected
   `src/sim/projectile_step.rs 195 -> about 198`. The literal emit block it
   prescribes (plus the `Det` import) makes the file 207 lines, breaking the
   brief's 200-line cap. Fixed by factoring the emit into a shared
   `pub(super) fn bounce` in `src/sim/projectile_expire.rs`, called from both
   sites; final `projectile_step.rs` is 198 lines.
3. **Coverage recommendation conflicts with the brief and overstates the
   arrays.** §3 says add `Sfx::Bounce` to two arrays in
   `src/audio/tests/coverage.rs` so coverage stays exhaustive, but that file is
   already 248 lines at HEAD, so editing it would leave a changed test file over
   the brief's 200-line cap (250). The first array (`:127-149`) is a curated
   subset, not exhaustive: `Block`, `Spawn`, `UiClick`, `Victory`, `Raise`,
   `Teleport`, `Steam` and `WaterShock` are already absent. The second array
   (`:188-219`) is exhaustive over the pre-Bounce enum. Neither addition is
   needed for correctness: `Event::Bounce` is already in `ALL` and already
   audibility-tested by `audio::coverage::every_other_event_has_an_audible_source`,
   and the new sim test reads the ring's event name, so it exercises the
   `Sfx -> Event` bridge end to end. `coverage.rs` was left untouched.
4. **Ground emit needs a grenade gate that §1 does not name.** §1 says emit in
   `projectile_expire.rs:35-53`. That shared block also runs when ice grants a
   relight (`c3:3777`) to any projectile, while the bundle's rebound is in the
   grenade-only `lt` path (`c3:3782`). The emit is gated on `p.lobbed()`, so a
   non-grenade relight still names no `Bounce`. Both non-grenade controls pin
   this.
5. **Residual, not a factual error:** the ring stores the raw magnitude `n`,
   which the tests assert, but `Event::Bounce` still routes at the port's
   Arrow-preset gain of 1 (`route.rs:142-152`, `:163`), not the bank's
   `0.25 + 0.75*n` fold. Recorded honestly in PARITY row 4's bucket wording as
   the existing preset/gain choice; no route assertion was relaxed.

## 1. Production change

- `src/audio/sfx.rs`: added `Sfx::Bounce` with the `c3:7497-7498` citation.
- `src/audio/catalog.rs`: added `Sfx::Bounce => Event::Bounce`.
- `src/sim/projectile_expire.rs`: added `bounce(w, x, scale, vel)` (uses
  `det_hypot` for cross-platform determinism, stores `scale * min(1, speed/200)`
  raw in the ring), and called it inside the `p.bounces > 0` arm at `p.pos.x`,
  scale 1.0, before scatter, gated on `p.lobbed()`.
- `src/sim/projectile_step.rs`: called `bounce(w, from.x, 0.8, p.vel)` in the
  `p.lobbed()` wall arm before `vel *= WALL_RESTITUTION`. The bullet wall arm
  keeps `Ricochet` (`c3:6411`) and the plasma wall arm keeps its burst.
- No new state, field, pool, RNG draw, dust kind, deflect or capture. HP, push,
  stun, hat, motion, RNG order and the golden digest are unchanged.

## 2. Tests

New `src/sim/grenade_bounce_sound_tests.rs` (165 lines), wired by two
`#[cfg(test)] #[path]` lines in `src/sim/mod.rs`. The oracle reads
`sounds.kind_name` / `sounds.size` / `sounds.position` only; the file names no
new production symbol, which is what makes the fail-on-old tree compile.

- `wall_rebound_queues_one_bounce_at_the_bundle_magnitude`: 190 px/s grenade,
  wall at x=300, `dt=0.55`. One `Bounce`, size `0.76`, position x `200.0`,
  velocity x `-95.0` (motion unchanged).
- `ground_rebounce_queues_one_bounce_before_the_scatter`: 100 px/s grenade,
  `bounces=1`, `life=0.01`, `dt=0.02`. One `Bounce`, size `0.5` (post-scatter
  would be `0.25`), position x `202.0`, grenade still alive.
- Controls: plasma wall burst (`Bounce` empty, one `Explosion`); bullet wall
  (one `Ricochet`, `Bounce` empty, bullet removed); spent grenade (`Bounce`
  empty, one `Explosion`).

Targeted results, all green on the final production:

```
cargo test --lib grenade_bounce_sound       5 passed; 0 failed
cargo test --lib projectile_step::          8 passed; 0 failed
cargo test --lib audio::coverage           12 passed; 0 failed
cargo test --lib determinism                2 passed; 0 failed
```

`cargo fmt` and `cargo fmt --check` both passed. The seven warnings in the
build are pre-existing unused imports / `mut`s in unrelated test files.

## 3. Fail-on-old proof

Both sim files were copied to a private temp backup, checksummed, then replaced
byte-for-byte with `git show f0d44a2:<path>`; an EXIT trap copied them back.
The new test module and `mod.rs` wiring stayed in place.

SHA-256 before and after restore, identical pairs:

```
8eb0db96e43d5258c8fd2618482f6ed5648e574cbc827b22aaf1f7c3114aa90c  src/sim/projectile_step.rs
6da354d6f055f41442aa2d74bc371cf10ac5c8dbe170fe1b8419564f312014c4  src/sim/projectile_expire.rs
```

Red run against `f0d44a2` production (exact failing lines):

```
running 5 tests
test ...::spent_grenade_burst_queues_no_bounce ... ok
test ...::bullet_wall_keeps_ricochet_and_queues_no_bounce ... ok
test ...::plasma_wall_burst_queues_no_bounce ... ok
test ...::ground_rebounce_queues_one_bounce_before_the_scatter ... FAILED
test ...::wall_rebound_queues_one_bounce_at_the_bundle_magnitude ... FAILED

thread '...ground_rebounce_queues_one_bounce_before_the_scatter' panicked at src/sim/grenade_bounce_sound_tests.rs:91:5:
assertion `left == right` failed: ground rebounce queued 0 Bounce events
  left: 0
 right: 1
thread '...wall_rebound_queues_one_bounce_at_the_bundle_magnitude' panicked at src/sim/grenade_bounce_sound_tests.rs:63:5:
assertion `left == right` failed: wall rebound queued 0 Bounce events
  left: 0
 right: 1
test result: FAILED. 3 passed; 2 failed; 0 ignored; 0 measured; 1649 filtered out
```

Only the two `Bounce` assertions went red; all three controls stayed green, so
the test compiles and isolates the missing emissions. After restore, the same
command returned `5 passed; 0 failed`. No reverted production was left behind.

## 4. PARITY wording and scripted counts

`PARITY.md` gained one section-1 paragraph, one sentence in row 4's section-2
delta and one in row 4's section-3 bucket wording. The section-3 sentence says
the Arrow preset and its bank gain stay the existing recorded choice (row 80),
so no row closes. Row 4 stays `differs` / accepted divergence. Scripted check
after the edits, using the two `awk` pipelines recorded in
`docs/reports/2026-12-17-bullet-submerged-skip.md`:

```
rows 124      81 match   36 differs   1 missing   6 invented
bucket rows 37    23 accepted divergence   10 accepted by the rule   4 deliberate addition
```

Open: none. Counts and buckets 23/10/4 = 37 are required values and none moved.

## 5. Performance

Two `emit_source` calls on the rebound paths, each one ring-slot write plus one
`det_hypot`; the shared helper is inlined by the optimizer. No allocation, no
new per-tick scan and no sim RNG consumption. The golden-trajectory digest test
stays green, confirming no sim-state change.

## 6. Line caps and files

`wc -l` after `cargo fmt`:

```
82   src/audio/sfx.rs
128  src/audio/catalog.rs
198  src/sim/projectile_step.rs
138  src/sim/projectile_expire.rs
189  src/sim/mod.rs
165  src/sim/grenade_bounce_sound_tests.rs
261  PARITY.md
```

All source, test and PARITY files are at or under 200 lines except `PARITY.md`,
which is a document, not source or a test; the brief's cap is on source/test
files. `src/audio/tests/coverage.rs` was not edited for the reason in §0.3.

The lane did not run the gate; coordinator ran `scripts/gate.sh` in main session after lane stopped: `GRENADE_BOUNCE_GATE_EXIT=0`, `FMT_OK`. Log `/tmp/bd-grenade-bounce-sound-gate.log`: `ok. 1637 passed; 0 failed; 17 ignored; finished in 112.23s`; `ok. 48 passed; 0 failed; finished in 43.12s`; `ok. 0 passed; 0 failed; finished in 0.00s`.

Unrelated working-tree entries observed and left untouched:
`M docs/reports/2026-12-14-hud-pass.md`, `?? crops/`, and the untracked brief
`docs/briefs/2026-12-17-grenade-bounce-sound.md`. They are not part of this
slice and nothing was reverted.
