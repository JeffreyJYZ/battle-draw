# Cheetah brain, pounce/leap/carry, dynamic holdsNerve and onDamaged

Branch `fix/cheetah-brain`, cut from `dae231c` (current main content plus projectile apex). One tree, no worktree. Bundle `docs/research/assets/c3e6031.pretty.js`.

## What was ported

Every line range below was read directly in this session.

- **State and hooks** (`:23186-23192`, `:23334-23356`): the Cheetah's own `subState` (1 charge/pounce, 2 bite hold, 3 cooldown/retreat, 4 leap/carry), `timer`, `lastVictim`, `aimX` (victim generation), `aimY` (leap coin), `leaping` and `hopStart`. They live in `Cheetah` on the unit, like the Giant's and Dragon's slices, because `state::entry_timer` rewrites `Unit::timer` on every combat state change.
- **Brain chain and target decision** (`:23193-23333`, `:23358-23410`): stun return with the `L` abort past 0.3 s, Flee at `runSpeed`, leap wait, charge steering with the 45..95 px leap on light bodies, held bite, cooldown retreat, targetless Idle plus module 510's wander, the `T`/`N`/`P`/`I` pounce gate with the 60 px friendly-density 4 check, Alert at 420 px with the stand, the 0.7 rad flank point (230..315 px) and the 65 px chase, and the 95 px Advance.
- **Contact** (`:23412-23448`): the 20 damage heavy blow with `60*m` push and `0.15*m` stun, the 15/25 bite with the hold at `m >= 0.5` (`subState 2`, 0.95 s, cooldown 0.3, Engage), the glancing shove, the carry landing and whiff (velocity times 0.3, Dust, `L`), and `L` itself.
- **Dynamic `holdsNerve`** (`:23349-23352`): `sub_state` 1, 2 or 4 keeps the nerve. The break guard in `morale_pass` asks it per unit.
- **`onDamaged`** (`:23353-23356`): a Cheetah held in the bite that takes at least 30 percent of max hp in one blow drops the hold.

The brain is dispatched from `step::step` at the bundle's brain point, after the reaction gate. The carry hook runs before the stun gate, as at `:6166-6168`. A stunned Cheetah gets the brain's own abort arm before the body is held.

## Corrections to existing behaviour

- **Removed the ant "retreat on damage"**: `ant::retreat_on_damage`, its re-export in `colony`, its call in `damage::apply_cause`, and `state::{CARRY_HOLD, RETREAT_DAMAGE_FRACTION, RETREAT_HOLD}`. That hook is the Cheetah's (`docs/reports/2026-12-23-brush-brain-audit.md` line 127 was right). The ant's real damage reaction is its colony alarm, untouched.
- **Removed the static Giant `holds_nerve`** from the morale table. The Giant declares no `holdsNerve`; a Giant at zero morale now breaks.

## Files

New: `src/sim/cheetah.rs`, `cheetah_brain.rs`, `cheetah_charge.rs`, `cheetah_contact.rs`, `cheetah_move.rs`, `cheetah_tests.rs`, `cheetah_hook_tests.rs`.

Changed: `mod.rs`, `unit.rs`, `unit_mk.rs`, `spawn_unit.rs`, `unit_kind.rs` (a `Cheetah` kind), `step.rs`, `damage.rs`, `morale.rs`, `morale_table.rs`, `morale_table_nonbreak.rs`, `morale_pass.rs`, `state.rs`, `ant.rs`, `colony.rs`, `contact_reaction.rs`, `contact_wander.rs`, and the tests `morale_table_tests.rs`, `morale_brain_tests.rs`, `battle_tests_morale.rs`, `retreat_cohort_tests.rs`, `colony_defend_tests.rs`.

Every new file is under 200 lines (largest `cheetah.rs` 180, then `cheetah_charge.rs` 164, `cheetah_tests.rs` 164, `cheetah_brain.rs` 158). `step.rs` grew 17 lines in an already over-cap file.

## Tests

All raw output, foreground:

- `cargo test --lib cheetah`: 22 passed.
- Filters `demo` 31, `app_view` 3, `morale` 33, `state` 46, `ant` 90 (1 ignored), `damage` 33, `battle` 399 (7 ignored): all passed.
- `cargo test --lib determinism`: 2 passed, the golden digest unchanged.
- `cargo fmt --check`: clean.
- `cargo clippy --all-targets`: zero warnings.

