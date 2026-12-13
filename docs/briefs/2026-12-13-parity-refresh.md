# 2026-12-13 — PARITY.md: refresh the base and cover the result card's rows

## Why

`PARITY.md` line 3 pins its provenance to `origin/main` `0af4f1fe` on branch
`feat/brush-resize`, and then claims that every row it did not re-read has byte-identical
code with its citation "carried forward". That was true when it was written. `main` is now
`4fbd01c`, and a great many cited files have moved since — audio was rebuilt (`src/audio/*`),
the battle chrome changed, the counts panel was re-pinned, the result card gained an icon
slot. A reader cannot tell which of the 109 rows were re-checked against the current tree and
which were carried forward from a tree that no longer exists.

Two behaviours also have no row at all after today's work:

- the result team row's counts are pushed to the panel's right edge
  (`.report-unit-counts{margin-left:auto}`, `1ba73cf.js` module 2201 CSS);
- the result team row draws the unit's icon before the name
  (`Et.h(brush, Et.a)` in a `28x22` slot with `-4px/-2px` margins, empty span on the Total
  row), implemented in `src/ui/result_teams.rs`.

## What to do

Edit `PARITY.md` only. No source changes.

1. **Refresh the provenance line** so it states the tree the audit was true against: the
   commit `main` is at when you start (`git rev-parse --short origin/main` after
   `git fetch origin main`), and one sentence saying which rows were re-read now and which
   are carried forward because their cited files are unchanged since the previous base.
2. **Find the rows whose cited files moved** since the old base. The old base is `0af4f1fe`;
   `git diff --stat 0af4f1fe..origin/main -- <paths>` per row is the mechanical way. Re-read
   the code for each row whose file changed and either confirm the row still describes it or
   correct the row. Do not re-read rows whose files are unchanged — say they are unchanged.
3. **Re-verify that every citation still resolves** — a `path:line` that points at a renamed
   file or a shifted block is a defect even when the behaviour matches. Fix the citation,
   not the behaviour.
4. **Add the two missing rows** (counts pushed right; unit icon) with their bundle paths and
   our files, and choose the status honestly from the reference.
5. **Recompute section 1's counts** from the table itself, and make the sentence under it
   agree. `rg -c '^\| [0-9]+[a-z]? \| .* \| (match|differs|missing|invented) \|' PARITY.md`
   is the row count; do not include the section-3 bucket rows in it.

## Rules

- `PARITY.md` is the only file you may change. It is committed; keep one line per row, no
  hard wrapping anywhere.
- Claims must be read from the code at `origin/main`, not from this brief and not from a
  report. If a row's behaviour cannot be judged without running something, say so in the row
  rather than guessing.
- No builds, no tests, no GUI. `rg` not `grep`, `fd` not `find`, `read` not `sed -n`.
- Do not commit or push.

## Report

Write `docs/reports/2026-12-13-parity-refresh.md`: the old and new base commits, how many
rows you re-read against changed files, the rows you corrected (with what was wrong), the
new counts, and any row you could not judge.
