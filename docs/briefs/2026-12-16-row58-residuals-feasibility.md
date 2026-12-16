# 2026-12-16 — feasibility of the remaining row 58 arms: barrel triggers, peel slip, flying-hat pool

## Why

After the Barrel/Mine blast routing and the Mine arm fuse/chain-arm fix, row 58's accepted divergence
lists exactly three remaining arms in its bucket line:

- **Barrel triggers** (`c3:18163-18191`, `:18210`, `:18224-18234`, `:18235-18247`, `:18249-18254`):
  the bundle's Barrel has HP 45 / momentum >=420 ground or >=150 air-stun with a 2.1-4.9 s fuse,
  shot damage with 4.5/9 s fuse, or burn; ours fires on any live non-airborne body within 8 px,
  instantly (`blasts.rs:22-38` and `apply_barrel_shot`).
- **Peel slip from blasts** (`c3:11182`): `peels.count>0 && ...` inside `Q`; ours has Banana terrain
  with `afloat` and slip handling but no blast-triggered slip.
- **Physical flying-hat pool** (`c3:11299-11311`): `hats` entity pool spawned by `At`/hat chance;
  ours carries `Unit.hatless` and the sound, not the flying hat entity.

## What to establish (read-only)

For each arm read the exact bundle lines and our matching code/state, then state:

1. Exact bundle behaviour/constants/state/timing/RNG order/render meaning, with `c3` lines.
2. Existing port state and every consumer that would change; what small new state would be needed
   (e.g. World side table keyed by barrel centre like `mine_fuses`, an effect pop pool for hats) and
   whether it is bounded or large/cross-cutting.
3. Reachability and behavioural/visual size with numbers.
4. Verdict per arm: **bounded — implement next** with file:line sketch and failing-test description, or
   **large/deferred** with missing state named, or **inert/no counterpart**.
5. If any point still needs a PARITY text adjustment, propose it (row 58 stays differs/accepted
   divergence; no new row).

## Rules

- Read-only. One report; no source edits, no captures, no `cargo`, no build, no commits/pushes.
- `rg` not `grep`, `fd` not `find`, `read` not `sed -n`, no python3. Never wait on a background shell
  with `sleep`.

## Report

`docs/reports/2026-12-16-row58-residuals-feasibility.md`: per arm bundle/ours lines, state delta,
consumer list, reach/size numbers, boundedness verdict with bounded fix sketch/test or missing state.
