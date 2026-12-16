# 2026-12-16 — feasibility of the remaining deferred arms (hat, meat ramp, arrow/blind/oil)

## Why

After the recent waves the remaining `differs` rows are mostly deliberate/rule-accepted choices, but
three accepted divergences were deferred only because a state was said to be missing:

- **Row 58, hat knock-off**: blast `hatChance 0.6` knocks a hat off on a toss or corpse hit
  (`c3:11160-11163`); the port carries `Blast::hat_chance` as descriptor only because there is no
  per-unit hat state (renderer derives headgear from the brush).
- **Row 44, live meat ramp**: the bundle scales the corpse fade by `(0.3+0.7*H)` where `H` is
  remaining meat and `meat` decrements as ants feed (`c3:27634-27636`, `:13959`); the port banks a
  whole corpse in one step so `H` is 1 or 0 live.
- **Row 4, arrow/blind/oil/flame deferred arms**: arrow perch redirect (`c3:3857-3860`), `eyeShot`
  blind status (`:3887-3894`), stuck-arrow decal (`:3911`), oil ignition (`:3913`), flame cell
  padding and the `alight` projectile flag (`:3612`, `:3642`, `:3661`, `:12708`).

## What to establish (read-only)

For each arm, read the bundle lines and our matching code, then state:

1. The exact bundle behaviour and state fields (names, update timing, consumers, RNG order, reach).
2. What state exists in this port, what would have to be added (unit fields, world fields, renderer
   headgear path, sim corpse/food path, status/blind handling, oil field), and every consumer that
   would read it.
3. Boundedness: which arms are implementable now with small state and a fail-on-old test, which
   need a one-line state/embedding change, and which are large (new system/cross-cutting). Give an
   implementation sketch and exact file:line touch points for the bounded ones.
4. Reachability and behavioural size for any arm that is reachable in play (hat chance per blast,
   H during feeding, blind duration/effect, perch redirect frequency, oil ignition), with numbers.
5. Verdict per arm: **bounded — implement next** (with proposed test) vs **large/deferred** (with
   the missing state named) vs **inert/no counterpart**. Do not edit code.

## Rules

- Read-only. One report; no source edits, no captures, no `cargo`, no build, no commits/pushes.
- `rg` not `grep`, `fd` not `find`, `read` not `sed -n`, no python3. Never wait on a background
  shell with `sleep`.

## Report

`docs/reports/2026-12-16-deferred-arms-feasibility.md`: per arm bundle/ours lines, state delta,
boundedness verdict, implementation sketch/test for bounded arms, size numbers.
