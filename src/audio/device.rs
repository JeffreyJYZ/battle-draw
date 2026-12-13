//! cpal output. Everything here is `cfg`-gated out under `test` and `null-audio`, so no
//! test or device-free build ever links an audio backend.
//!
//! The mixer always renders 48 kHz stereo. A device is handed exactly what it asked
//! for: 48 kHz when it offers that rate, otherwise its own rate through the
//! [`Resampler`], and its own sample format because `build_output_stream::<f32>`
//! against an `i16` device is a refused stream, which is silence. Anything that still
//! cannot be built returns a sentence for the player instead of a silent `None`.

use super::{Chosen, Mixer, Offered, Resampler, SAMPLE_RATE, SampleKind, choose_format};
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{FromSample, SampleFormat, SizedSample, StreamConfig};
use std::sync::{Arc, Mutex};

/// Open an output device and start a stream that renders the shared mixer.
/// `device_name` selects by name when `Some`; `None` keeps the default output
/// device, so a normal launch is unchanged. `Err` carries the reason no stream
/// exists, so the caller can show it.
pub fn open(mixer: Arc<Mutex<Mixer>>, device_name: Option<&str>) -> Result<cpal::Stream, String> {
    let host = cpal::default_host();
    let device = match device_name {
        None => host
            .default_output_device()
            .ok_or_else(|| "no default output device".to_string())?,
        Some(name) => {
            let mut found = None;
            for d in host
                .output_devices()
                .map_err(|e| format!("the output device list failed: {e}"))?
            {
                let dn = d
                    .description()
                    .ok()
                    .map(|desc| desc.name().to_string())
                    .unwrap_or_else(|| d.to_string());
                if dn == name {
                    found = Some(d);
                    break;
                }
            }
            found.ok_or_else(|| format!("no output device named \"{name}\""))?
        }
    };
    let default = device
        .default_output_config()
        .map_err(|e| format!("the default output config failed: {e}"))?;
    let default_kind = kind_of(default.sample_format()).unwrap_or(SampleKind::F32);
    let default_offered = Offered {
        channels: default.channels(),
        min_rate: default.sample_rate(),
        max_rate: default.sample_rate(),
        kind: default_kind,
    };
    let ranges: Vec<cpal::SupportedStreamConfigRange> = device
        .supported_output_configs()
        .map_err(|e| format!("the output config list failed: {e}"))?
        .collect();
    let mut offered = Vec::with_capacity(ranges.len());
    for range in &ranges {
        if let Some(kind) = kind_of(range.sample_format()) {
            offered.push(Offered {
                channels: range.channels(),
                min_rate: range.min_sample_rate(),
                max_rate: range.max_sample_rate(),
                kind,
            });
        }
    }
    let chosen = choose_format(&offered, default_offered).map_err(|e| e.0)?;
    let range = ranges
        .iter()
        .find(|r| {
            r.channels() == chosen.channels
                && kind_of(r.sample_format()) == Some(chosen.kind)
                && r.min_sample_rate() <= chosen.sample_rate
                && chosen.sample_rate <= r.max_sample_rate()
        })
        .ok_or_else(|| {
            format!(
                "the device offers {:?} at {} Hz in its list but no matching entry",
                chosen.kind, chosen.sample_rate
            )
        })?;
    let config = range
        .try_with_sample_rate(chosen.sample_rate)
        .ok_or_else(|| format!("{} Hz is outside the device's range", chosen.sample_rate))?
        .config();
    let stream = build_for(&device, &chosen, config, mixer)
        .map_err(|e| format!("the output stream could not be built: {e}"))?;
    stream
        .play()
        .map_err(|e| format!("the output stream could not start: {e}"))?;
    Ok(stream)
}

/// Build the stream with the device's own sample type. Every kind here converts from
/// the mixer's `f32`; an untranslatable format never reaches this point.
fn build_for(
    device: &cpal::Device,
    chosen: &Chosen,
    config: StreamConfig,
    mixer: Arc<Mutex<Mixer>>,
) -> Result<cpal::Stream, String> {
    match chosen.kind {
        SampleKind::F32 => build::<f32>(device, config, mixer, chosen.sample_rate),
        SampleKind::I16 => build::<i16>(device, config, mixer, chosen.sample_rate),
        SampleKind::I32 => build::<i32>(device, config, mixer, chosen.sample_rate),
        SampleKind::U16 => build::<u16>(device, config, mixer, chosen.sample_rate),
        SampleKind::U32 => build::<u32>(device, config, mixer, chosen.sample_rate),
        SampleKind::F64 => build::<f64>(device, config, mixer, chosen.sample_rate),
        SampleKind::I8 => build::<i8>(device, config, mixer, chosen.sample_rate),
        SampleKind::U8 => build::<u8>(device, config, mixer, chosen.sample_rate),
        SampleKind::I64 => build::<i64>(device, config, mixer, chosen.sample_rate),
        SampleKind::U64 => build::<u64>(device, config, mixer, chosen.sample_rate),
    }
}

