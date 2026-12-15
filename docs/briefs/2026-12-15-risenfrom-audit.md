# 2026-12-15 — what does `risenFrom` change in the bundle that we ignore?

## Why

`PARITY.md` row 22 records a remaining divergence after the raise fix: "one Zombie def and two faction teams cannot
express the bundle's per-kind risen types or a separate Undead faction, and `risenFrom` is stored without driving its
sound, name or editor-palette lookups". Those lookups are specific bundle lines: `:10538` (registry), `:7446`,
`:7805`, `:8578` (sounds), `:9737` (palette filter), `:18307` (naming). Since the raised unit now keeps its own body
for eleven kinds, some of those lookups may already be moot or may be audible gaps: does a raised unit sound different
on death, on being hit, or when named on the result card?

## What to establish

1. **Each `risenFrom` lookup in the bundle.** For `:10538`, `:7446`, `:7805`, `:8578`, `:9737`, `:18307`: what reads
   `risenFrom`, what it chooses, and whether the effect is reachable by a player (a sound on an event, a name on the
   result card, an editor-palette entry).
2. **Ours.** Where `risen_from` is stored and whether anything reads it today; what our port does for the same
   event/name/palette for a raised unit.
3. **The gap.** For each lookup, say match, not-applicable in this port (e.g. palette has no undead tab), deliberate,
   or mismatch. Where a raised unit's sound or name differs from the bundle's, give the trigger and the loudest
   example.
4. **Verdict.** A ranked list of audible/visible gaps worth fixing (with the smallest fix), or the reason each is
   moot in this port, and proposed row 22 text.

## Rules

- **Read-only.** One report; no source edits, no new captures, **no `cargo` and no build** — a PR is in CI.
- Do not edit `PARITY.md`; propose row 22's text in the report.
- `rg` not `grep`, `fd` not `find`, `read` not `sed -n`, no python3. Never wait on a background shell with `sleep`.
  No commits, no pushes.

## Report

`docs/reports/2026-12-15-risenfrom-audit.md`: the bundle's six lookups with lines, ours, the per-lookup gap, and the
verdict.
