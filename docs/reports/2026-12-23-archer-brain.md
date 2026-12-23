# Archer brain: volley coordination, draw timer, aim smoothing and shot

Ported the Archer's own brain on `fix/archer-brain`, one tree, no worktree. Every
bundle line below was re-read this session in `docs/research/assets/c3e6031.pretty.js`;
the audit report and the brief were checked against it, not trusted.

## Bundle facts (verified lines)

Archer def `:22265-22417`, module 625 (`:22240`): `init` `:22305-22307`,
`brain` `:22308-22416`, aim helper `O` `:22418-22427`. Module locals
`:22260-22263`: `k = 0.6`, `A = 0.45`, `S = 1/520`, `M = new Float32Array(2)`.

- **Range gate** `:22324-22328`: `m.d(t,i,c,340 + v*k)` with
  `v = max(0, -(vx[e]*dx + vy[e]*dy) / c)` and `c = hypot(dx,dy) || 0.001`.
  `m.d` is module 492 `H` (`:12958-12962`): while `state[i] === Engage`,
  `n = n*1.1 + 6`, then `c <= n`.
- **Not in range** `:22329-22343`: `timer = 0`; `v > 20` writes `Alert` and
  `face = atan2(dy,dx)`, else `m.a` = module 492 `G` (`:12969-12973`): write
  `Advance`, run module 440 `c` (nav direction toward the target at
  `walkSpeed`), face only when `1 === los || 0 === walls.count`.
- **In range** `:22344-22356`: `w = state === Engage`, write `Engage`,
  `O(t,i,e,c)` lead and clamp `340*1.15`, smoothing `min(1,dt/0.3)` only when
  `w`, else assign; `face = atan2(aimY - y, aimX - x)`; then `m.c`
  (`:22355`, module 492 `z`, `:12976-12995`) and `y.b` (`:22356`, module 495
  `A`, `:13134-13156`).
- **Draw and shot** `:22357-22402`: if `timer > 0`, return, and when
  `time >= timer` run the launch closure; else `cooldown > 0` returns.
- **Volley** `:22404-22415`: `j = ((0.618034*i) % 1) * 0.2`; grouped with
  `size > 1` joins `volleyAt` when `volleyAt - time >= 0.35`, or starts a new
  one (`volleyAt = time + k`, `volleyReady = volleyAt + 1.7`) when
  `time >= volleyReady`; solo is `time + k*range(0.9,1.15)`; a positive timer
  emits `BowDraw` (`:22414-22415`).
- **Launch closure** `:22361-22402`: `o = hypot(aim - pos) || 1`;
  `r = 1 - morale + 1 + speed/walkSpeed`; `c = (0.05*o + 5) * r`;
  `h/f = aim + tri()*c`; muzzle `pos + unit(aim-pos) * radius * 1.3` (no height);
  `w = hypot(h-v, f-y)`; `k = A + w*S`; spawn `(v,y,(h-v)/k,(f-y)/k,k,
  45 + 6*signed(), faction, owner, gen, Arrow)`; `apex = 0.35*w`;
  `alight = kindled`; `Bow` sound; `attack = 1`; `cooldown = 1.7*0.85`;
  `stats.shots++`. No ammo, reload, aim tolerance or `Lt` noise splat.
- **Cohort clocks** `:2836-2837` (`create`): `volleyAt[g] = -Infinity`,
  `volleyReady[g] = 0`; the only other reads are `:22407-22412`, so no layout
  or reset pass touches them.
- **Spawn init order** `:6922-6940`: per body radius, bravery, `reactTime`,
  `speedMul`, morale, join, then `init`. Production draws bravery and
  `reactTime` per body and has no `speedMul`.

## Brief and report errors found

1. **`y.a(t,i,dt,walkSpeed,4)` is wrong.** The call is `h.a(t,i,E.walkSpeed,4)`
   (`:22321`): module 440's `m` (`:11849-11879`), four arguments, no `dt`. The
   brief also says "use exact module 510 helper": module 510 is the
   idle-wander helper used by other brushes' false branches, not this one.
