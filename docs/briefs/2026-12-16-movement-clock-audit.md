# 2026-12-16 — rows 23-30: are the toss, clock, movement and team-mode numbers the bundle's?

## Why

Rows 9 and 10 and rows 11-21 each carried short "match" sentences with line citations; reading them against
the bundle found mismatches in rows 10, 11, 13, 20 and 21 (being fixed now) while confirming the rest. Rows
23-30 are the next block of short behaviour claims — evade hop, height/toss/gravity, airborne exclusion,
holding gate, 60 Hz clock, movement accel/decel/turn/mass, midline split and modes — none read line by line
this session. A wrong gravity, accel, turn rate or clock cap changes movement and fights that no still shows.

## Scope: PARITY rows 23 through 30

Read each row's entry in `PARITY.md`, then its cited bundle ranges and our cited files, and compare per
constant and per rule:

- 23 Necromancer evade hop
- 24 Height axis, toss, gravity, damage
- 25 Airborne excluded from ground hits
- 26 Holding gate + red Start pill
- 27 60 Hz clock, dt cap, catch-up
- 28 Movement accel/decel/turn/mass
- 29 Team split at midline
- 30 Normal and team modes

For each row quote the bundle constants/rules with file:line, quote ours with file:line, and judge each item
**match**, **the documented divergence** (if the row names one), or **unrecorded mismatch**. For every
unrecorded mismatch give both values, the normal-path branch that reads it (reachability), and behavioural
size in game terms. Also flag any claim in the row that is not actually true of our code (stale sentence).

## Rules

- **Read-only.** One report; no source edits, no captures, no `cargo`, no build, no commits/pushes.
- Do not edit `PARITY.md`; put proposed replacement row text (for rows with a mismatch or stale claim) and
  the test assertion that would fail on today's value in the report.
- `rg` not `grep`, `fd` not `find`, `read` not `sed -n`, no python3. Never wait on a background shell with
  `sleep`.

## Report

`docs/reports/2026-12-16-movement-clock-audit.md`: per row bundle constants with lines, ours, per-item
comparison, reachability, behavioural size of any mismatch, verdict and proposed text.
