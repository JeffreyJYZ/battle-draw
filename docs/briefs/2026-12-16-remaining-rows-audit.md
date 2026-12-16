# 2026-12-16 — rows 81–86, 89–92, 94, 96–124: remaining claims audit

## Why

Rows 1–78 have now been audited (several hidden mismatches fixed or queued); rows 87/88 (Giant/Dragon poses),
93 (contact shadow) and 95 (result plot) were measured and audited on earlier days. The remaining feature
rows have never been read line by line this session: kill-ring/layer-cache/hill/skeleton/slime/shock internals
(81–86), chip/hint/titlebar/ground/terrain props (89–92, 94), editor preview and UI claims (96–112), and the
invented/geometry/overlay rows (113–124). Read each row's claim, its cited bundle/ours lines and its tests.

## Scope

Rows 81–86, 89–92, 94, 96–124 (skip 87, 88, 93, 95 which were already measured, but check any stale citation
in them only if obvious while nearby; name the report if you do).

For each row quote the cited bundle/ours evidence and judge **match**, **documented divergence** (confirm the
accepted/invented record is accurate and the bucket wording true), **unrecorded mismatch** (both values,
reachable branch, behavioural size), **stale citation** or **overclaim** (a test does not assert what the row
claims, a constant/hash/path moved). Flag any row whose status/bucket contradicts its own prose (e.g. a
`differs` row described as equal, or a `match` row admitting a difference). Do not change code.

## Rules

- Read-only. One report; no source edits, no captures, no `cargo`, no build, no commits/pushes.
- Do not edit `PARITY.md`; put proposed replacement row text and failing assertions where warranted in the
  report.
- `rg` not `grep`, `fd` not `find`, `read` not `sed -n`, no python3. Never wait on a background shell with
  `sleep`.

## Report

`docs/reports/2026-12-16-remaining-rows-audit.md`: verdict summary table first, then per-row evidence,
comparison, reachability/behavioural size, verdict and proposed text.