2. **`k` is not shared.** The brief defines `k = A + w*S` (flight time) and then
   uses it for the volley (`volleyAt = time + k`) and solo jitter. That `k` is
   local to the launch closure (`:22379`); the range gate (`:22328`) and the
   volley (`:22410`, `:22413`) read module 625's `k = 0.6` (`:22260`). The port
   keeps them separate: `DRAW_BASE = 0.6` vs the shot's `A + w*S`.
3. **The brief omits the `/c` in the closing speed** (`:22327`); without it the
   dot product alone is not a speed.
4. **"dispatch ... like Grenadier" conflates two integration points.** The
   Grenadier hook is the attack phase; the Archer's brain is the whole brain and
   is dispatched at the brain point (`step.rs`), the same place as the Cheetah.
5. The audit report's Archer range, missing list and `O` range are accurate;
   its "`groups.volleyAt`/`volleyReady`" naming is the cohort array, which is
   where the port puts them.

## Implementation

New `src/sim/archer.rs` (brain, constants, `Archer` state), `archer_move.rs`
(no-target `h.a`/Idle, `m.a`, Flee, Alert), `archer_helpers.rs` (`m.c`, `y.b` and
the cohort-odds fallback), `archer_shot.rs` (`O`, launch, draw/volley).

- `Archer { aim: Vec2, draw: f32 }` on `Unit` (`unit.rs`, `unit_mk.rs`,
  `spawn_unit.rs`). `draw` is the bundle's `u.timer[i]` for the bow and `aim` its
  `aimX`/`aimY`; both live here rather than on `Unit::timer`/`Unit::aim`, because
  `blind_reaim` and the state machine write `timer`, and a colony or Dragon owns
  `aim`.
- `Cohort::volley_at`/`volley_ready` (`world.rs`), seeded in `join_cohort` at
  group creation, `-Infinity`/`0`.
- `step.rs` dispatches `archer::brain` after the reaction gate, before the
  generic state write; the stun block calls `archer::stunned` to clear the draw.
- `attack.rs` no longer runs the shared shot for an Archer, and `ai::face_enemy`
  skips it so no generic heading write can overwrite the brain's.
- `battle_setup.rs` appends the `init` draw (`0.5 * rng.next()`) for Archers
  after the existing bravery/`reactTime` loop, so no other brush's draws move.
- `Sfx::BowDraw` added (`audio/sfx.rs`, `catalog.rs` maps it to the existing
  `Event::BowDraw`, which already routes to the Arrow preset). The audio
  coverage test now lists it as reachable and keeps `ChestBeat`/`Descend` inert.

Every new file is 168, 142, 111, 63, 53, 137, 148 and 30 lines; the pre-existing
over-cap files got minimal edits.

## Recorded divergences

- **No nav grid** for `m.a`'s module 440 `c`: the port walks straight at the
  target and sets no `pathing`, the same record as the Roman `y` port.
- **No turn-rate model**: `facing` is the heading, so the bundle's desired
  `face` is written directly, as every other production brain does.
- **Cooldown ticks in `integrate` at the end of the brain**, not at `:6165`
  before it. Across ticks the two are identical (the next check sees the same
  value); only the value immediately after a shot differs by one `dt`.
- **Init is an appended pass**, not interleaved per body, because the port has
  no `speedMul`; this keeps every other brush's spawn draws byte-identical.
- **`markEngaged`/charge bookkeeping** is skipped for an Archer because the
  brain returns at the brain point, as it already is for the Cheetah.

## Tests and checks

`cargo test --lib archer` (raw):

```
running 26 tests
... all 26 ok ...
test result: ok. 26 passed; 0 failed; 0 ignored; 0 measured; 2109 filtered out
```

Whole library, `cargo test --lib`:

```
test result: ok. 2118 passed; 0 failed; 17 ignored; 0 measured; 0 filtered out; finished in 51.90s
```

`cargo fmt --check` prints nothing (exit 0) and `cargo clippy --all-targets`
prints `Finished` with no warning.

