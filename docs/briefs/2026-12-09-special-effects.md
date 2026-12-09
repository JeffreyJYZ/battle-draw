# Brief: each special unit and terrain effect must actually happen

## Goal

The code for necromancers, giants, dragons, colonies, ice, water, mines and barrels exists and is scored as ported. Prove each effect actually occurs in a battle, by observing a state change, not by reading the code.

## One scenario each, asserting an observable change

- **Necromancer**: a corpse inside its range produces a raised unit, which then fights on its team.
- **Giant**: near a tree it uproots and carries it, then hurls it, and the thrown tree damages units where it lands; stomping damages a unit underfoot.
- **Dragon**: leaps over a formation and kicks units back on landing.
- **Colonies**: foragers leave the nest, return with food, and an egg hatches into a new unit; a hill under attack stops foraging.
- **Ice**: a unit crossing cracks the sheet, and the crack changes friction or damage where the rules say it should.
- **Water**: deep water slows or drowns where the rules say it should, and shallow does not.
- **Mines and barrels**: a unit stepping on a mine takes damage once, and a barrel hit by a projectile detonates for damage in its radius.
- **Plague**: an infected unit spreads to a neighbour and the infection expires as the data says.

## Constraints

- Each scenario is deterministic and seeded, with the assertion on the observable state after N ticks.
- If an effect genuinely cannot happen with our data, say which input in the bundle says so and report it instead of inventing behaviour.
- Files: new `src/sim/behaviour_*_tests.rs` files, wired from `src/sim/mod.rs`, which you own. Nothing else; `src/ui/`, `src/run.rs`, `src/dev/`, `src/audio/`, `src/battle/` belong to other lanes and other waves.

## Report

The scenario for each effect, what changed, and anything that did not happen when it should have.