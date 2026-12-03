//! Clip playback voices.

use std::sync::Arc;

use super::command::{Route, VoiceKey};
use crate::clip::ClipData;
use crate::dsp::SmoothedGain;

/// Fade applied when a clip starts on a non-zero sample.
pub const FADE_IN_FRAMES: u32 = 240; // 5 ms
/// Fade applied when a clip is stopped.
pub const STOP_FADE_FRAMES: u32 = 480; // 10 ms
/// Fade applied when a voice is stolen for a new one.
pub const STEAL_FADE_FRAMES: u32 = 96; // 2 ms

/// Samples below this magnitude count as silence when deciding whether to fade in.
const CLICK_THRESHOLD: f32 = 1e-4;

#[derive(Debug)]
pub(crate) struct Voice {
    pub clip: Option<Arc<ClipData>>,
    pub key: VoiceKey,
    pub id: u64,
    pub pos: usize,
    pub gain: f32,
    pub route: Route,
    pub env: SmoothedGain,
    pub stopping: bool,
}

impl Default for Voice {
    fn default() -> Self {
        Self {
            clip: None,
            key: VoiceKey(0),
            id: 0,
            pos: 0,
            gain: 1.0,
            route: Route::BOTH,
            env: SmoothedGain::new(1.0),
            stopping: false,
        }
    }
}

/// Result of rendering a voice for one block.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum VoiceStatus {
    Playing,
    Finished,
}

impl Voice {
    #[inline]
    pub fn is_free(&self) -> bool {
        self.clip.is_none()
    }

    /// Whether the voice is playing and not on its way out.
    #[inline]
    pub fn is_live(&self) -> bool {
        self.clip.is_some() && !self.stopping
    }

    pub fn start(&mut self, key: VoiceKey, id: u64, clip: Arc<ClipData>, gain: f32, route: Route) {
        let first = clip.left.first().copied().unwrap_or(0.0).abs()
            + clip.right.first().copied().unwrap_or(0.0).abs();
        self.env = SmoothedGain::new(1.0);
        if first > CLICK_THRESHOLD {
            self.env.set_now(0.0);
            self.env.set(1.0, FADE_IN_FRAMES);
        }
        self.gain = gain * clip.norm_gain;
        self.clip = Some(clip);
        self.key = key;
        self.id = id;
        self.pos = 0;
        self.route = route;
        self.stopping = false;
    }

    pub fn stop(&mut self, fade: u32) {
        if self.clip.is_some() && !self.stopping {
            self.stopping = true;
            self.env.set(0.0, fade);
        }
    }

    /// Adds up to `frames` frames into the destination buses.
    pub fn render(
        &mut self,
        frames: usize,
        mic: [&mut [f32]; 2],
        mon: [&mut [f32]; 2],
    ) -> VoiceStatus {
        let Some(clip) = self.clip.as_ref() else {
            return VoiceStatus::Finished;
        };
        let left = &clip.left[..];
        let right = clip.right_or_left();
        let remaining = left.len().saturating_sub(self.pos);
        let n = frames.min(remaining);
        let [ml, mr] = mic;
        let [nl, nr] = mon;
        let to_mic = self.route.mic;
        let to_mon = self.route.monitor;
        for i in 0..n {
            let g = self.gain * self.env.next_value();
            let l = left[self.pos + i] * g;
            let r = right[self.pos + i] * g;
            if to_mic {
                ml[i] += l;
                mr[i] += r;
            }
            if to_mon {
                nl[i] += l;
                nr[i] += r;
            }
            if self.stopping && !self.env.is_ramping() {
                // fade-out finished
                self.pos += i + 1;
                return VoiceStatus::Finished;
            }
        }
        self.pos += n;
        if self.pos >= left.len() {
            VoiceStatus::Finished
        } else {
            VoiceStatus::Playing
        }
    }
}
