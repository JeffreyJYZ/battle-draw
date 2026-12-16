# 2026-12-16 — record consistency: rows still marked match while admitting deferred gaps

## Why

Several PARITY feature rows were kept `match` while their own text admits deferred bundle arms:
row 4 (arrow perch redirect to a unit, blind state, stuck-arrow decal, oil ignition, flame cell
query padding, projectile alight flag), row 11 (underfoot/low-lying/indoors flock filters with
no state in this port), and row 28 (oil field, per-def iceGrip, separate face/heading pair).
Earlier this day row 55 was corrected from `match` to `differs` for the same reason, and the
record rule is that an admitted difference is `differs` with a bucket, not `match`. Row 36 also
says "crouch/gallop tuck and Ape elbow omitted" and row 44 records a live H limitation (whole
corpse banked: H is 1 or 0 live, 0.5 only formula-tested); check both against the convention.
Also `src/editor/mod.rs:210` still says `unit_counts` returns rows "heaviest first" while the
live code and row 97 keep first-appearance order.

## What to do

1. **Row 4** — either implement any deferred arm that is bounded with real state here (read the
   bundle `c3:3822-3915` for the perch redirect and `:3565-3661` for the flame cell padding/alight
   semantics; blind status/oil field/stuck-arrow decal have no counterpart per rows 10/28), or
   record the remaining gaps honestly. If any bundle-supported arm stays deferred, set row 4 to
   `differs` with an accurate accepted-divergence/bucket entry and text naming exactly the
   deferred arms and why. If you can close all arms that have counterparts and only state-less
   arms remain, still judge honestly whether `differs` + accepted divergence is the right record
   (consistent with rows 10/55) and say so.
2. **Row 11** — deferred flock filters (underfoot, low-lying, indoors) have no state in this
   port; if they stay deferred, set row 11 to `differs` with a bucket entry and exact text.
3. **Row 28** — no oil field, no per-def iceGrip, no separate face/heading pair exist; if they
   stay deferred, set row 28 to `differs` with a bucket entry and exact text; confirm the fixed
   parts (mass removed, tt/et laws, turnSpeedFalloff, ice grip) remain accurately described.
4. **Rows 36 and 44** — re-read their current text against the convention; if an admitted real
   difference remains, set `differs` with an accurate bucket, or if it is only a non-claimed
   detail keep the status and make the text unambiguous. Add tests for any code change.
5. **Cleanup** — fix the stale `src/editor/mod.rs:210` "heaviest first" comment to first-appearance
   order with a 2026-12-16 attribution; also check for any other stale "heaviest first" comment
   in `src/editor/count.rs` / `src/battle/hud/counts.rs` and make them consistent with row 97.
6. **Counts** — update section 1/3/summary lines for every flipped row with accurate bucket
   labels and script-check the table (current before this lane: 124 rows, match 86 / differs 31 /
   missing 1 / invented 6, buckets accepted divergence 18 / accepted by rule 10 / additions 4 =
   32; report the new figures and verify sum = differs + missing, 80a/80b/80c included). If no
   status flips because every admitted gap is instead implemented, script-check the unchanged
   figures and report that.

No behaviour should be relaxed; no existing assertion weakened. Report at
`docs/reports/2026-12-16-record-consistency.md`.

## Proof

- For any code change: fail-on-old test + production behavior; for pure record corrections:
  scripted count output and the exact parity text diffs.
- `cargo fmt` then `cargo fmt --check`; one gate through `scripts/gate.sh`, unpiped, to
  `/tmp/bd-record-consistency-gate.log`; report `GATE_EXIT` and every `test result:` line.
- 200-line cap on changed source/test files; every changed file line count reported.

## Rules

- Files you own: `PARITY.md` rows 4, 11, 28, 36, 44 and matching section 1/3/summary lines,
  `src/editor/mod.rs` comment only (plus `editor/count.rs`/`battle/hud/counts.rs` comments),
  and the report. If you implement a bounded deferred arm, you may touch the owning
  `src/sim/projectile*.rs` / `src/sim/flock*.rs` / `src/sim/motion*.rs` files it belongs to,
  their tests, and pinned tests needing dated re-records. Do **not** touch `src/ui/**` beyond
  comments, `src/audio/**`, `src/battle/terrain*`, `src/visuals/**`, `tools/geom/**`.
- No commits, no pushes. `rg` not `grep`, `fd` not `find`, `read` not `sed -n`, no python3. Never
  pipe a test run through `tail`; never wait on a background shell with `sleep`.
