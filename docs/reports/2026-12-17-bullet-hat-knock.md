# 2026-12-17: swept bullet hat knock reuses the blast hat state

Implementation of `docs/briefs/2026-12-17-bullet-hat-knock.md`, the rank-2
candidate of `docs/reports/2026-12-17-next-slice-feasibility-13.md`. One tree,
no worktree, no commit, push, tag or PR. Branch `fix/bullet-hat-knock` at
`76b768f` verified before edits. No GUI launch, capture or full gate was run.

## 1. Production change

- `src/sim/bullet_hat_knock.rs` (new, 38 lines): `knock(w, j, damage, blocked)`
  gates on `damage >= 50` and `blocked > 0.5` (`c3:6397`), then reuses
  `Unit::hatless` and `Sfx::HatOff` from `At` (`c3:11284-11291`). `At`'s `rng`
  and `t.hats` pool (`:11292-11311`) are absent, as in the landed blast arm.
  Magnitude is `1.0`, `At`'s default `r = 1` (`c3:11286`), and the position is
  the victim's own `u.x[e]` (`:11291`), not the impact point.
- `src/sim/projectile_step.rs:141`: one call after `bullet_hit_push` at `:140`.
  The helper is split out so the step stays under the 200-line cap. Plasma
  returns at `:130-133` and arrows/flames dispatch to their own paths at
  `:42-49`, so only the shared non-plasma bullet sweep reaches the arm.
- `src/sim/defs_flags.rs:74-81`: `hat_for(name)` matches the six `look.hat: !0`
  brushes. `src/sim/defs_table.rs:12` re-exports it and `:66` sets the def flag
  in the `UNIT_DEFS` loop. `src/sim/defs.rs:115-120` adds `hat: bool` with
  `#[serde(default)]`; `unit-stats.json` has no `hat` key.
- `src/sim/mod.rs:13` declares the module; tests are declared by `#[path]` in
  the helper itself (`:37-38`), matching `projectile_step.rs`'s own pattern.
- No new state beyond the def flag, no art, no flying-hat pool, no `alight`
  behaviour, no sim RNG draw. Direct-hit morale shock, bullet push/stun,
  shield block, the blast hat arm, submerged/frozen-aquatic skips, arrow
  behaviour and every landed slice are untouched.

## 2. Bundle lines verified (`docs/research/assets/c3e6031.pretty.js`)

- `:6386` `l = Object(B.h)(t, Y, p.damage[e], c)` is the shield multiplier the
  port already returns from `damage::apply_cause`; `:6388` `d = p.damage[e]` is
  the shot's own damage, before scaling.
- `:6397` `d >= 50 && l > 0.5 && Object(B.o)(t, Y, N / h, I / h)`.
  `:6395` uses the same `d >= 50` for the landed stun, and `:6389-6395` is the
  already-landed `B.p` push.
- `:11284-11291` `At`: `if (!c.hat || 1 === u.hatless[e]) return;`, then
  `u.hatless[e] = 1` and one `HatOff` at magnitude `r` (default 1 at `:11286`).
- `:11299-11311` `t.hats.add(...)`, the physical hat pool, deliberately absent.
- `look.hat: !0` verified at `:4933` Grenadier, `:5583` Roman, `:12410`
  Soldier, `:19177` Mage, `:20504` Sniper, `:22298` Archer. Knight `:15939`
  also declares `!0` but has no port brush; Necromancer `:18352` declares `!1`.
- `src/sim/explosion.rs:179-194` is the existing blast arm: one RNG roll for a
  tossed or killed body, then the same `hatless` bit and `HatOff`. The bullet
  arm adds no roll.
- `src/audio/sfx.rs:52` / `route.rs:163` already carry `HatOff` and map it onto
  the Arrow preset; no audio change was needed.

## 3. Targeted tests (no gate)

New `src/sim/bullet_hat_knock_tests.rs`, 193 lines, drives production
`projectile_hits` with a non-plasma, `blast = 0` shot at a 1000 HP victim.
Fixtures and expected numbers are transcribed independently, so the module
compiles against `76b768f` and reads no new symbol or field.

