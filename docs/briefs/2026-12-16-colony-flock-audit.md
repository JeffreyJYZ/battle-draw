# 2026-12-16 — rows 11-21: are the flock, water and colony numbers the bundle's?

## Why

Rows 9 (fear) and 10 (AI) each carried a confident "ported" sentence with line citations; reading them
against the bundle confirmed row 9 except its named deltas, and found six unrecorded differences in row 10
that changed sight, reaction, reach and standoff. Rows 11-21 are the next block of behaviour rows whose
claim is "same-cohort, per-state weights" / "watts, food, hatch, hill" and whose citations have not been
read line by line this session. A wrong steering weight, food share or hatchery rate changes colony and
water behaviour no still can show.

## Scope: PARITY rows 11 through 21

Read each row's entry in `PARITY.md` (main table and the section-3 bucket table), then read the cited bundle
sections and our cited files, and compare per constant and per rule:

- 11 Flock steering
- 12 Per-unit water pace
- 13 Per-unit water armour
- 14 Colony hatch/food/caps
- 15 Colony only at a drawn hill
- 16 Hill as a real prop unit
- 17 Hill death releases colony
- 18 Corpse feeding banks `3*mass`
- 19 Corpse feeding side effects
- 20 Alarm pour window
- 21 Alarm foe record and defence

For each row: quote the bundle constants/rules with file:line, quote ours with file:line, then judge each
item as **match**, **the documented divergence** (if the row names one), or **unrecorded mismatch**. For
every unrecorded mismatch give both values, the branch that reads it on the normal path (reachability), and
the behavioural size (what changes in game terms, with numbers). Do not fix code in this lane.

## Rules

- **Read-only.** One report; no source edits, no captures, no `cargo`, no build.
- Do not edit `PARITY.md`; put proposed replacement row text (only for rows with an unrecorded mismatch, or
  a sharpened confirmation) in the report.
- `rg` not `grep`, `fd` not `find`, `read` not `sed -n`, no python3. Never wait on a background shell with
  `sleep`. No commits, no pushes.

## Report

`docs/reports/2026-12-16-colony-flock-audit.md`: per row, bundle constants with lines, ours, per-item
comparison, reachability, behavioural size of any mismatch, and a verdict (clean or exact fix constants with
the assertion that would fail on today's value).
