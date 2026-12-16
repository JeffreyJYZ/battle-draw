# 2026-12-16 — rows 1-8: are the brush stats, projectiles, shield, plague, morale and ratio the bundle's?

## Why

Rows 9, 10, 11-21 and 23-30 each carried a short "match" sentence with line citations; reading them
against the bundle found unrecorded mismatches in rows 10, 11, 13, 20, 21, 26, 28, 29 and 30 while
confirming the rest. Rows 1-8 are the next block of compact numeric claims — the 29-brush catalogue, per-unit
base stats, projectile defs, hit resolution and causes, shield arc, plague, morale formula and cohort
casualty ratio — whose citations have not been read line by line this session. A wrong damage multiplier,
shield test or morale term changes every fight that no still shows.

## Scope: PARITY rows 1 through 8

Read each row's entry in `PARITY.md`, then its cited bundle ranges and our cited files, and compare per
constant and per rule:

- 1 29-brush catalogue (8/8/6/7)
- 2 Per-unit base stats
- 3 Per-def projectile block
- 4 Projectile hit resolution and causes
- 5 Shield arc block
- 6 Plague carrier, 4 s onset, 0.7 mult
- 7 Morale formula, break/rally
- 8 Cohort casualty ratio

For each row quote the bundle constants/rules with file:line, quote ours with file:line, and judge each
item **match**, **documented divergence** (if the row names one), or **unrecorded mismatch**. For every
unrecorded mismatch give both values, the normal-path branch that reads it (reachability), and behavioural
size in game terms. Flag stale citations or claims that are not true of our code too.

## Rules

- **Read-only.** One report; no source edits, no captures, no `cargo`, no build, no commits/pushes.
- Do not edit `PARITY.md`; put proposed replacement row text (for mismatches or stale claims) and the test
  assertion that would fail on today's value in the report.
- `rg` not `grep`, `fd` not `find`, `read` not `sed -n`, no python3. Never wait on a background shell with
  `sleep`.

## Report

`docs/reports/2026-12-16-core-stats-audit.md`: per row bundle constants with lines, ours, per-item
comparison, reachability, behavioural size of any mismatch, verdict and proposed text.
