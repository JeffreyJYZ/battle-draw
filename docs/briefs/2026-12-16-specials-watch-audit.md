# 2026-12-16 — rows 58–63: specials, win grace and outcome bands against the bundle

## Why

Rows 1–30 audited this session hidden mismatches behind short "match" sentences; the core-stats fix is
running. Rows 58–63 are the special-mechanic and win-condition claims not yet read line by line:
Grenadier death-drop, Zombie bite/infection/raise, Slime split generations, Boar/Cavalry trample toss/slow/
heal, win conditions/grace, outcome bands.

## Scope: PARITY rows 58 through 63

Read each row in `PARITY.md`, its cited bundle ranges and our cited files, compare per constant and rule:

- 58 Grenadier death-drop
- 59 Zombie bite infects and raises
- 60 Slime split, 3 generations
- 61 Boar/Cavalry toss, slow, heal
- 62 Win conditions and grace (note rows 26/30 just changed mode gating: winner only teams && !holding)
- 63 Outcome bands

For each row quote bundle constants/rules with file:line, quote ours with file:line, and judge each item
match / documented divergence / unrecorded mismatch. For any unrecorded mismatch give both values, the
normal-path branch that reads it, and behavioural size in game terms. Flag stale citations and claims not
true of the code (including any stale effect of the 2026-12-16 mode gate).

## Rules

- Read-only. One report; no source edits, no captures, no cargo/build, no commits/pushes.
- Do not edit PARITY.md; put proposed replacement row text and the failing test assertion in the report.
- `rg` not `grep`, `fd` not `find`, `read` not `sed -n`, no python3. Never wait on a background shell with
  `sleep`.

## Report

`docs/reports/2026-12-16-specials-watch-audit.md`: per row bundle constants with lines, ours, per-item
comparison, reachability, behavioural size, verdict and proposed text.
