# 2026-12-17 — flame deep-water life cut and Steam

Implementation of `docs/briefs/2026-12-17-flame-water-steam.md`, the bounded
rank-3 slice recommended by `docs/reports/2026-12-17-next-slice-feasibility-7.md`.
One tree, no worktree, no commits, pushes, tags or PRs. No full gate: that step
belongs to the coordinator.

## 0. Factual checks and errors

1. The brief checks out. `git rev-parse --short HEAD` printed `67d77b4` on
   `fix/flame-water-steam`, and `git log -2` shows #159 (arrow Splash) and #160
   (arrow mine arm) already on top of feasibility-7's `91f50df`. Ranks 1 and 2
   are landed; rank 3 is the remaining flame slice.
2. Every bundle citation in feasibility-7 §2 rank 3 checks out. `c3:3569` is
   `dt = w.a`, so `p.life[e] -= 4 * w.a` (`c3:3599`) is a `4 * dt` cut. `c3:3572-3579`
   take the tick's start point `r,c` and compute the wall raycast `v` before the
   water arm, and `c3:3663-3669` do wall removal and the ordinary `dt` life step.
   `c3:3600-3601` are the `0.08` roll and the size-`0.5` Steam puff at `-PI/2`.
   `DEEP_LEVEL` is `0.75` (`src/sim/terrain_mask.rs:34`) and the bundle's `K.d`
   is `0.75` (`c3:11955`). The port has no oil field, so `oil.slickAt === 0`
   (`c3:3598`) is inert as the report says.
3. **Error in feasibility-7 §2 rank 3 (`:101-104`): the recipe calls for
   `water_fx::splash`, which would raise a ripple the bundle does not.** The arm's
   puff is `m.a.Steam` (`c3:3601`), and the bundle's `makeRipples` splats only
   puffs whose kind is `m.a.Splash` (`c3:28031`). A Steam puff leaves the surface
   flat. This implementation records the Steam puff only and asserts a flat
   ripple in the test. The report's separate `t.steam.add` partial-slice note is
   correct.
4. Two smaller omissions in the same paragraph: it says "two named constants",
   but full fidelity needs four (`4`, `0.08`, `0.5` and the sound magnitude), and
   it names the Steam sound without its magnitude. The bundle emits
   `X.d.Steam` at `18 / X.c` (`c3:3603`); `X = n(410)` (`c3:3477`) and module
   410 exports `c` as `h = 26` (`c3:11596-11598`, `:11648`), so the magnitude is
   `18 / 26 = 0.6923`, not `1`.
5. No other factual error found in the brief or the feasibility report.

## 1. Production change

`src/sim/projectile_flame.rs` (181 lines), in `step`:

- Four named constants: `DEEP_STEAM_LIFE_CUT` `4.0` (`c3:3599`),
  `DEEP_STEAM_CHANCE` `0.08` (`c3:3600`), `DEEP_STEAM_PUFF_SIZE` `0.5`
  (`c3:3601`) and `DEEP_STEAM_SOUND_SIZE` `18.0 / 26.0` (`c3:3603`, `:11648`).
- Gated on `w.depth_at(from) >= DEEP_LEVEL`, matching the bundle's water-cell and
  `depthAt(r,c)` gates at the tick's start point. `World::depth_at` returns 0
  where the grid has no cell, so the `water.cells > 0` check is subsumed.
- Every deep-water tick subtracts `4 * dt` from the flame's life, before the
  ordinary `dt` step at the end of `step`: `5 * dt` in total.
- On `w.rng.next_f32() < 0.08`, one `DustKind::Steam` request of size `0.5` at
  `-PI/2` anchored at `from`, and one `Sfx::Steam` event at magnitude `18/26`.
  No ripple splat, for the reason in §0 item 3.
- The arm sits after `to` is computed and before `wall_at`, as in the bundle's
  comma expression (`c3:3579-3604`). The RNG draw is the first sim draw in the
  tick, so it precedes the per-body kindle draws; on a dry flame no draw is
  spent. `t.steam.add` (`c3:3602`) still has no port counterpart, so the row is a
  partial slice and stays `differs`.

All landed flame behavior is unchanged: damage halving, the `p.alight[e]` push
gate, the `hp > 0` guard, the unscaled push vector, `radius + j` reach, the
`2.5 * flammability` / `6.4 s` kindle, the non-prop wander re-aim and the
per-tick multi-hit loop. The arrow's deep-water Splash and mine arm are
untouched.

## 2. Tests and targeted results

New `src/sim/projectile_flame_steam_tests.rs` (145 lines), hooked from
`projectile_flame.rs`. It drives production `step` with a zero-velocity flame,
no units and one deep Water terrain. Seeds are found by scanning
`Rng::new(seed).next_f32()` for the first draw above or below `0.08`; all
expected values are local oracles, not production constants.

