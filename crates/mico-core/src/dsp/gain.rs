//! Decibel helpers and a click-free, block-size-invariant gain ramp.

/// Values at or below this many dB are treated as silence (linear 0).
pub const SILENCE_DB: f32 = -120.0;

/// Converts decibels to a linear factor. `-inf` and anything ≤ [`SILENCE_DB`] map to `0.0`.
#[inline]
pub fn db_to_lin(db: f32) -> f32 {
    if db.is_nan() || db <= SILENCE_DB {
        0.0
    } else {
        10f32.powf(db / 20.0)
    }
}

/// Converts a linear factor to decibels; `0.0` maps to `-inf`.
#[inline]
pub fn lin_to_db(lin: f32) -> f32 {
    if lin <= 0.0 {
        f32::NEG_INFINITY
    } else {
        20.0 * lin.log10()
    }
}

/// A gain value that moves linearly to a new target over a fixed number of frames.
///
/// The ramp state is counted in frames, so the produced gain curve is identical no matter how
/// the audio is split into blocks. The target is always reached exactly.
#[derive(Debug, Clone)]
pub struct SmoothedGain {
    current: f32,
    start: f32,
    target: f32,
    total: u32,
    done: u32,
}

impl SmoothedGain {
    pub fn new(value: f32) -> Self {
        Self {
            current: value,
            start: value,
            target: value,
            total: 0,
            done: 0,
        }
    }

    /// Starts a ramp from the current value to `target` lasting `frames` frames.
    pub fn set(&mut self, target: f32, frames: u32) {
        self.target = target;
        self.start = self.current;
        self.done = 0;
        if frames == 0 || self.current == target {
            self.current = target;
            self.total = 0;
        } else {
            self.total = frames;
        }
    }

    /// Jumps to `value` immediately.
    pub fn set_now(&mut self, value: f32) {
        self.set(value, 0);
    }

    #[inline]
    pub fn current(&self) -> f32 {
        self.current
    }

    #[inline]
    pub fn target(&self) -> f32 {
        self.target
    }

    #[inline]
    pub fn is_ramping(&self) -> bool {
        self.done < self.total
    }

    /// Frames left until the target is reached.
    #[inline]
    pub fn remaining(&self) -> u32 {
        self.total - self.done
    }

    /// Value after `done` of `total` frames. Computed from the start value (no accumulated
    /// rounding), clamped between start and target so the curve is monotonic and exact.
    #[inline]
    fn value_at(&self, done: u32) -> f32 {
        if done >= self.total {
            return self.target;
        }
        let v = self.start + (self.target - self.start) * (done as f32 / self.total as f32);
        if self.target >= self.start {
            v.clamp(self.start, self.target)
        } else {
            v.clamp(self.target, self.start)
        }
    }

    /// Advances one frame and returns the gain to apply to that frame.
    #[inline]
    pub fn next_value(&mut self) -> f32 {
        if self.done < self.total {
            self.done += 1;
            self.current = self.value_at(self.done);
        }
        self.current
    }

    /// Advances `frames` frames without producing values. Equivalent to calling
    /// [`Self::next_value`] `frames` times.
    pub fn skip(&mut self, frames: usize) {
        if self.done >= self.total {
            return;
        }
        let left = (self.total - self.done) as usize;
        self.done += frames.min(left) as u32;
        self.current = self.value_at(self.done);
    }

    /// Multiplies `buf` in place by the gain curve.
    pub fn apply(&mut self, buf: &mut [f32]) {
        if !self.is_ramping() {
            let g = self.current;
            if g == 1.0 {
                return;
            }
            for s in buf.iter_mut() {
                *s *= g;
            }
            return;
        }
        for s in buf.iter_mut() {
            *s *= self.next_value();
        }
    }

    /// Multiplies every channel by the same gain curve (stereo-linked).
    pub fn apply_multi(&mut self, chans: &mut [&mut [f32]], frames: usize) {
        if !self.is_ramping() {
            let g = self.current;
            if g == 1.0 {
                return;
            }
            for ch in chans.iter_mut() {
                for s in ch[..frames].iter_mut() {
                    *s *= g;
                }
            }
            return;
        }
        for i in 0..frames {
            let g = self.next_value();
            for ch in chans.iter_mut() {
                ch[i] *= g;
            }
        }
    }

    /// Adds `src * gain` into `dst`, advancing the ramp.
    pub fn mix_into(&mut self, src: &[f32], dst: &mut [f32]) {
        debug_assert_eq!(src.len(), dst.len());
        if !self.is_ramping() {
            let g = self.current;
            if g == 0.0 {
                return;
            }
            for (d, s) in dst.iter_mut().zip(src) {
                *d += *s * g;
            }
            return;
        }
        for (d, s) in dst.iter_mut().zip(src) {
            *d += *s * self.next_value();
        }
    }
}

/// A user-facing gain stage: a level plus a mute switch, each with its own ramp.
#[derive(Debug, Clone)]
pub struct GainStage {
    pub level: SmoothedGain,
    pub mute: SmoothedGain,
}

impl GainStage {
    pub fn new(level: f32) -> Self {
        Self {
            level: SmoothedGain::new(level),
            mute: SmoothedGain::new(1.0),
        }
    }