| Command | Result |
|---|---|
| `cargo test --lib bullet_hat_knock -- --nocapture` | 6 passed, 0 failed |
| `cargo test --lib bullet` | 23 passed, 0 failed |
| `cargo test --lib blast` | 62 passed, 0 failed |
| `cargo test --lib defs` | 1 passed, 0 failed |
| `cargo test --lib determinism` | 2 passed, 0 failed (golden green) |
| `cargo test --lib hat` | 46 passed, 0 failed |
| `cargo fmt` then `cargo fmt --check` | clean |

Six cases: all six hatted brushes lose the hat with one size-1.0 `HatOff`;
damage 70 keeps HP loss 70, push 70, stun 0.22 and the later `BulletHit`
event; damage 30 on a hatted Soldier and damage 70 on an unhatted Piranha keep
the hat; an already-hatless body emits no second `HatOff` but still takes
damage; a shield-facing Roman (`blocked = 0.35`) keeps its hat while damage,
push and stun scale by `0.35`; and the 50 threshold is inclusive with a 60
damage case. The first run failed only on the expected event name:
`Sfx::Impact` routes to event `BulletHit` (`sfx.rs:27`), which the corrected
test asserts. Seven compiler warnings appeared in the test build; all are
pre-existing unused-import / unused-mut warnings in unrelated files.

## 4. Fail-on-old evidence

Only the production call site was reverted: `src/sim/projectile_step.rs` was
restored byte-identically from `git show 76b768f:src/sim/projectile_step.rs`
while the new helper, flag and tests stayed in place. SHA-256:

- new production: `5a410a5e3c23c9e0baea70f646e20cdb5ba1c93f7089ee47b84f0ec539cbcb54`
- old (`76b768f`) during the red run: `a37090876f27a205bfa4b2b9643371855867f5e1a670ef87fb16d612ab2f0c10`
- restored production: same as new; `diff -s` of the two checksum files
  printed `Files ... are identical`.

`cargo test --lib bullet_hat_knock -- --nocapture` exited 101 against old
production. Exact failure:

```text
running 6 tests

thread 'sim::bullet_hat_knock::tests::damage_gate_is_inclusive_at_fifty' (58720256) panicked at src/sim/bullet_hat_knock_tests.rs:183:5:
 50 did not knock the hat
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace

thread 'sim::bullet_hat_knock::tests::six_hatted_brushes_lose_their_hat_to_a_heavy_bullet' (58720260) panicked at src/sim/bullet_hat_knock_tests.rs:103:9:
 Grenadier kept its hat
test sim::bullet_hat_knock::tests::already_hatless_body_emits_no_second_hat_off ... ok
test sim::bullet_hat_knock::tests::shield_facing_roman_keeps_its_hat_and_scales_damage ... ok
test sim::bullet_hat_knock::tests::light_bullet_and_unhatted_brush_keep_the_hat ... ok
test sim::bullet_hat_knock::tests::heavy_bullet_preserves_damage_push_stun_and_impact_sound ... ok
test sim::bullet_hat_knock::tests::damage_gate_is_inclusive_at_fifty ... FAILED
test sim::bullet_hat_knock::tests::six_hatted_brushes_lose_their_hat_to_a_heavy_bullet ... FAILED

failures:
    sim::bullet_hat_knock::tests::damage_gate_is_inclusive_at_fifty
    sim::bullet_hat_knock::tests::six_hatted_brushes_lose_their_hat_to_a_heavy_bullet

test result: FAILED. 4 passed; 2 failed; 0 ignored; 0 measured; 1639 filtered out; finished in 0.00s
error: test failed, to rerun pass `--lib`
```

Only the two qualifying-shot tests go red; all four controls stay green.
Production was restored and the same six tests re-run green in the same turn.

## 5. PARITY wording and scripted counts

`PARITY.md` gained one section-1 paragraph, a row-4 `Ours` / `Bundle` citation
update (`:6322-6397`, `:11284-11291`, the new helper and test module), a row-4
`Delta` sentence in section 2 and a matching sentence in the row-4 bucket of
section 3. Row 4 stays `differs` / accepted divergence; no status, row, count
or bucket moves. Row 58 is untouched: the blast arm it records is unchanged.