- `deep_water_cuts_life_and_steams_on_the_roll`: `5 * dt` life lost, one Steam
  sound at `18/26`, one Steam puff of size `0.5` at `-PI/2` at the tick's start
  point, and a flat ripple after one water step.
- `deep_water_still_cuts_life_when_the_roll_misses`: `5 * dt` life lost, no
  sound and no puff.
- `a_dry_flame_keeps_its_life_and_stays_silent`: `dt` life lost, no sound, no
  puff, flame still alive.

`cargo fmt` exited 0 and `cargo fmt --check` printed no output. Targeted runs,
redirected to files (never piped through `tail`), then read:

- `cargo test --lib steam_tests`: exit 0,
  `test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 1602 filtered out; finished in 0.00s`.
- `cargo test --lib projectile_flame`: exit 0,
  `test result: ok. 18 passed; 0 failed; 0 ignored; 0 measured; 1587 filtered out; finished in 0.00s`.
  All five existing flame test modules stay green with no assertion relaxed.
- `cargo test --lib projectile_path_tests`: exit 0,
  `test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 1599 filtered out; finished in 0.00s`.

The test profile emitted seven pre-existing unused-import/unused-variable
warnings in unrelated modules; none is in either changed file.

## 3. Fail-on-old proof

Fixed `src/sim/projectile_flame.rs` was saved to a private scratch dir and
hashed before any swap:

```text
963934df180d136a18657286f6f8253179755d7816e6b978b5f33d35e9edbf9d  src/sim/projectile_flame.rs
```

Only the new water arm was removed; the four constants and the test hook were
kept so the new test compiled against old logic. The old build warned
`unused import: super::dust::DustKind` and `unused import: super::terrain_mask::DEEP_LEVEL`,
confirming that the arm was the only reverted code. `cargo test --lib
deep_water_cuts_life_and_steams_on_the_roll` gave exit 101:

```text
test sim::projectile_flame::steam_tests::deep_water_cuts_life_and_steams_on_the_roll ... FAILED
thread 'sim::projectile_flame::steam_tests::deep_water_cuts_life_and_steams_on_the_roll' panicked at src/sim/projectile_flame_steam_tests.rs:83:5:
life lost 0.19999981
test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 1604 filtered out; finished in 0.00s
```

Production was then restored from the saved copy. `shasum -a 256 -c` printed
`src/sim/projectile_flame.rs: OK`, a fresh hash matched
`963934df180d136a18657286f6f8253179755d7816e6b978b5f33d35e9edbf9d`, and `cmp`
reported byte identity. A post-restore `cargo test --lib steam_tests` was green
again with the `3 passed` line quoted in §2. No old logic remains.

## 4. PARITY wording and scripted counts

Only row 4 (section 2 and its section 3 bucket) was edited. Its "Ours" citation
now includes `projectile_flame.rs:1-181` and `projectile_flame_steam_tests.rs`;
both row 4 entries record the `4 * dt` cut, the `0.08` Steam roll, the size-`0.5`
puff, the `18/26` sound and the flat surface, with the missing `t.steam.add`
channel named. Row 4 stays `differs` / accepted divergence; no other row or
bucket changed, and **Open: none** is unchanged.

Awk over the final `PARITY.md`, section 2 table rows by status and section 3
rows by bucket text before any `:` suffix, header and separator lines excluded
by requiring a numeric (optionally `a`/`b`/`c` suffixed) id field:

```text
rows=124 match=81 differs=36 missing=1 invented=6
buckets=37 divergence=23 byrule=10 addition=4
```

The counts are unchanged. An earlier pass without the numeric-id filter counted
the two header/separator rows in each section and printed 126/39; the filter
above gives the required 124/37.

## 5. Performance notes

Every live flame pays one `World::depth_at` lookup per tick. Over deep water it
also pays one `Rng::next_f32` draw; on the 8 % branch it records one fixed-size
dust request and one fixed-size sound event. Dry flames, walls, hits and every
other projectile path are unchanged. No allocation, no new field, no new pool,
no per-frame work and no ripple splat: the cost is per projectile tick, not per
frame.

## 6. Gate

The full gate was not run by this lane, per the brief. The coordinator ran
`scripts/gate.sh` in the main session after the lane stopped:
`FLAME_STEAM_GATE_EXIT=0`, `FMT_OK`. All three `test result:` lines from
`/tmp/bd-flame-water-steam-gate.log`:

- `test result: ok. 1588 passed; 0 failed; 17 ignored; 0 measured; 0 filtered out; finished in 351.97s`
- `test result: ok. 48 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 59.09s`
- `test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s`

## 7. Changed files

- `src/sim/projectile_flame.rs` — 181 lines (<=200).
- `src/sim/projectile_flame_steam_tests.rs` — new, 145 lines (<=200).
- `PARITY.md` — row 4 wording in sections 2 and 3 only.
- `docs/reports/2026-12-17-flame-water-steam.md` — this report.

No existing report or brief was touched; the untracked
`docs/briefs/2026-12-17-flame-water-steam.md` was left as received.
