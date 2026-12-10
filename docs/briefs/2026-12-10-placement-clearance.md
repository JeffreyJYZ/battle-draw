# Brief: the placement search the spawner still skips

## The gap

The reference does not drop a unit at the first random point it picks. For every stamp it tries up to six positions (`c3:8830-8845`):

```js
for (let t = 0; t < 6; t++) {
  const a = rng.next() * Math.PI * 2;          // uniform angle
  const t2 = d * Math.sqrt(rng.next());        // disc offset, our jitter
  let e = clamp(f + cos(a) * t2, y, width - y)
  let n = clamp(A + sin(a) * t2, y, height - y)
  let o = walls.isSolidAt(e, n) ? -0.5 : this.clearance(e, n, 1.5 * spacing)
  if (props && clearance(e, n, w, 1 << faction) < spacing * spacing) o = -0.5
  if (o > best) { best = o; S = e; M = n; if (o >= (1.5*spacing)²) break }
}
if (best < 0) continue;                        // nothing placed for this stamp
```

So: a point inside a wall is rejected, the point must be `1.5 × spacing` from every other unit, a prop needs `spacing²` clear of its own faction, the best of six attempts wins, and a stamp that finds nothing is **dropped** rather than forced in.

Ours places at the first point, which is why units can stand inside a wall and pile on neighbours where a player draws along one.

## Goal

Implement the search in the field's spawn path, where the battle's grid and walls exist:

- clamp the candidate to `[radius, size - radius]` as the reference does;
- reject a candidate inside a solid wall;
- require `1.5 × spacing` clearance from already-placed units, best of six attempts;
- drop the stamp when all six fail, and count those drops;
- apply the prop rule for terrain props (`spacing²` clear of its own faction) if the field can express it; if not, say so.

The editor's preview has no grid, so it keeps the plain jitter walk and must say in its comment that the field may place fewer units than the preview shows, with the reason.

## Proof

- A test with a wall across the middle of a stroke: no spawned unit lies inside the wall, and the count is lower than the same stroke in open space.
- A test that no two spawned units of one stroke are closer than `1.5 × spacing` after placement, on a dense drawing.
- A measured before/after count for a stroke drawn along a wall, and the number of dropped stamps.
- A capture at 1280x720 of a stroke hugging a wall, showing units standing beside it rather than inside.

## Files

`src/sim/spawn.rs` and the battle's spawn path (`src/sim/battle*.rs` if the grid lives there), plus new tests. Nothing in `src/editor/` beyond a comment, and nothing in `src/ui/`, `src/audio/`, `src/demo.rs`.

## Rules

`rg` never `grep`/`find`. No worktree. No GUI: `--snap` only. Gate with `bash scripts/gate.sh` and report its exit code plus both suite counts. Never sleep or poll for a build; end the turn and let the notification arrive.