//! The microphone: a cpal input stream that writes mono speech into a ring on the thread of the
//! system. It fails soft: with no device, or one that refuses, nothing is captured.

use std::sync::Arc;

use bevy::log::debug;
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{
    Device, FromSample, InputCallbackInfo, SampleFormat, SizedSample, Stream, StreamConfig,
};

use super::ring::Ring;

/// An open microphone: its stream, which captures while it lives, and its sample rate in hertz.
pub struct Mic {
    /// The stream. Dropping it stops the capture.
    _stream: Stream,
    /// Samples per second it captures.
    pub rate: u32,
}

/// Returns the names of the microphones the system offers.
pub fn microphones() -> Vec<String> {
    let Ok(devices) = cpal::default_host().input_devices() else {
        return Vec::new();
    };
    let names = devices.filter_map(|device| Some(device.description().ok()?.name().to_string()));
    names.collect()
}

/// Returns the microphone called `name`, or the one the system picks when `name` is empty or
/// no longer offered.
fn device(name: &str) -> Option<Device> {
    let host = cpal::default_host();
    let named = |device: &Device| device.description().is_ok_and(|said| said.name() == name);
    let found = host
        .input_devices()
        .ok()
        .and_then(|mut all| all.find(named));
    found
        .filter(|_| !name.is_empty())
        .or_else(|| host.default_input_device())
}

/// Returns a stream of `device` in `config` whose samples of type `T` are mixed to mono into
/// `ring`, one value per frame of its channels.
fn build<T>(device: &Device, config: &StreamConfig, ring: Arc<Ring>) -> Option<Stream>
where
    T: SizedSample,
    f32: FromSample<T>,
{
    let channels = usize::from(config.channels.max(1));
    let data = move |samples: &[T], _: &InputCallbackInfo| {
        for frame in samples.chunks(channels) {
            let sum: f32 = frame.iter().map(|x| f32::from_sample_(*x)).sum();
            ring.push(&[sum / channels as f32]);
        }
    };
    let error = |error: cpal::StreamError| debug!("microphone: {error}");
    device.build_input_stream(config, data, error, None).ok()
}

/// Opens the microphone called `name`, or the system one, writing into `ring`. Returns nothing
/// when there is none or it refuses.
pub fn open(name: &str, ring: Arc<Ring>) -> Option<Mic> {
    let device = device(name)?;
    let supported = device.default_input_config().ok()?;
    let config = supported.config();
    let stream = match supported.sample_format() {
        SampleFormat::F32 => build::<f32>(&device, &config, ring),
        SampleFormat::I16 => build::<i16>(&device, &config, ring),
        SampleFormat::I32 => build::<i32>(&device, &config, ring),
        SampleFormat::U16 => build::<u16>(&device, &config, ring),
        _ => None,
    }?;
    stream.play().ok()?;
    Some(Mic {
        _stream: stream,
        rate: config.sample_rate,
    })
}
