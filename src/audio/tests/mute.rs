//! Mute inside a run: the ramp, the exact-silence contract and the bus reset.

use super::*;

/// Mute inside a run: the settled muted block is exact silence, the bus is reset,
/// and once the held voice has ended unmuting is silent too; a new voice plays.
#[test]
fn mute_mid_run_silences_and_resets() {
    let mut m = Mixer::new();
    m.play(Sfx::Victory);
    let mut buf = vec![0.0f32; 512];
    m.render(&mut buf);
    assert!(buf.iter().any(|s| *s != 0.0), "nothing played to mute");

    m.set_muted(true);
    m.render(&mut vec![0.0f32; 4800]); // 2400 frames = the 0.05 s master ramp
    let mut long = vec![0.0f32; 96_000]; // longer than any clip plus delay
    m.render(&mut long);
    assert!(
        long.iter().all(|s| *s == 0.0),
        "a muted block was not exact silence"
    );

    m.set_muted(false);
    m.render(&mut buf);
    assert!(
        buf.iter().all(|s| *s == 0.0),
        "unmute leaked a tail: the bus was not reset"
    );
    m.play(Sfx::Victory);
    m.render(&mut buf);
    assert!(buf.iter().any(|s| *s != 0.0), "nothing plays after unmute");
    check_block(&buf, "after unmute");
}
