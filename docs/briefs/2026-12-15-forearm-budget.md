# 2026-12-15 — can Roman and Ninja carry the forearm inside the layer and op budgets?

## Why

`PARITY.md` row 120 records the forearm as a deliberate addition on six of eight armed beans, with **Roman and
Ninja as named exceptions** because both already sit at `MAX_LAYERS` 15 / `MAX_OPS` 23. The arm-layer report
(`docs/reports/2026-12-14-arm-layer.md`) rejected one route — merging `skeleton.rim` into the body — because that
rim is the cage's internal band, not a silhouette. The exception is honest, but it is still a visible inconsistency:
two armed brushes lack an arm the other six have.

The question this lane answers is whether the budget can be met by a route nobody has tried yet — **without changing
what the brush looks like**.

## What to determine

1. **The budget and where it comes from.** Find `MAX_LAYERS` / `MAX_OPS` and read why they are 15 / 23 (renderer
   limit? bundle's own cap?). State whether a cap at all is a hard constraint or a chosen one.
2. **Roman's and Ninja's exact counts.** For each: number of layers, number of ops per layer, which layers carry
   which tags. The forearm needs **one layer and how many ops** — count it from one of the six brushes that have it.
3. **Candidate savings, with no visual change.** Look for any op or layer that is redundant or can share without a
   pixel changing: two ops in one layer with the same ink/tint that can be one; an op fully covered by another; a
   layer identical in colour and ink to its neighbour that could merge; a default-valued op that draws nothing.
   For each candidate say exactly what it removes and why the painting is unchanged.
4. **Verdict.** Either a specific saving that frees one layer and the ops the forearm needs, or a proof that no
   such saving exists at the current geometry — in which case the exception stands and the report says why, in
   numbers.

## Rules

- **Read-only.** One report; no source edits, **no `bun tools/geom/gen.ts`** (it writes the JSON), no captures, **no
  `cargo` and no build** — CI is running on a PR and a gate may start beside you.
- Do not edit `PARITY.md`; propose row 120's text if the verdict is "stands".
- `rg` not `grep`, `fd` not `find`, `read` not `sed -n`, no python3. Never wait on a background shell with `sleep`.
  No commits, no pushes.

## Report

`docs/reports/2026-12-15-forearm-budget.md`: the caps and their source, both brushes' counts against the arm's
requirement, each candidate saving with its reason, and the verdict.
