# 2026-12-14 — does the reference draw the battlefield behind its result card?

## Verdict: overlay

The reference keeps its battlefield on screen behind the result card. Our `app_view.rs:22`
renders `Screen::Result` as the result view alone, so every result screen here is missing the
frozen fight behind the card. The card is a DOM overlay over the still-drawn canvas: a
semitransparent full-screen scrim plus a centred opaque card. It is **not** a replacement screen,
and it is **not** indistinguishable — the scrim is 45% alpha and the card is at most 580 px wide,
so at 1280x720 the battlefield is plainly visible around and through it.

## The bundle's lines that prove it

### 1. The draw pass still runs while the card is up

- `c3e6031.pretty.js:8717-8738` — the RAF loop's `frame()` calls `this.draw(...)` on
  **every** frame, with `this.paused ? 1 : ...` as the interpolation argument. `paused` only
  stops the tick (`this.paused || (this.acc += dt)`, `:8724`); it never skips the draw
  (`:8733-8735`). `stop()` (`:8746-8748`) is only called on destroy and on the compile/gpu
  test probes (`:10315`, `:10328`, `:10345`).
- `c3e6031.pretty.js:10228-10252` — that draw callback unconditionally runs
  `this.instances = this.renderer.render(this.sim, t)` (`:10235`). There is no result, won,
  report or paused guard around it.

So units, ground, water, walls and effects are drawn on every frame regardless of the card.

### 2. Round end clears nothing and freezes nothing

- `c3e6031.pretty.js:10443-10461` — `watchRound()` detects the winner after 1.2 s
  (`:10451-10454`) and does exactly two things: `this.record.finish(t, e)` (`:10459`) and
  `this.events.result(e)` (`:10461`). It never calls `sim.clear()`, `setPaused(true)` or
  `loop.stop()`.
- `c3e6031.pretty.js:9873-9877` — `record.finish()` only samples and sets
  `this.result = e`; `resume()` only clears that field. `record` is a statistics object, not
  the world.
- `c3e6031.pretty.js:6829-6845` — `sim.step()` always advances `tick` and `time` and
  rebuilds the unit grid and systems; it has no result check. `holding` (the setup phase,
  cleared at round start by `startRound()`, `:10427-10432`) is not re-set on round end, so
  the world keeps stepping behind the card.

### 3. The card is a scrim + centred card, not a full-screen replacement

From `1ba73cf.js` (page/CSS bundle):

- `.report` root:
  `#battle-draw .report{--report-text-2:#4a4a4a;--report-text-3:#666;align-items:center;background:rgba(20,18,24,.45);bottom:0;display:flex;justify-content:center;left:0;padding:16px;position:fixed;right:0;top:0;z-index:50}`.
  A `position:fixed` layer covering the whole viewport, background `rgba(20,18,24,.45)` — 45%
  alpha, so 55% of the battlefield shows through.
- `.report-card`:
  `#battle-draw .report-card{background:#fff;border-radius:16px;box-shadow:0 12px 40px rgba(0,0,0,.25);color:var(--ink);font-size:13px;max-height:100%;max-width:580px;overflow-y:auto;padding:20px 22px 22px;width:100%}`.
  An opaque white card, capped at 580 px wide and centred by the flex parent, leaving the
  battlefield visible to either side through the scrim.
- The `<Report>` component render is
  `e("div",{staticClass:"report",attrs:{id:"report",role:"dialog","aria-modal":"true",...}},[e("div",{staticClass:"report-card"},...)])`
  — the scrim is the dialog root and the card is its child.
- `openReport(){ this.report = Object.freeze(this.game.report()) ... }` and the `result`
  handler `result:function(e){return t.result=e}` are separate: showing the card does not
  pause or clear the game (the `result` field only drives the winner text and win sound).

At 1280x720 the 580 px card covers roughly 45% of the width; the remaining ~700 px of
battlefield is visible through the dark scrim. An overlay and a replacement are therefore
distinguishable at 1×, and this is an overlay.

## Smallest change if a later lane implements it

In `src/app_view.rs`, for `Screen::Result`, compose the view as the battle scene behind the
result card rather than returning `result::view_with_at(o, r, viewport)` alone: keep the last
`Battle` state and render it as the background layer (frozen at the last frame is fine; the
reference does not literally freeze, but with one team gone the visible world is effectively
settled), then overlay a scrim at roughly `rgba(20, 18, 24, 0.45)` and the existing result view
on top. No world reset: the battlefield shown is the finished fight, not a fresh field. This
lane did not implement it.
