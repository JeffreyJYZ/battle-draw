# 2026-12-16 — record consistency, rows admitting deferred bundle arms

Scope: `PARITY.md` rows 4, 11, 28, 36, 44 and their matching section 1/3/5/9 lines; the stale
`src/editor/mod.rs:210` comment. No behavioural code changed, no commit, no push.

## Decision

I chose the record-correction path offered by the brief rather than implementing a deferred arm.
Every deferred arm named in these rows needs state this port does not carry (blind, stuck-arrow
decal, oil field, per-def `iceGrip`, a separate `face`/`heading` pair, indoors/low-lying/underfoot
flock filters, unpublished pose channels, a per-bite meat ramp). None is bounded to a single
counterpart file, and partial implementation would still leave the row `differs` while naming the
same remaining arms. So each row is now `differs` with an honest accepted-divergence bucket, kept
consistent with rows 10/55/58/69/73/75/78/97. Fixed parts of each row were preserved verbatim; no
behaviour was relaxed and no assertion weakened.

## Exact PARITY text diffs

All five rows moved `match` -> `differs`; the fixed description in each is unchanged, with a
dated `differs` framing appended.

- Row 4 (`Projectile hit resolution and causes`): status `match` -> `differs`. Kept blow/blast,
  pen, shield +2, dead-owner credit, per-unit density and the Flame `ct` / Arrow `ft` routes.
  Appended: recorded `differs` (accepted divergence, 2026-12-16) because the arrow perch redirect
  targets terrain here, and the blind status, stuck-arrow decal (`c3:3857-3860`, `:3887-3894`,
  `:3911`), oil-field ignition (`:3913`), flame cell-query padding and projectile `alight` flag
  have no counterpart state; blind and oil-field arms need state rows 10/28 do not carry.
- Row 11 (`Flock steering`): status `match` -> `differs`. Kept the same-cohort gate, six-state
  `flockByState`/`formationByState` arrays and the audited separation/alignment/`idleSpread²`
  fixes. Appended: recorded `differs` (accepted divergence, 2026-12-16) because the bundle's
  underfoot radius ratio over `T=6`, low-lying versus ordinary and indoors `nt` filters have no
  counterpart state, are named in `flock.rs` and are not invented.
- Row 28 (`Movement accel/decel/turn/mass`): status `match` -> `differs`. Kept the per-def tables,
  mass removal, the `tt`/`et` laws, `turnSpeedFalloff`, `cos²` target, grip scaling and live-ice
  grip. Appended: recorded `differs` (accepted divergence, 2026-12-16) because there is no oil
  field, no per-def `iceGrip`, and brains write the drawn angle directly with no separate
  `face`/`heading` pair.
- Row 36 (`Walking legs`): status `match` -> `differs`. Rewrote the one-line delta to keep the
  own-phase cycle and tapered limb, then name the admitted omissions as the crouch/gallop tuck
  (Cheetah `v_pose.w`) and Ape elbow (`v_more.y`), both unpublished by `snapshot_motion.rs`
  (section 7) and already accepted as the unpublished-pose-channel/blocked-primitive divergence
  (rows 35-36, sections 5/6).
- Row 44 (`Falling corpse 0-1.1 s`): status `match` -> `differs`. Kept the 0.75 s hold, 0.35 s
  fade, `(0.3+0.7*H)` meat factor, raised-slot gate and H 0/0.5 formula tests. Appended: recorded
  `differs` (accepted divergence, 2026-12-16) because the live ramp is not reproduced, the sim
  banks a corpse in one step so a live scene shows H 1 or 0, and the 0.5 case is formula-only.

Section 3 gained five `accepted divergence` bucket rows (4, 11, 28, 36, 44). Section 5 gained one
bullet listing them as admitted deferred arms. Section 1's count table and narrative and the
section 9 verdict were updated to the new figures below.

## Comment cleanup

`src/editor/mod.rs:210` said `unit_counts` returns rows "heaviest first". The live code calls
`crate::editor::count::drawing_unit_counts`, which returns first-appearance order, and row 97
already records that difference. Replaced with a first-appearance comment carrying a 2026-12-16
attribution and a link to `drawing_unit_counts` and row 97.

Checked `src/editor/count.rs:62-64` and `src/battle/hud/counts.rs:5-10`: both already state
first-appearance order, so neither was edited. `src/ui/result_state.rs:91` "heaviest first" is the
result panel's count-descending sort, a different surface, so it was left alone.

## Count script check

Script (awk over `PARITY.md`, status from the 3rd data column of section 2, bucket prefix from the
3rd data column of section 3 with everything after `:` stripped):

```
awk -F'|' '/^## 2\./{s=1;next} /^## 3\./{s=0} s && /^\|/ && $4 ~ /match|differs|missing|invented/ {gsub(/^ +| +$/,"",$4); print $4}' PARITY.md | sort | uniq -c
awk -F'|' '/^## 3\./{s=1;next} /^## 4\./{s=0} s && /^\|/ {b=$4; gsub(/^ +| +$/,"",b); sub(/:.*/,"",b); if(b=="accepted divergence"||b=="accepted by the rule"||b=="deliberate addition"||b=="open") print b}' PARITY.md | sort | uniq -c
```

Before (baseline in the brief, reproduced here): 124 rows; match 86, differs 31, missing 1,
invented 6; buckets accepted divergence 18, accepted by the rule 10, deliberate additions 4
(total 32).

After:

- 124 rows; match 81, differs 36, missing 1, invented 6. Sum `81+36+1+6 = 124`.
- Buckets: accepted divergence 23, accepted by the rule 10, deliberate additions 4, open 0.
  Sum `23+10+4 = 37 = differs 36 + missing 1`.
- Sub-rows still present: `80a` match, `80b` differs, `80c` differs.
- Wave delta: match -5, differs +5, accepted divergence +5; missing/invented and the other two
  buckets unchanged.

## Proof

No behavioural code changed: the only source edit is a doc comment, the rest is `PARITY.md` and
this report. Per the brief's Proof section a comment-only change has no production behaviour to
pin with a fail-on-old test, so the verification is the scripted count output above and the exact
parity text diffs recorded here. No existing test was weakened and no assertion removed.

## Gate

`cargo fmt` then `cargo fmt --check` clean (`FMT_CHECK_OK`). One gate, unpiped, to
`/tmp/bd-record-consistency-gate.log`: `GATE_EXIT=0`.

Every `test result:` line in that log:

- line 1728 `test result: ok. 1513 passed; 0 failed; 17 ignored; 0 measured; 0 filtered out; finished in 80.60s`
- line 1782 `test result: ok. 48 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 26.90s`
- line 1788 `test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s`

`cargo clippy` emitted five pre-existing `unused import`/`unused variable` warnings (log lines
138, 146, 152, 158, 182); none is from this change and the gate still exited 0. `cargo build
--release` finished (log line 1791).

## Changed file line counts

- `PARITY.md`: 247 lines (doc; +5 section 3 bucket rows, +1 section 5 bullet, count/narrative/verdict edits).
- `src/editor/mod.rs`: 287 lines, pre-existing over the 200-line cap; this change is a comment
  only (one line replaced by three), so no new source file was added and the cap is not newly
  violated.
- `docs/reports/2026-12-16-record-consistency.md`: 118 lines (new report).

Checked but not changed: `src/editor/count.rs` 157 lines, `src/battle/hud/counts.rs` 70 lines —
both already document first-appearance order. `git diff --stat`: only `PARITY.md` and
`src/editor/mod.rs` modified; no commit, no push.
