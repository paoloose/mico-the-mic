//! Preloaded, already-resampled audio clips.

/// Identifies a clip in the library.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ClipId(pub u64);

/// Decoded clip audio at [`crate::ENGINE_RATE`], planar f32.
///
/// Shared with the real-time thread as `Arc<ClipData>`; the engine never drops the last
/// reference on the real-time thread (see [`crate::engine::Garbage`]).
#[derive(Debug, Clone, PartialEq)]
pub struct ClipData {
    pub id: ClipId,
    /// Left (or only) channel.
    pub left: Box<[f32]>,
    /// Right channel; empty for mono clips.
    pub right: Box<[f32]>,
    /// Loudness-normalisation gain (linear), applied on playback.
    pub norm_gain: f32,
}

impl ClipData {
    /// Creates a mono clip.
    pub fn mono(id: ClipId, samples: Vec<f32>) -> Self {
        Self {
            id,
            left: samples.into_boxed_slice(),
            right: Box::new([]),
            norm_gain: 1.0,
        }
    }

    /// Creates a stereo clip. Both channels must have the same length.
    pub fn stereo(id: ClipId, left: Vec<f32>, right: Vec<f32>) -> Self {
        assert_eq!(
            left.len(),
            right.len(),
            "stereo clip channels differ in length"
        );
        Self {
            id,
            left: left.into_boxed_slice(),
            right: right.into_boxed_slice(),
            norm_gain: 1.0,
        }
    }

    pub fn with_norm_gain(mut self, gain: f32) -> Self {
        self.norm_gain = gain;
        self
    }

    #[inline]
    pub fn is_mono(&self) -> bool {
        self.right.is_empty()
    }

    #[inline]
    pub fn frames(&self) -> usize {
        self.left.len()
    }

    /// Returns the right channel, or the left one for mono clips.
    #[inline]
    pub fn right_or_left(&self) -> &[f32] {
        if self.is_mono() {
            &self.left
        } else {
            &self.right
        }
    }

    /// Duration in seconds at the engine rate.
    pub fn duration_secs(&self) -> f64 {
        self.frames() as f64 / crate::ENGINE_RATE as f64
    }

    /// Size of the sample data in bytes.
    pub fn byte_size(&self) -> usize {
        (self.left.len() + self.right.len()) * std::mem::size_of::<f32>()
    }
}
