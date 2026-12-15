# 2026-12-15 — does the pond shock actually fire, and at the bundle's size?

## Why

`PARITY.md` row 86 records the pond electric shock as an accepted divergence: the bundle's only WaterShock producer
is the Mage's chain lightning (`c3:19497-19561`), sized from the pond's 8 px cells as
`min(40, max(6, round(cells/24)))`; this port has no chain spell, so the emitter sits "where its electrical attack
does meet water, a plasma bolt over wet water using the same formula over `WaterField::cells()`". That is a claim
about code paths — and a claim that the substitute path actually runs is exactly the kind that turns out false
(the slime pulse and the Giant club both lived behind similar sentences).

## What to establish

1. **The bundle's producer.** Read `c3:19497-19561`: what calls the shock, the cell-size formula, the radius/energy
   the cell count produces, any cooldown, and whether any sound or visual is tied to it.
2. **Our substitute path.** Trace the plasma bolt in `sim/explosion.rs`, `audio/catalog.rs`, `audio/route/shock.rs`:
   what triggers the electrical attack, what "wet water" means in our `WaterField` (`sim/water*`), and whether a
   plasma bolt bursting over water really calls the shock route with `min(40, max(6, round(cells/24)))`.
3. **Reachability.** Is there a brush/attack in this port that actually produces a plasma bolt? Name it and the
   condition under which it bursts over water; if nothing can produce one, say so — that would make the whole
   divergence a dead path.
4. **The formula and the sound.** Check the cell count comes from the pond's own cells (not a constant), the
   min/max round bounds match, and the sound fires on the same condition the bundle ties it to, if any.
5. **Verdict.** Either the path is reachable and matches the formula (record that, with the test or the line that
   proves it is exercised), or a concrete defect: dead path, wrong count, wrong bounds, missing sound — with the fix.

## Rules

- **Read-only.** One report; no source edits, no new captures, **no `cargo` and no build** — two PRs are in CI.
  Existing captures may be read.
- Do not edit `PARITY.md`; propose row 86's text in the report.
- `rg` not `grep`, `fd` not `find`, `read` not `sed -n`, no python3. Never wait on a background shell with `sleep`.
  No commits, no pushes.

## Report

`docs/reports/2026-12-15-pond-shock-audit.md`: the bundle's producer and formula with lines, our path traced end to
end, reachability with the brush that fires it, whether a test covers it, and the verdict.
