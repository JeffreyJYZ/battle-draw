# 2026-12-18: twenty-fourth residual slice feasibility (read-only)

Implementation of `docs/briefs/2026-12-18-next-slice-feasibility-24.md`. One tree, no worktree. Static/source analysis only. No source, test, data, PARITY, asset, brief or existing report edited. No gate, test, build, capture, commit, push, sleep, polling loop or background shell was run.

## 0. Factual checks and errors found

1. Brief line 3 checks out. `git log -1` is `5a02ff8 fix: add CheetahHit, ZombieBite and Spear named gate rows`; `gh pr view 181` gives `state=OPEN`, `headRefOid=5a02ff8…`, `mergeCommit=null`; `gh pr checks 181` shows Linux `pending`, macOS `skipping`. Merged main is `2a072b9`, with `faed9fa` (feasibility-23 report) between it and `5a02ff8`.
2. Feasibility-23's three ranks are all landed in `5a02ff8`: `cheetah-hit`, `zombie-bite` and `spear` are `Id` variants at `names.rs:77-79` with rows `:213-236`, gates `:286-291` and `Voice::gate()` arms `:318-320`; `COUNT` is 21 (`:54`). Its §2 and §3 are superseded; no bundle line or fail-on-old recipe was wrong at its own HEAD.
3. **Factual error in a prior report.** Feasibility-23 line 43 lists "thirteen reachable named voices" still using their preset representative and omits `rat` (`c3:7293`, `v(.15,1,1,.12)` against Roar's `v(.5,1,10,.05)`). `Voice::Rat` is reachable at `arms_combat.rs:53-59` (Rat strike, event draw `< 0.5`) and is not in the empty-bank list (`voice.rs:108-123`), so it is an eleventh simple name row, not ten. The true count was 14, now 11; its recommended slice is unaffected.
4. Feasibility-23 line 47-50 classifies `hit-solid` (`c3:7210`) as having "no Sfx reaches their arm". Imprecise: the bundle names it at `c3:7457` (BulletHit, `T(e)`), `:7461` (Ricochet, `e<0`) and `:7527` (ArrowHit, `T(e)`), and all three arms are reached with `Who::NONE` (`projectile_step.rs:77,164`, `projectile_arrow.rs:89,105,115`). The port names a preset row instead. It belongs in the routing class (1b), not "unreachable".
5. PARITY counts unchanged and brief line 28 correct: `PARITY.md:11-18,22,48,52` gives 124 rows, 81 match / 36 differs / 1 missing / 6 invented; of 37 differs-or-missing, 23 accepted divergence / 10 accepted by rule / 4 deliberate additions, Open none. Every candidate below is wording-only in PARITY.
6. Brief line 13 leads re-verified: `rg -o 'Projectile \{' src | wc -l` is 63, so `deflect/wild` needs state on all 63 literals; no `flinchAt` or `deflect` field exists in `src`; `Puff::ALL` has Dust/Splash/Steam/Trail only (`battle/effects/kinds.rs:11-26`), so wall Spark needs a new kind and draw arm; WaterShock stays accepted (`PARITY.md:191` region).

## 1. Assessment and complete audio inventory

A bounded slice remains. Exhaustive row-by-row of all 109 names (`c3:7205-7356`), the arm table (`c3:7419-7698`), `AUDIO.md:18-81`, `voice.rs`, `names.rs`, `presets.rs`, `route.rs`, `route/arms.rs`, `route/arms_combat.rs`, `route/death.rs` and the emitters found:

**Clean.** All 21 gated names read the exact bundle row and flags (`names.rs:91-291`): steam 3, slime-hop 9, slime-split 6, giant-hit 1, cough 4, gator-hiss 0.3, piranha-bite 2, splash 6, lightning-water burst, roman-charge/-crowd always, and the 11 no-budget rows. All 27 preset representatives match their bundle loudest member (`presets.rs:116-247`). Every `l(...)` gain, rate and delay literal in the reachable switch matches (`route.rs:158-254`, `arms.rs:16-124`, `arms_combat.rs:14-129`, `death.rs`). 85 names have samples, 20 are empty (`AUDIO.md:80-81`). No new gain/rate/delay defect exists.

**(a) Simple gate/row additions.** Reachable, audible, `Voice` variant exists, no gate. All need the same five `names.rs` blocks (COUNT, `Id`, `Rows`, `GATES`, `Voice::gate()`), one new test and PARITY wording. Values are bundle `v(volume,max,priority,jitter)`; "rep" is the preset row heard.

| Name / line | Own row | Rep today | Voice and arm |
|---|---|---|---|
| `cheetah-bite` c3:7274 | `.25,2,5,.08` | Bite `.3/6/2/.08` | `CheetahBite`, `arms_combat.rs:28-30` |
| `snake-bite` c3:7275 | `.154,2,4,.1` | Bite `.3/6/2/.08` | `SnakeBite`, `arms_combat.rs:73-76` |
| `snake-snap` c3:7276 | `.27,2,4,.12` | Bite `.3/6/2/.08` | `SnakeSnap`, `arms_combat.rs:77-80` |
| `club` c3:7266 | `.3,1,4` (.08 default) | Hit `.25/3/2/.10` | `Club`, `arms_combat.rs:33` |
| `ape-smash` c3:7268 | `.35,1,6,.08` | Heavy `.4/4/2/.10` | `ApeSmash`, `arms_combat.rs:32,40` |
| `gorilla` c3:7285 | `.35,1,5,.06` | Roar `.5/10/1/.05` | `Gorilla`, `arms_combat.rs:42`, `death.rs` |
| `gator` c3:7286 | `.3,1,4,.05` | Roar `.5/10/1/.05` | `Gator`, `arms_combat.rs:66`, `death.rs` |
| `boar` c3:7287 | `.28,1,4,.1` | Roar `.5/10/1/.05` | `Boar`, `arms_combat.rs:49`, `trample.rs:123`, `death.rs` |
| `horse` c3:7289 | `.25,1,3,.06` | Roar `.5/10/1/.05` | `Horse`, `arms_combat.rs:126`, `death.rs` |
| `zombie` c3:7290 | `.2,1,2,.1` | Roar `.5/10/1/.05` | `Zombie`, `arms_combat.rs:20,100`, `death.rs` |
| `rat` c3:7293 | `.15,1,1,.12` | Roar `.5/10/1/.05` | `Rat`, `arms_combat.rs:56` (missed by report 23) |

**(b) Routing/emitter fixes.** No `Voice` in the current arm, so a new `Voice` plus a `Key::Event` -> `Key::Voice` change is needed; existing tests pin `Key::Event`. `flop` c3:7283 `v(.18,1,1,.15)` uses `Preset::Thud` with gain 0.8 (`route.rs:229`); `arrow-hit` c3:7213 `v(.16,2,2,.12)` uses `Preset::Arrow` with `min(1,n+.3)` (`route.rs:176`, `tests/arrowhit_gain.rs:23` pins the key); `hat-off` c3:7233 `v(.22,2,4,.15)` uses `Preset::Arrow` plus 0.08 s delay (`route.rs:178`, `tests/hatoff_gain_delay.rs:31-32` pins the key); `hit-solid` c3:7210 `v(.15,2,2,.12)` is named at `c3:7457,7461,7527` for the `T(e)`/`e<0` branches reached with `Who::NONE`, but the port names `bullet-hit`/`ricochet` preset rows, so three route arms and the limiter key must change. Not gate additions.

**(c) Infrastructure/absent assets.** The remaining 94 names are silent or already correct: 20 zero-sample banks (`AUDIO.md:80-81`: ricochet, flame, ignite, thunder, curse, blade, block, punch, smash, bite-big/-small, slime, giant, drum, tree-fall, amb-water/-gallop, dragon-tail, wings, flame-start); names no reference arm names (`cheetah` 7288 despite `M()` at `:7389`, `frog` 7292, `mine-ping` 7221, `place-mine` 7312); no `Sfx` emitted (bow-draw, throw, shuriken-throw, grenade-pin, slip, tongue, chest-beat, tree-uproot, ice-crack/-break, pour, freeze, place-zombie); and ambient beds (`flame-loop`, `amb-*`) with no counterpart. `win/ui` already match. All are accepted divergences or absent assets. The 63-literal `deflect`, `flinchAt`, Spark, full `alight` and WaterShock leads stay larger phases.

## 2. Ranked next three candidate slices

### 1. Give `cheetah-bite` its own gate row (recommended)

- Bundle: `c3:7274` `v(0.25, 2, 5, 0.08)`, no budget; named by Cheetah Strike at `c3:7574`.
- Production: `src/audio/names.rs` only - `COUNT` 21 -> 22 (`:54`), `Id::CheetahBite` (`:58-80`), `Rows::CHEETAH_BITE` (`:88-237`), `gated(Rows::CHEETAH_BITE, None, false, false)` (`:249-292`) and `CheetahBite => Id::CheetahBite` in `Voice::gate()` (`:294-324`). No `voice.rs`, `route.rs`, `arms*.rs`, preset, sim or RNG change.
- Live change: a Cheetah's bite starts at priority 5, volume 0.25 (-1.6 dB) and jitter 0.08 instead of Bite's priority 6, volume 0.3, jitter 0.08. Preset, one layer, default gain/rate, limiter key and every other arm stay byte-identical.
- Tests: new `src/audio/tests/cheetah_bite_name_row.rs`, wired by one `mod` after `audio.rs:472`. Mirror `cheetah_zombie_spear_rows.rs:13-50`: `Event::Strike` on `Who::new(Brush::Cheetah)` asserts one layer, `Some(Voice::CheetahBite)`, `Preset::Bite`, priority 5 and gain inside `0.25*[0.85,1.15]`; controls keep Alligator/gator-bite 6/0.3, Rat/rat-bite 2/0.14, Snake's two-layer arm and the `random < 0.5` Rat gate.
- Fail-on-old: **compiles against `5a02ff8`.** The test names no `Id`, `Gate` or `Rows` symbol; `Voice::CheetahBite` already exists at `voice.rs:18`. Only priority and gain assertions go red; every control stays green. Red must restore `names.rs` byte-identically.
- PARITY: row 80 wording only; gated count 21 -> 22. No status, count or bucket moves.

### 2. Give `ape-smash` its own gate row

- Bundle: `c3:7268` `v(0.35, 1, 6, 0.08)`, no budget; named at `c3:7577` (Giant, gain 1.2 rate 0.75) and `:7583` (Ape, defaults).
- Production: same five `names.rs` blocks (COUNT 22 -> 23 if rank 1 landed), no other file.
- Live change: those strikes start at priority 6, volume 0.35 (-1.1 dB vs Heavy's 0.4) and max-window 1 vs 2; the 1.2/0.75 Giant fold, layer counts and RNG stay.
- Tests: new `tests/ape_smash_name_row.rs`; assert priority 6, gain in `0.35*[0.85,1.15]` on an Ape strike and `0.35*1.2` on a Giant strike; controls keep Trample 4/0.4 and Club's row. Compiles on old code; serialize after rank 1 (same file, same `COUNT`).

### 3. Give `snake-bite` and `snake-snap` their own gate rows

- Bundle: `c3:7275` `v(0.154,2,4,0.1)` and `:7276` `v(0.27,2,4,0.12)`, no budgets; both named at `c3:7607-7608` with gain `min(1.3,0.8+0.2*e)`, rate `R(e)`, snap delay 0.09.
- Production: ten `names.rs` blocks (COUNT 23 -> 25 if 1 and 2 landed), no other file.
- Live change: both Snake strike layers start at priority 4 instead of 6, volume 0.154 and 0.27 instead of 0.3, with their own jitter; size gain, rate, delay and layer count stay.
- Tests: new `tests/snake_name_rows.rs`; assert both voices' priorities and gains, the snap's 0.09 delay and both `R(e)` rates; controls keep gator-bite and rat-bite. Compiles on old code.
- PARITY: row 80 wording only. Serialize after ranks 1-2.

`club`, `gorilla`, `gator`, `boar`, `horse`, `zombie` and `rat` are the same `names.rs` edit and rank below these three. `flop`, `arrow-hit`, `hat-off` and `hit-solid` are dearer (new `Voice`, `Key` and test rewrites).

## 3. Recommendation

Dispatch **rank 1 alone**: one lane, one job, one writer. Ownership: `src/audio/names.rs` (five small blocks), a new `src/audio/tests/cheetah_bite_name_row.rs`, one `mod` after `audio.rs:472`, and the row-80 wording line in `PARITY.md`. No second writer, no worktree, no `voice.rs`, `route.rs`, `arms*.rs`, sim, emitter, RNG, preset, capture or `--snap-state`. Line-cap estimate: `names.rs` 324 -> 330 (already over cap), `audio.rs` 472 -> 475 (already over cap), new test about 50 lines. Proof before any completion claim: a pinned red-then-green log with only `names.rs` restored byte-identically for red; an unpiped full gate log from the coordinator; and assertions that the Cheetah call keeps one layer, `Preset::Bite`, default gain/rate, the same limiter key, and that Alligator, Rat, Snake, Boar/Giant Hurt and the Rat gate stay unchanged.

## 4. Blockers and facts for the coordinator

- Confirm HEAD, branch and `git status --short` at dispatch. `M docs/reports/2026-12-14-hud-pass.md`, `?? crops/` and the brief are present; never revert them. PR #181 is still OPEN with Linux pending; its three rows are already in this tree, so do not re-dispatch feasibility-23's ranks.
- One lane runs no gate: targeted tests only; full gate and CI watch belong to the coordinator.
- Ranks 1-3 all edit `names.rs` and the same PARITY line, so serialize them. A different-file lane may run beside rank 1 only with a disjoint file set.
- Keep Spark, deflect, duck, full `alight`, WaterShock, the four class-(b) key changes, rows 4/11/28/36/44/58/75/78 and the 94 class-(c) names out of this dispatch.
- All audio rows and PARITY wording remain "accepted divergence"; no status, count or bucket moves are justified by a name-row addition. No gate, test, build or capture was run here.

Report path: `docs/reports/2026-12-18-next-slice-feasibility-24.md`.
Summary: one bounded slice remains and it is `cheetah-bite`. `c3:7274` gives `v(0.25,2,5,0.08)`, but `Voice::CheetahBite` is ungated and plays Bite's `0.3/6/2/0.08`; add one gate row in `names.rs` with a fail-on-old test that compiles against `5a02ff8`. The exhaustive audit found 11 reachable name rows remaining (feasibility-23 omitted `rat`), four routing/key fixes and 94 silent or absent names; no infrastructure phase is justified now.
