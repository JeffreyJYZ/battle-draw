# 2026-12-16 — audit the Barrel and Mine blast paths against the bundle

## Why

The deferred-arms feasibility audit noted Barrel (hatChance 0.7, `c3:18096`) and Mine (0.6,
`c3:20051`) hat chances stay unreachable "because those blasts bypass `explode`". Our
`specials_blast::blast` (`src/sim/specials_blast.rs:105-133`) applies only a radius falloff damage loop
and our `blasts.rs::apply_mines` applies direct `MINE_DAMAGE` inside `MINE_RADIUS`; the full Grenadier path
goes through `explosion::explode` (shield multiplier, deep-water 0.4, toss/knockback, hat roll, falloff).
No PARITY row explicitly audits the Barrel/Mine blast mechanics beyond their mentions. Read them line by
line from the bundle before assuming the rest matches.

## What to establish

1. **Bundle:** the complete Barrel explosion and Mine explosion paths — trigger, radius, damage, falloff
   floor, push/knockback, toss fields (tossUp/tossSpeed/tossFrom), stun, noise, shield/water multipliers,
   deep-water factor, hatChance, chain reactions, ripple/water_fx, sound, and any door/team gates. Quote
   `c3` line ranges.
2. **Ours:** `src/sim/blasts.rs` (apply_barrels, apply_barrel_shot, apply_mines), `specials_blast.rs`
   (`blast`, `barrel_death`), `explosion.rs::explode`, `terrain.rs` constants, `water_fx`. Quote lines.
3. **Per-item comparison:** for each mechanic say match, documented divergence, or unrecorded mismatch
   with both values, reachability and behavioural size (damage, push, hat/stun, shield/alive edges, chain).
4. **Verdict/fix sketch:** identify the bounded exact fix (e.g. route Barrel/Mine through
   `explosion::explode` with their bundle descriptors, or list what must be added) and the fail-on-old
   test(s); name any larger/no-state arm. Also say whether any PARITY row (58/25/86 or a new row) should
   record the result; propose row text.

## Rules

- Read-only. One report; no source edits, no captures, no `cargo`, no build, no commits/pushes.
- `rg` not `grep`, `fd` not `find`, `read` not `sed -n`, no python3. Never wait on a background shell with
  `sleep`.

## Report

`docs/reports/2026-12-16-barrel-mine-blast-audit.md`: bundle lines, ours, per-item comparison, reachability
and size numbers, bounded fix sketch with test, verdict and proposed PARITY text.
