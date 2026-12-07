//! cpal output. Everything here is `cfg`-gated out under `test` and `null-audio`, so no
//! test or device-free build ever links an audio backend.

use super::Mixer;
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use std::sync::{Arc, Mutex};

/// Open the default output device and start a stream that renders the shared mixer.
/// Returns `None` when the host has no device, so a machine without audio still runs.
pub fn open(mixer: Arc<Mutex<Mixer>>) -> Option<cpal::Stream> {
    let device = cpal::default_host().default_output_device()?;
    let supported = device.default_output_config().ok()?;
    let lanes = supported.channels().max(1) as usize;
    let config: cpal::StreamConfig = supported.into();
    let scratch = Arc::new(Mutex::new(Vec::<f32>::new()));
    let stream = device
        .build_output_stream::<f32, _, _>(
            config,
            move |out: &mut [f32], _: &cpal::OutputCallbackInfo| {
                let frames = out.len() / lanes;
                let (Ok(mut s), Ok(mut m)) = (scratch.try_lock(), mixer.try_lock()) else {
                    out.fill(0.0);
                    return;
                };
                if s.len() != frames * 2 {
                    s.resize(frames * 2, 0.0);
                }
                m.render(&mut s);
                // Interleaved stereo out: first two lanes get L/R, a mono device gets
                // their average, any further lanes stay silent.
                for (i, frame) in out.chunks_mut(lanes).enumerate() {
                    let (l, r) = (s[i * 2], s[i * 2 + 1]);
                    if lanes >= 2 {
                        frame[0] = l;
                        frame[1] = r;
                        for c in frame.iter_mut().skip(2) {
                            *c = 0.0;
                        }
                    } else {
                        frame[0] = (l + r) * 0.5;
                    }
                }
            },
            |err| eprintln!("audio: {err}"),
            None,
        )
        .ok()?;
    stream.play().ok()?;
    Some(stream)
}