A temporary Bun script parsed section 2 by id (`^\d+[abc]?$`) and section 3 by
bucket key before `:`; output:

```text
section2 rows: 124 {"match":81,"differs":36,"invented":6,"missing":1}
section3 rows: 37 {"accepted divergence":23,"accepted by the rule":10,"deliberate addition":4}
PARITY COUNTS OK
```

The first script attempt printed `PARITY COUNTS FAILED` because it counted the
`: feature-complete ...` suffixes as separate buckets; taking the key before
`:` gives the required counts, as in the earlier arrow-water-splash report.

## 6. Performance notes

Per qualifying hit the arm costs two float compares, one def lookup, one bool
write and one fixed-size sound event. No allocation, no per-tick pass, no sim
RNG draw. The sound ring's private LCG advances once per emitted event
(`audio/events.rs:108`), the same cost shape as the impact event that already
follows. Bullets that miss, are below 50 damage or hit an unhatted or
already-hatless body take the old path. The golden trajectory digest stayed
green; no `GOLDEN` re-record was needed.

## 7. Factual errors and slips found

1. **Brief line 3** calls rank 2 "recommended by" feasibility-13, but that
   report's `## 3. Recommendation` names rank 1 alone. Rank 2 is the
   second-ranked candidate; rank 1 already landed at `76b768f` (PR #169).
2. **Feasibility-13 line 35** says tests should assert "the last sound" for
   `HatOff`. Wrong in both bundle and port: `At` runs at `c3:6397` and the
   impact event at `c3:6400-6406`; in `projectile_step.rs` the hat call at
   `:141` precedes the impact emit at `:152-153`. The last event is
   `BulletHit` unshielded and `Ricochet` shielded. Tests assert one `HatOff`
   with magnitude 1.0 is present, and that the later impact is still last.
3. **Feasibility-13 line 34** says "a Sniper (70) or Ape (60) shot" is a live
   change. Only the Sniper bullet reaches this arm: the Ape's 60 is melee
   (`unit-stats.json` has no `projectile` block for it) and goes through
   `damage::apply`, not `projectile_step`. The 60-damage case in the tests is a
   synthetic bullet pinning the threshold, not a claim about Ape play.
4. **Doc nits, left untouched**: `unit.rs:133-136` and `sfx.rs:50-52` still
   describe `hatless` / `HatOff` as blast-only. Both are accurate but
   incomplete. `unit.rs` is 217 lines, above the brief's 200-line cap, and
   `sfx.rs` is outside the listed files, so neither was edited.
5. All other cited bundle lines, the six `look.hat` declarations, `At`'s
   semantics, the blast reuse, the `hatless` bit, `HatOff` routing, the
   branch/base facts and the scripted PARITY counts check out.
6. Slip: I attempted a `sed -n` bundle read; the shell guard blocked it, no
   file changed, and I re-read those ranges with `read`.

## 8. Changed files and line caps

| File | Lines | Cap |
|---|---|---|
| `src/sim/bullet_hat_knock.rs` (new) | 38 | 200 |
| `src/sim/bullet_hat_knock_tests.rs` (new) | 193 | 200 |
| `src/sim/defs.rs` | 199 | 200 |
| `src/sim/defs_flags.rs` | 111 | 200 |
| `src/sim/defs_table.rs` | 129 | 200 |
| `src/sim/projectile_step.rs` | 189 | 200 |
| `src/sim/mod.rs` | 182 | 200 |
| `PARITY.md` | 257 | doc, exempt |
| `docs/reports/2026-12-17-bullet-hat-knock.md` (new) | this report | doc |

`docs/briefs/2026-12-17-bullet-hat-knock.md` was read only and is not mine.
No existing report or brief was touched. Lane did not run the gate; coordinator ran `scripts/gate.sh` in the main session: `BULLET_HAT_KNOCK_GATE_EXIT=0`, `FMT_OK`; `/tmp/bd-bullet-hat-knock-gate.log`: `ok. 1628 passed; 0 failed; 17 ignored; finished in 286.22s`; `ok. 48 passed; 0 failed; finished in 61.70s`; `ok. 0 passed; 0 failed; finished in 0.00s`. Fail-on-old
scratch files live only in the session temp dir and are removed in this turn.
