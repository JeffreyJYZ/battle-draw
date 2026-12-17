# 2026-12-17 — Flame per-tick multi-hit and single halving

Implementation of `docs/briefs/2026-12-17-flame-multi-hit.md`, the rank-3 slice
of `docs/reports/2026-12-17-next-slice-feasibility-6.md`. One tree, no worktree.
Branch `fix/flame-multi-hit` at merged main `4039294` (ranks 1 and 2 already
landed as #156 and #157). No commit, push, tag, PR, GUI launch or capture.

## 0. Factual checks and errors found

1. Brief line 26 and feasibility-6 line 108 say "extend `alight_tests.rs`".
   No such file exists. The module is `src/sim/projectile_flame_alight_tests.rs`,
   hooked from `projectile_flame.rs:119-121` by `#[path]`. This lane put the new
   proofs in a new `src/sim/projectile_flame_multi_hit_tests.rs` instead, so no
   existing test was edited and the wrong filename introduced no edit.
2. Feasibility-6 line 4 pins HEAD `676f227`; the brief pins merged main
   `4039294`. Not an error: `git log -8` shows #156 (reach) and #157 (wander)
   between them, so the report's pre-slice citations are provenance only. Its
   rank-3 production and test citations still match `4039294` exactly
   (`projectile_flame.rs:71-110`, `projectile_hit.rs:57-94`).
3. Feasibility-6 lines 99-100 and brief line 7 were verified against the bundle
   before editing (`c3:3618-3661`, quoted below). The nested scan really does
   call `B.h`/`B.j`/`B.p` on every in-reach body with the unmodified
   `p.damage[e]` and halves once at `:3661`. No error in either claim.
4. Feasibility-6 line 110's "red because the far body is untouched" is correct
   for the multi-hit proof. Its "per-tick RNG and sound counts change" is also
   correct, but note that the third new test (later-tick half damage) passes on
   old; only the two multi-hit tests are red on old.

## 1. Bundle loop verified (`docs/research/assets/c3e6031.pretty.js`)

- `:3579`: `v = t.walls.raycast(r, c, d, f)`; the port still uses the endpoint
  `wall_at` (`projectile_flame.rs:64-67`), an admitted separate gap, untouched.
- `:3612`: `j = clamp(1 - life/maxLife) * scale`. `:3613`: `T = w.h + j + 5`
  bounds only the grid-cell window at `:3619-3626`; hit reach has no `+5`.
- `:3633-3643`: for each cell/faction/body, skip when `k[n] <= 0` or
  `flammability <= 0`, project onto the sweep, skip when `w >= v`, and test
  `x*x + S*S < (y[n] + j)^2`, i.e. `radius + j`.
- `:3644`: `B.h(t, n, p.damage[e], N)` uses `p.damage[e]` unchanged for every
  body. Under `p.alight[e]` (always 1 for a port flame, `c3:1986`), `:3645`
  calls `B.j(t, n, 1.6 * W.a, 2.5)` and `:3647-3655` pushes `0.35 * p.damage[e]`
  with stun `0` only while `u.hp[n] > 0`. The non-alight `:3656` arm is
  unreachable.
- `:3657`: `I = !0` inside the body loop. `:3661`:
  `I && (p.damage[e] = p.alight[e] ? 0.5 * p.damage[e] : 0)` — one halving
  after the whole loop, never inside it.

Ordering residual: the bundle iterates grid cells; the port iterates `w.units`
and sorts in-reach bodies by projection fraction (tie by unit index). Draw count
per body matches one chance plus one `fire::kindle` jitter, but a fixed seed can
assign those draws to a different body order. This is recorded, not claimed as
byte-exact.

## 2. Production change

- `src/sim/projectile_hit.rs`: `first_flammable_hit` (nearest-only) became
  `flammable_hits`, returning `Vec<(usize, Vec2)>` of every in-reach flammable
  body, sorted by `t` ascending then unit index. Same reach, team, airborne and
  flammability gates as before, so no hit-radius or ignition behaviour moved.
- `src/sim/projectile_flame.rs`: `step` now loops over that vector. Each body
  takes `damage::apply_cause` at `p.damage` (the pre-loop snapshot), then one
  kindle roll, one `fire::kindle`, the `hp > 0` gated unscaled push, one hit
  count and one impact sound. After the loop, `w.projectiles[i].damage *= 0.5`
  runs once if any hit occurred. Header and inline citations were corrected to
  say "every in-reach hit" and "halves once per tick after all hits".
- Kept intact: the `c3:3661` halving law, the implicit projectile `alight` gate,
  the `u.hp[n] > 0` guard, the unscaled `0.35 * damage` push with stun 0, the
  `radius + j` reach, the `2.5 * flammability` / `1.6 * W.a` kindle args and the
  non-prop `wander = facing` first-ignition rule in `fire.rs`. The full
  `alight` field and arrow kindled arm remain deferred.

## 3. Fail-on-old proof

Old production (HEAD `4039294`) hashes before the swap:
`c8295931cb3c426e9b45e4fb20012f3ca5607253dab18985d58f79e8fc5538e8`
(`projectile_flame.rs`), `75e8be0e4a41bb370f6fd52c612f161f8711fcee5a643baf42f0ba1e373afc00`
(`projectile_hit.rs`).

Fixed production was saved and hashed, then both files were swapped to their
HEAD versions with only the four-line new test hook appended to the flame file,
so the new tests compiled against old logic. `cargo test multi_hit_tests >
/tmp/bd-flame-fail-on-old.log 2>&1; echo TEST_EXIT=$?` gave `TEST_EXIT=101`:

```text
test sim::projectile_flame::multi_hit_tests::multi_hit_keeps_one_kindle_draw_pair_per_body_in_order ... FAILED
test sim::projectile_flame::multi_hit_tests::every_in_reach_body_takes_full_damage_in_one_tick ... FAILED
... panicked at src/sim/projectile_flame_multi_hit_tests.rs:135:5:
far body jitter out of draw order
... panicked at src/sim/projectile_flame_multi_hit_tests.rs:77:5:
far body lost 0, expected full 2
test result: FAILED. 1 passed; 2 failed; 0 ignored; 0 measured; 1592 filtered out; finished in 0.00s
```

Then both files were restored from the saved fixed copies. Saved fixed hashes,
checked byte-identically after restore:

```text
81595d060ef2a3463f0cb500fb9431ff99eeae686270d366f69ea7c98f4b3c45  projectile_flame.rs
aec3f78577a787013ae76f6977a16ef4dc32bb837270d80b93f37508b9e0f609  projectile_hit.rs
```

`shasum -c /tmp/bd-flame-fixed-hashes.txt` printed `OK` for both saved copies,
and the in-tree hashes printed after restore are the same two values. No old
logic was left in the tree.

## 4. Pin and test results

`cargo fmt` exit 0; `cargo fmt --check` exit 0 (fmt made no further change to
either production file, hashes above unchanged).

`cargo test multi_hit_tests > /tmp/bd-flame-fixed-targeted.log 2>&1` exit 0:

```text
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 1592 filtered out
```

`cargo test projectile_flame > /tmp/bd-flame-all-targeted.log 2>&1` exit 0:

```text
test result: ok. 15 passed; 0 failed; 0 ignored; 0 measured; 1580 filtered out
```

All four pre-existing flame modules (alight, kindle, push, reach) stay green
with no assertion relaxed. The drawing/seed golden digest has no Flamethrower,
so it is unaffected by this change.

## 5. PARITY wording and scripted counts

`PARITY.md` row 4 was updated in both section 2 (behaviour row) and section 3
(bucket row) with a dated sentence recording the landed per-tick loop, the
`c3:3618-3659` / `c3:3661` lines and the new test file. No status, count, bucket
or "Open" entry moved; the deferred-arm list is unchanged.

Script-check after the edits:

```text
rg -c '^\| [0-9]+[a-z]? \| .* \| (match|differs|missing|invented) \|' PARITY.md
124
status counts: match 81, differs 36, missing 1, invented 6
bucket counts (awk, text before any ':'): accepted divergence 23,
accepted by the rule 10, deliberate addition 4, total 37
```

This matches the required 124 rows, 81/36/1/6 and buckets 23/10/4 = 37 with
Open: none.

## 6. Performance notes

One `Vec` allocation and a stable sort per flame tick that has in-reach bodies;
the set is bounded by live unit count and the flame is removed soon after
`c3:3667-3669`. Each extra body in one tick adds the bundle-required work that
used to be deferred to a later tick: one damage application, one push, one hit
counter, one sound and two RNG draws. No new state field, asset or RNG source
is introduced, and the new test module is `#[cfg(test)]`-only, so it compiles
out of the release build.

## 7. Gate block

Unpiped `scripts/gate.sh > /tmp/bd-flame-multi-hit-gate.log 2>&1` ran in the
background and finished with `GATE_EXIT=0`. It ran `cargo fmt --check`,
`cargo clippy`, `cargo test` and `cargo build --release`; all passed. The three
`test result:` lines from the log:

```text
test result: ok. 1578 passed; 0 failed; 17 ignored; 0 measured; 0 filtered out; finished in 146.14s
test result: ok. 48 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 37.28s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

No hang and no failure to diagnose. The earlier targeted runs are unchanged:
`3/3` new tests and `15/15` `projectile_flame` tests green.

## 8. Changed files

- `src/sim/projectile_flame.rs` (146 lines)
- `src/sim/projectile_hit.rs` (127 lines)
- `src/sim/projectile_flame_multi_hit_tests.rs` (148 lines, new)
- `PARITY.md` (row 4 wording only)
- `docs/reports/2026-12-17-flame-multi-hit.md` (new)

No existing report, brief, asset, unrelated source file or test was touched.
