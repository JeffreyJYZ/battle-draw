# 2026-12-15 — the fear field: are the half-lives, weights and sources the bundle's?

## Why

`PARITY.md` row 9 records the fear field and noise layer as an accepted divergence on three named points — amplitude
scaled `0.3` (kept by the user), floor `1e-3` not `1e-4`, 27 faction layers collapsed to two teams — and says "field,
half-lives, splat sources and weights ported" (`sim/fear.rs:27-174`, `step.rs:70-85` against `c3:6092-6114`,
`:13039-13125`). That sentence about our code plus citations has never been read against the bundle the way the
shadow, preview, raise, Giant-club, Dragon and sound rows were — and a wrong half-life or splat weight changes how
armies react under fire, which no still can show.

## What to establish

1. **The bundle's fear field.** Read `c3:6092-6114` and `:13039-13125`: the decay per tick/time, the half-life(s), the
   splat sources, the weight each source contributes, the floor, the amplitude, the layer/faction indexing. Quote
   constants with lines.
2. **Ours.** Read `sim/fear.rs` and the step integration in `step.rs`: the same list.
3. **The comparison.** Per item — decay, half-life, each splat source and weight, floor, amplitude, layering — say
   match, the named accepted divergence (0.3 amplitude, floor, 2 teams), or an unrecorded mismatch. For any
   unrecorded mismatch give both numbers and the behavioural size (how much fear differs after a burst vs a steady
   fight, or how a unit's flee threshold moves).
4. **Reachability.** Confirm the field is actually consumed: which AI decision reads fear and in what range, so a
   mismatch would show in movement/routing.
5. **Verdict.** Either the exact constant(s) to fix with a test that fails on the old value, or confirmation that
   everything except the three recorded items matches.

## Rules

- **Read-only.** One report; no source edits, no new captures, **no `cargo` and no build**.
- Do not edit `PARITY.md`; propose row 9's text in the report.
- `rg` not `grep`, `fd` not `find`, `read` not `sed -n`, no python3. Never wait on a background shell with `sleep`.
  No commits, no pushes.

## Report

`docs/reports/2026-12-15-fear-audit.md`: the bundle's constants with lines, ours, the per-item comparison, the
behavioural size of any mismatch, and the verdict.
