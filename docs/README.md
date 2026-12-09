# Docs

Reference documentation for battle-draw. The top-level documents stay at the repository root so GitHub renders them where people look for them; this directory holds dispatch records and local reference material.

## Top-level documents

| File | Contents |
|---|---|
| `../README.md` | What the project is, how to run it, shipped features and the documented divergences |
| `../PARITY.md` | Row-by-row parity score against the reference bundle |
| `../SIM.md` | Simulation model: ticks, morale, fear, terrain, colonies, special units |
| `../EDITOR.md` | Editor: strokes, brushes, palette, undo, saved drawings |
| `../AUDIO.md` | Sound bank, mixer, gates, layers, panning |
| `../SPIKE.md` | Pre-implementation spike notes on the reference engine |
| `../CONTRIBUTING.md` | Build, gate and commit conventions |
| `../AGENTS.md` | Rules for agents working in this repository |

## `briefs/`

Work briefs, one file per dispatch, named `<date>-<topic>.md`. A brief is written before the work starts, so the task survives a dead session and can be re-sent or reviewed later. Briefs use repository-relative paths only, never an absolute home directory, because they are committed.

## `research/`

Local reference material: the reference bundle's pretty-printed modules, extracted geometry and data, screenshots, and the historical brief archive under `research/briefs/`. It is gitignored because it contains the original site's code and screenshots, which are not ours to publish. `PARITY.md` cites it by path, so the paths below are what those citations mean:

- `research/assets/` — bundle modules, including `c3e6031.pretty.js` (game) and `1ba73cf.js` (page and CSS)
- `research/data/` — extracted unit, terrain and brush definitions
- `research/screens/` — reference screenshots used for visual comparison
- `research/briefs/` — briefs from the initial build, kept local