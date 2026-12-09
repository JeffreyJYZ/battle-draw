# Brief: each tab remembers the brush you last picked in it

## The evidence

The reference keeps a map from tab to the brush last chosen in that tab, and restores it when you come back:

```js
openTab: function (t) {
  this.selectIndex(this.lastPicked[t] ?? this.members(t)[0], false)
},
nextTab: function (t) {
  var e = this.openTabs.map(t => t.id), r = e.indexOf(this.tab);
  this.openTab(e[(r + t + e.length) % e.length])
}
```

(`docs/research/assets/1ba73cf.js`.)

So: pick the archer in Army, switch to Terrain, pick a tree, switch back to Army, and the archer is still selected. Ours forgets: coming back to a tab selects its first chip.

This matters beyond a nicety, because `Tab` is the documented way to move between tabs, so a player who cycles Army to Terrain to Army loses their brush twice a cycle.

## Goal

Remember the last picked brush per tab and restore it when that tab is opened, falling back to the first chip of the tab when there is no memory yet. Picking by chip or by digit updates the memory for the open tab. `Tab` cycling and clicking a tab both restore.

If the reference also clears that memory anywhere (a clear, a new battle, a reset), match it, and say where the bundle does it.

## Proof

- A test that walks the exact reference sequence: pick in Army, switch to Terrain, pick there, switch back, and assert each tab's remembered brush.
- A test that a first visit still selects that tab's first chip.
- A test that a digit selection inside a tab is remembered for that tab.
- A test that `Tab` cycling twice returns to the same brush, not to the first chip.

## Files

`src/editor/mod.rs`, `src/ui/palette.rs`, and a new test file of your own under `src/editor/` wired from `src/editor/mod.rs`. Nothing in `src/run.rs`, `src/run_keys.rs`, `src/run_keys_tests.rs`, `src/dev/`, `src/main.rs`, `src/sim/`, `src/audio/`, `src/battle/`.

## Rules

`rg` never `grep`/`find`. No worktree. No GUI. Both `cargo test --lib` and `cargo test --bin battle-draw` must compile and pass; other lanes may leave a red test of their own, in which case report it rather than fixing or waiting. Quote the reference lines you relied on.