The new Cheetah tests drive production paths for the charge entry, the crowd gate, the leap solve and timer, the maul hold, the heavy blow, the held bite, the retreat, Flee, carry landing and whiff, `onDamaged`, dynamic `holdsNerve` and the undead infection guard. The morale tests pin a pouncing Cheetah holding and a released one breaking, with the Giant as a control that now breaks.

## Fail-on-old

Each run restored the old production files, ran the new test, then restored the new files. Hashes are `shasum -a 256`.

1. **Dynamic nerve and Giant control** (`morale_pass.rs`, `morale.rs`, `morale_table.rs`, `morale_table_nonbreak.rs` restored):
   - `cheetah_holds_nerve_while_pouncing_and_the_giant_now_breaks` failed: `assertion left != right failed: a pouncing Cheetah broke` (old code has no Cheetah hold).
   - `the_giant_breaks_earlier_and_declares_no_holds_nerve` failed: `the Giant still holds its nerve statically`.
   - Restore hashes identical before and after: `morale_pass.rs 7e5a0a08…bea8`, `morale.rs ab5fcca9…6f8f`, `morale_table.rs f6e9c21f…54c2`, `morale_table_nonbreak.rs 7e9f724a…99ad`.
2. **Ant no-retreat** (`damage.rs`, `ant.rs`, `colony.rs`, `state.rs`, `battle_tests_morale.rs` restored):
   - `a_damaged_ant_keeps_its_sub_state` failed: `assertion left == right failed: an ant ran the Cheetah's hold abort on damage`, left 0, right 2.
   - Restore hashes identical before and after: `damage.rs bbee13aa…cd5b`, `ant.rs 172a1c11…a849`, `colony.rs 9aef2cf3…d13d`, `state.rs b401275b…9458`, `battle_tests_morale.rs da8f3873…a66f`.

New features with no prior behaviour (the whole Cheetah brain) cannot fail against old code that lacks them; only the two changes to existing behaviour were run this way.

## Recorded divergences

- **No nav grid**: `h.c`'s wall redirect (`:11837-11843`) has no counterpart. The port writes the straight-line goal, as the shared movement does. Line of sight is still read, via `giant_attack::line_clear`, for the pounce decision and the leap gate.
- **`r.B` perch redirect** (`:11313-11318`) is a no-op: a perch is terrain here, so the blow lands on the climber (the same choice as `cavalry_x`).
- **Cooldown by one dt**: `step_move::integrate` decrements the cooldown in the same tick a blow sets 0.3, while the bundle decrements at the start of the next brain loop. The tests read `0.3 - dt`.
- **`face = NaN`** at the brain top is not written; facing changes only where the bundle writes a finite angle.
- **`leaping` is local**: the Cheetah's flag is not fed to flock's or the blast gate's leaping early-outs, which read the Slime's and Dragon's. The leap lasts 0.22 to 0.36 s.
- **`hopStart`** is stored but has no consumer yet.

## Factual errors found

- **The brief calls `R` an "undead look drain"** (`r.n(t,e,i,0.5*n,0)`). `r.n` is module 399's `L` (`:11041-11056`), the zombie **infection** bite: it sets the victim's `infection` with chance `0.5*n`, not a drain. `look.undead` is declared only by the Zombie brush (`:5134`), so the arm is inert for a Cheetah. There is no ZombieCheetah, and a risen body raises as one Zombie def (row 22), so no risen Cheetah carries the flag either. The guard is ported faithfully and tested with a Zombie attacker.
- **The brief lists `aimX`, `aimY`, `leaping` and `hopStart` as `init` state.** `init` (`:23186-23192`) sets only `subState = 0`, `timer = 0`, `lastVictim = -1` and `wander = heading`. The others are written by the charge (`:23302-23303`) and the leap (`:23398-23401`). `Cheetah::default` mirrors `init`; the rest start inert.
- **"subState 3 ... drop to 0" is imprecise.** It drops to 0 only when the timer expires; before that, an unresolved retreat direction (zero threat, no target) returns with no goal and leaves the sub-state at 3.
- **The earlier audit's "stunned-target maul"** is not a separate branch: the held bite keeps `stun[e] = max(stun[e], 0.25)` every tick.
- **`SIM.md:360-375` still attributes the hold abort to ants.** It was not edited, per the write restriction; this report and PARITY row 21 record the correction.

## PARITY

Row 7 now says the Giant breaks at 0.08 and declares no `holdsNerve`, which is the Cheetah's and dynamic. Row 21 drops the ant `retreat_on_damage` clause and points at this report.
