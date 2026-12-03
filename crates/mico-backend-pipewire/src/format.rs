//! SPA format pods.

use pipewire::spa;
use spa::param::audio::{AudioFormat, AudioInfoRaw, MAX_CHANNELS};

/// Serialises an `EnumFormat` pod for interleaved F32 audio.
pub fn f32_format(rate: u32, channels: u32) -> Vec<u8> {
    let mut info = AudioInfoRaw::new();
    info.set_format(AudioFormat::F32LE);
    info.set_rate(rate);
    info.set_channels(channels);
    let mut pos = [0; MAX_CHANNELS];
    match channels {
        1 => pos[0] = spa::sys::SPA_AUDIO_CHANNEL_MONO,
        _ => {
            pos[0] = spa::sys::SPA_AUDIO_CHANNEL_FL;
            pos[1] = spa::sys::SPA_AUDIO_CHANNEL_FR;
        }
    }
    info.set_position(pos);
    spa::pod::serialize::PodSerializer::serialize(
        std::io::Cursor::new(Vec::new()),
        &spa::pod::Value::Object(spa::pod::Object {
            type_: spa::sys::SPA_TYPE_OBJECT_Format,
            id: spa::sys::SPA_PARAM_EnumFormat,
            properties: info.into(),
        }),
    )
    .expect("serialising a fixed audio format cannot fail")
    .0
    .into_inner()
}