    #[inline]
    pub fn is_silent(&self) -> bool {
        !self.level.is_ramping()
            && !self.mute.is_ramping()
            && (self.level.current() == 0.0 || self.mute.current() == 0.0)
    }

    #[inline]
    pub fn next_value(&mut self) -> f32 {
        self.level.next_value() * self.mute.next_value()
    }

    pub fn skip(&mut self, frames: usize) {
        self.level.skip(frames);
        self.mute.skip(frames);
    }

    /// Adds `src * gain` into `dst`.
    pub fn mix_into(&mut self, src: &[f32], dst: &mut [f32]) {
        if self.is_silent() {
            self.skip(src.len());
            return;
        }
        if !self.level.is_ramping() && !self.mute.is_ramping() {
            let g = self.level.current() * self.mute.current();
            for (d, s) in dst.iter_mut().zip(src) {
                *d += *s * g;
            }
            return;
        }
        for (d, s) in dst.iter_mut().zip(src) {
            *d += *s * self.next_value();
        }
    }

    /// Adds stereo `src * gain` into stereo `dst` with one shared curve.
    pub fn mix_into_stereo(&mut self, src: [&[f32]; 2], dst: [&mut [f32]; 2], frames: usize) {
        let [dl, dr] = dst;
        if self.is_silent() {
            self.skip(frames);
            return;
        }
        if !self.level.is_ramping() && !self.mute.is_ramping() {
            let g = self.level.current() * self.mute.current();
            for i in 0..frames {
                dl[i] += src[0][i] * g;
                dr[i] += src[1][i] * g;
            }
            return;
        }
        for i in 0..frames {
            let g = self.next_value();
            dl[i] += src[0][i] * g;
            dr[i] += src[1][i] * g;
        }
    }

    /// Multiplies stereo channels in place.
    pub fn apply_stereo(&mut self, l: &mut [f32], r: &mut [f32]) {
        if !self.level.is_ramping() && !self.mute.is_ramping() {
            let g = self.level.current() * self.mute.current();
            if g == 1.0 {
                return;
            }
            for (a, b) in l.iter_mut().zip(r.iter_mut()) {
                *a *= g;
                *b *= g;
            }
            return;
        }
        for (a, b) in l.iter_mut().zip(r.iter_mut()) {
            let g = self.next_value();
            *a *= g;
            *b *= g;
        }
    }

    /// Multiplies a mono buffer in place.
    pub fn apply(&mut self, buf: &mut [f32]) {
        if !self.level.is_ramping() && !self.mute.is_ramping() {
            let g = self.level.current() * self.mute.current();
            if g == 1.0 {
                return;
            }
            for s in buf.iter_mut() {
                *s *= g;
            }
            return;
        }
        for s in buf.iter_mut() {
            *s *= self.next_value();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use approx::assert_relative_eq;

    #[test]
    fn db_conversions_round_trip() {
        for db in [-60.0f32, -18.0, -6.0, 0.0, 6.0, 12.0] {
            assert_relative_eq!(lin_to_db(db_to_lin(db)), db, epsilon = 1e-4);
        }
        assert_eq!(db_to_lin(f32::NEG_INFINITY), 0.0);
        assert_eq!(db_to_lin(-200.0), 0.0);
        assert_eq!(lin_to_db(0.0), f32::NEG_INFINITY);
        assert_relative_eq!(db_to_lin(-6.0206), 0.5, epsilon = 1e-4);
    }

    #[test]
    fn ramp_reaches_target_exactly() {
        let mut g = SmoothedGain::new(1.0);
        g.set(0.25, 10);
        let vals: Vec<f32> = (0..10).map(|_| g.next_value()).collect();
        assert_eq!(*vals.last().unwrap(), 0.25);
        assert!(!g.is_ramping());
        // monotonic decreasing
        assert!(vals.windows(2).all(|w| w[1] <= w[0]));
        assert_eq!(g.next_value(), 0.25);
    }

    #[test]
    fn skip_matches_stepping() {
        let mut a = SmoothedGain::new(0.0);
        let mut b = SmoothedGain::new(0.0);
        a.set(1.0, 100);
        b.set(1.0, 100);
        for _ in 0..37 {
            a.next_value();
        }
        b.skip(37);
        assert_relative_eq!(a.current(), b.current(), epsilon = 1e-6);
        a.skip(1000);
        assert_eq!(a.current(), 1.0);
    }

    #[test]
    fn zero_frame_ramp_is_immediate() {
        let mut g = SmoothedGain::new(1.0);
        g.set(0.0, 0);
        assert_eq!(g.current(), 0.0);
        assert!(!g.is_ramping());
    }

    #[test]
    fn gain_stage_mute_ramps_to_silence() {
        let mut st = GainStage::new(1.0);
        st.mute.set(0.0, 4);
        let src = [1.0f32; 8];
        let mut dst = [0.0f32; 8];
        st.mix_into(&src, &mut dst);
        assert_eq!(&dst[4..], &[0.0; 4]);
        assert!(dst[0] > dst[1] && dst[1] > dst[2]);
        assert!(st.is_silent());
    }
}
