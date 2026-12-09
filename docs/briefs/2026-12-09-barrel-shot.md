# Brief: a shot must be able to set off a barrel

## The mismatch

In the reference a Barrel is a prop **unit** (`docs/research/assets/c3e6031.pretty.js:18098-18145`), so an arrow or any projectile that reaches it can set it off. In this port a barrel is a terrain prop, and projectile collision only walks units (`src/sim/projectile_hit.rs:18-47`), so a barrel can only be detonated by something touching it (`src/sim/blasts.rs:12-46`).

That is a behaviour the reference has and we do not: you can shoot a barrel to make it explode, and here you cannot.

## Goal

A projectile that reaches a barrel detonates it, with the same radius damage a contact detonation produces, once per barrel.

Check whether the same is true of a mine: if the bundle lets a projectile set off a mine, do that too, and if it does not, say so and leave mines to contact.

## Constraints

- One detonation per barrel: a second projectile arriving after the first must find it gone, and the blast must not rerun every frame.
- The blast uses the existing radius, damage and falloff, not a new set of numbers.
- A projectile that lands outside the radius does nothing.
- Do not change how a projectile damages a unit, and do not change contact detonation.
- If the reference resolves the shot differently, for example by the barrel evaporating before the projectile resolves, match the reference's outcome and say which line drove the choice.

## Files

`src/sim/projectile_hit.rs`, `src/sim/blasts.rs`, `src/sim/projectile*.rs` and a new `src/sim/barrel_shot_tests.rs` wired from `src/sim/mod.rs`, which you own for this lane. Nothing in `src/ui/`, `src/audio/`, `src/run.rs`, `src/dev/`, `src/main.rs`, `src/battle/`, and do not touch the `behaviour_*` test files, which belong to another lane.

## Rules

`rg` never `grep`/`find`. No worktree. No GUI. Both `cargo test --lib` and `cargo test --bin battle-draw` must compile and pass; report both counts. Report the reference line, the behaviour before and after, and the test that pins it.