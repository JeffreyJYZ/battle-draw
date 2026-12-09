//! Every routed event name through the real mixer: it fires, renders a block,
//! and the block is finite, inside full scale and panned to the asked side.

use super::super::catalog::{ALL, Event};
use super::super::mixer::Mixer;
use super::super::names::GATES;
use super::super::route::Route;
use super::super::source::Who;
use super::super::voice::Voice;
use super::super::*;
use super::{check_block, energy};

/// Half a second of stereo samples: past the longest arm delay (0.35 s) and
/// most clips, so every layer of every arm is heard.
const SAMPLES: usize = 48_000;

/// Whether any layer of this route is a per-second budgeted name: `asked`
/// counts the request itself, so such a name may lose its first draw.
fn budgeted(route: &Route) -> bool {
    route.voices().iter().any(|l| {
        l.voice
            .and_then(Voice::gate)
            .is_some_and(|g| GATES[g as usize].per_second.is_some())
    })
}

fn render_event(event: Event, x: f32, width: f32) -> Vec<f32> {
    let mut m = Mixer::new();
    m.play_event(event, 1.0, x, width);
    let mut buf = vec![0.0f32; SAMPLES];
    m.render(&mut buf);
    buf
}

/// Each event fires on a fresh mixer, and the rendered stereo image follows
/// the source: hard left renders left-heavy, hard right right-heavy.
#[test]
fn every_event_fires_renders_and_pans() {
    for &event in ALL.iter() {
        let label = format!("{event:?}");
        let random = 0.5;
        let route = event.route(Who::NONE, 1.0, random, 0.0);
        if !route.audible {
            let buf = render_event(event, 50.0, 100.0);
            assert!(
                buf.iter().all(|s| *s == 0.0),
                "{label}: silent arm rendered sound"
            );
            continue;
        }
        let mut m = Mixer::new();
        // The same draw the route above was built with: WaterShock's layer
        // count is random-derived, so the two must agree.
        m.play_event_from(event, Who::NONE, 1.0, 50.0, 100.0, random);
        assert!(m.live_voices() <= VOICES, "{label}: pool overflowed");
        if budgeted(&route) {
            // A budgeted name (gator-hiss is 0.3/s) may lose its first draw.
            assert!(m.played() <= 1, "{label}: a budgeted name started twice");
        } else {
            assert_eq!(
                m.played() as usize,
                route.voices().len(),
                "{label}: not every routed layer started"
            );
        }
        if m.played() == 0 {
            continue; // nothing started, so there is no image to measure
        }

        let left = render_event(event, 0.0, 100.0);
        let right = render_event(event, 100.0, 100.0);
        check_block(&left, &label);
        check_block(&right, &label);
        let (l, r) = (energy(&left, 0), energy(&left, 1));
        assert!(l > 3.0 * r, "{label}: left source L {l} R {r}");
        let (l, r) = (energy(&right, 0), energy(&right, 1));
        assert!(r > 3.0 * l, "{label}: right source L {l} R {r}");
    }
}

/// Every event at every extreme of placement, magnitude and width still
/// renders clean and never exceeds the pool.
#[test]
fn every_event_survives_extreme_placement() {
    let xs = [0.0, -1e9, 1e9, f32::MIN, f32::MAX];
    let widths = [0.0, -10.0, 1e-30, 1e30, f32::MAX];
    let sizes = [0.0, 0.01, 1.0, 12.0, 1e6, f32::MAX, -5.0];
    let mut m = Mixer::new();
    let mut buf = vec![0.0f32; 512];
    for (i, &event) in ALL.iter().cycle().take(ALL.len() * 6).enumerate() {
        let x = xs[i % xs.len()];
        let w = widths[(i / 3) % widths.len()];
        let size = sizes[i % sizes.len()];
        let label = format!("{event:?} at {x}/{w} size {size}");
        m.play_event(event, size, x, w);
        m.render(&mut buf);
        check_block(&buf, &label);
        assert!(m.live_voices() <= VOICES, "{label}: pool overflowed");
    }
}