New tests: range gate/Alert/move, Engage aim, lead clamp, smoothing only from a
prior Engage, exact launch with the `tri,tri,signed` draw order, muzzle, damage,
apex, life, cooldown, attack pose, shot count, no ammo, no noise, `Bow`/alight,
draw timing, solo jitter, grouped `j` join, 1.7 cadence, cohort init and the
appended spawn init. Controls: the Soldier/Flamethrower/Sniper/Mage muzzle
set, the archer audio preset, and the shared-shot guard.

## fail-on-old

Each mutation was applied alone, tested in the foreground, then restored from a
byte copy; the sha256 before and after matched every time. A first attempt at
the Flee mutation used a multiline `sd` literal that silently no-opped (its test
stayed green); it was redone with the edit tool and the real run is the row
below.

| File | sha256 (before and after) | Mutation | Exact red result |
|---|---|---|---|
| `archer_shot.rs` | `532a293c56835703414114db53a44285f6c2ab346c6a23ac7f1100a2c399e411` | `j = ...det_fmod(1.0) * 0.2` -> `0.0` | `unit b draw: 0.5 vs 0.6236068` |
| `archer.rs` | `8defeee2876296dc4d7f4807261393d8883e1eb3681f3dfca96c2bbfef0962f1` | `if engaged_before` -> `if false` | `aim x 320 want 301.1111` |
| `archer.rs` | `8defeee2876296dc4d7f4807261393d8883e1eb3681f3dfca96c2bbfef0962f1` | `AIM_CLAMP = RANGE*1.15` -> `RANGE*5.0` | `aim x 842.3077` |
| `archer_shot.rs` | `532a293c56835703414114db53a44285f6c2ab346c6a23ac7f1100a2c399e411` | `m = radius` -> `0.0` | `muzzle x: 100 vs 111.219` |
| `archer_shot.rs` | `532a293c56835703414114db53a44285f6c2ab346c6a23ac7f1100a2c399e411` | `scatter = ...` -> `0.0` | `vel x: 232.19142 vs 229.9305` |
| `archer.rs` | `8defeee2876296dc4d7f4807261393d8883e1eb3681f3dfca96c2bbfef0962f1` | `if c > reach` -> `if false` | `closing target not Alert: left 2 right 3` |
| `archer_move.rs` | `e4634c15a0049aa1284184cb5339c2bde47f121b7583e0af901489074b7364d6` | no-target `draw = 0` -> `1` | `left: 1.0 right: 0.0` |
| `battle_setup.rs` | `d47dc63a5083d504bbc24f34e002657d7e4d23bcf2cadb56211ae4c7001954de` | `cooldown = 0.5*next` -> `0.0` | `unit 0 init: left 0 right 1048640024` |
| `world.rs` | `39fba8ac4e0cbde93d80b0e1f1afa95596afd20703dbd2e1a7a50732a811cbbc` | cohort `volley_at = -inf` -> `0` | `left: 0.0 right: -inf` |
| `archer.rs` | `8defeee2876296dc4d7f4807261393d8883e1eb3681f3dfca96c2bbfef0962f1` | Flee draw clear removed | `left: 5.0 right: 0.0` |
| `archer.rs` | `8defeee2876296dc4d7f4807261393d8883e1eb3681f3dfca96c2bbfef0962f1` | `stunned` body emptied | `left: 5.0 right: 0.0` |
| `attack.rs` | `5f1a99721e1ac1cdce24244883d1430f0123f4b1395e392f73ddedb0430bc03a` | Archer guard removed | `the shared shot fired for Archer` |

## Golden

Re-recorded with dated attribution (the drawing contains Archers):
`e844a4a87d904471`, 40 units, 1200 ticks, `done=false`, `winner=None`. The
note in `determinism_tests.rs` names the brain port and the appended init draw;
no assertion was relaxed.

## PARITY

Row 80's text now records `bow-draw` as reachable through `Sfx::BowDraw` from
the Archer's draw timer (it was listed inert), and the brush-brain record bullet
gains the Archer brain paragraph. Status stays `differs` (accepted divergence);
no row, count or bucket moves.