fn kind_of(format: SampleFormat) -> Option<SampleKind> {
    Some(match format {
        SampleFormat::F32 => SampleKind::F32,
        SampleFormat::I16 => SampleKind::I16,
        SampleFormat::I32 => SampleKind::I32,
        SampleFormat::U16 => SampleKind::U16,
        SampleFormat::U32 => SampleKind::U32,
        SampleFormat::F64 => SampleKind::F64,
        SampleFormat::I8 => SampleKind::I8,
        SampleFormat::U8 => SampleKind::U8,
        SampleFormat::I64 => SampleKind::I64,
        SampleFormat::U64 => SampleKind::U64,
        // 24-bit packed, DSD and any format cpal adds later are skipped rather than
        // assumed: a wrong build here is the refused stream this module now avoids.
        _ => return None,
    })
}

/// State the audio callback owns: the mixer's stereo scratch and the rate converter.
struct Sink {
    resampler: Resampler,
    src: Vec<f32>,
    dst: Vec<f32>,
}

impl Sink {
    fn new(rate: u32) -> Self {
        Self {
            resampler: Resampler::new(rate),
            src: Vec::new(),
            dst: Vec::new(),
        }
    }
}

fn build<T>(
    device: &cpal::Device,
    config: StreamConfig,
    mixer: Arc<Mutex<Mixer>>,
    rate: u32,
) -> Result<cpal::Stream, String>
where
    T: SizedSample + FromSample<f32>,
{
    let lanes = config.channels.max(1) as usize;
    let sink = Arc::new(Mutex::new(Sink::new(rate)));
    device
        .build_output_stream::<T, _, _>(
            config,
            move |out: &mut [T], _: &cpal::OutputCallbackInfo| {
                let frames = out.len() / lanes;
                let (Ok(mut m), Ok(mut st)) = (mixer.try_lock(), sink.try_lock()) else {
                    out.fill(T::from_sample(0.0f32));
                    return;
                };
                // A `MutexGuard` does not split into its fields, so take them once.
                let sink = &mut *st;
                let (resampler, src, dst) = (&mut sink.resampler, &mut sink.src, &mut sink.dst);
                // Identity resampling still has a phase to carry, so render exactly the
                // frames asked for rather than the resampler's extra lookahead.
                let resampling = !resampler.identity();
                let rendered = if resampling {
                    resampler
                        .wanted(frames)
                        .saturating_sub(resampler.buffered())
                } else {
                    frames
                };
                if rendered > 0 {
                    src.resize(rendered * 2, 0.0);
                    m.render(src);
                    if resampling {
                        resampler.push(src);
                    }
                }
                let samples: &[f32] = if resampling {
                    dst.resize(frames * 2, 0.0);
                    resampler.process(dst);
                    dst
                } else {
                    src
                };
                // Interleaved stereo out: first two lanes get L/R, a mono device gets
                // their average, any further lanes stay silent.
                for (i, frame) in out.chunks_mut(lanes).enumerate() {
                    let (l, r) = (samples[i * 2], samples[i * 2 + 1]);
                    if lanes >= 2 {
                        frame[0] = T::from_sample(l);
                        frame[1] = T::from_sample(r);
                        for c in frame.iter_mut().skip(2) {
                            *c = T::from_sample(0.0f32);
                        }
                    } else {
                        frame[0] = T::from_sample((l + r) * 0.5);
                    }
                }
            },
            |err| eprintln!("audio: stream error: {err}"),
            None,
        )
        .map_err(|e| format!("{}: {e}", pretty(rate)))
}

fn pretty(rate: u32) -> String {
    if rate == SAMPLE_RATE {
        format!("{rate} Hz native")
    } else {
        format!("{rate} Hz resampled from {SAMPLE_RATE} Hz")
    }
}
