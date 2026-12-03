//! Lock-free level meters shared between the real-time thread and the UI.
//!
//! The real-time side accumulates peak and mean-square per meter. A reader bumps an epoch
//! counter when it takes a reading; the writer notices the new epoch and restarts its
//! accumulation, so every reading covers the audio since the previous one without the reader
//! ever writing into the accumulators.

use std::sync::atomic::{AtomicU32, Ordering};

use super::gain::lin_to_db;

/// Every meter the engine publishes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(usize)]
pub enum MeterId {
    /// Real microphone after input gain (mono, reported on both channels).
    Mic = 0,
    /// Clips going to the virtual mic.
    Clips = 1,
    /// Virtual microphone output (after limiter).
    Output = 2,
    /// Monitor output (what you hear).
    Monitor = 3,
}

impl MeterId {
    pub const ALL: [MeterId; 4] = [
        MeterId::Mic,
        MeterId::Clips,
        MeterId::Output,
        MeterId::Monitor,
    ];
}

const N_METERS: usize = 4;
// per meter: peak L, peak R, ms L, ms R
const VALS: usize = 4;

/// A level reading in dBFS.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct MeterReading {
    pub peak_db: [f32; 2],
    pub rms_db: [f32; 2],
}

/// All meters at one point in time.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct MeterSnapshot {
    pub mic: MeterReading,
    pub clips: MeterReading,
    pub output: MeterReading,
    pub monitor: MeterReading,
    /// Gain reduction of the output limiter in dB (≤ 0).
    pub limiter_gr_db: f32,
}

#[derive(Debug)]
pub struct MeterBank {
    vals: [AtomicU32; N_METERS * VALS],
    frames: [AtomicU32; N_METERS],
    limiter_gain: AtomicU32,
    epoch: AtomicU32,
}

impl Default for MeterBank {
    fn default() -> Self {
        Self {
            vals: std::array::from_fn(|_| AtomicU32::new(0)),
            frames: std::array::from_fn(|_| AtomicU32::new(0)),
            limiter_gain: AtomicU32::new(1f32.to_bits()),
            epoch: AtomicU32::new(0),
        }
    }
}

impl MeterBank {
    /// Takes a reading and starts a new measuring period.
    pub fn read(&self) -> MeterSnapshot {
        let get = |m: MeterId| {
            let base = m as usize * VALS;
            let f = |i: usize| f32::from_bits(self.vals[base + i].load(Ordering::Relaxed));
            let n = self.frames[m as usize].load(Ordering::Relaxed).max(1) as f32;
            MeterReading {
                peak_db: [lin_to_db(f(0)), lin_to_db(f(1))],
                rms_db: [lin_to_db((f(2) / n).sqrt()), lin_to_db((f(3) / n).sqrt())],
            }
        };
        let snap = MeterSnapshot {
            mic: get(MeterId::Mic),
            clips: get(MeterId::Clips),
            output: get(MeterId::Output),
            monitor: get(MeterId::Monitor),
            limiter_gr_db: lin_to_db(f32::from_bits(self.limiter_gain.load(Ordering::Relaxed)))
                .min(0.0),
        };
        self.epoch.fetch_add(1, Ordering::AcqRel);
        snap
    }
}

/// Real-time side accumulator for a [`MeterBank`].
#[derive(Debug)]
pub struct MeterWriter {
    seen_epoch: u32,
    acc: [[f32; VALS]; N_METERS],
    frames: [u32; N_METERS],
    min_limiter_gain: f32,
}

impl Default for MeterWriter {
    fn default() -> Self {
        Self {
            seen_epoch: 0,
            acc: [[0.0; VALS]; N_METERS],
            frames: [0; N_METERS],
            min_limiter_gain: 1.0,
        }
    }
}

impl MeterWriter {
    fn sync_epoch(&mut self, bank: &MeterBank) {
        let e = bank.epoch.load(Ordering::Acquire);
        if e != self.seen_epoch {
            self.seen_epoch = e;
            self.acc = [[0.0; VALS]; N_METERS];
            self.frames = [0; N_METERS];
            self.min_limiter_gain = 1.0;
        }
    }

    /// Accumulates one block of a meter and publishes the running values.
    pub fn record(&mut self, bank: &MeterBank, id: MeterId, l: &[f32], r: &[f32]) {
        self.sync_epoch(bank);
        let a = &mut self.acc[id as usize];
        for (k, ch) in [l, r].into_iter().enumerate() {
            let mut peak = a[k];
            let mut ms = 0.0f32;
            for &s in ch {
                peak = peak.max(s.abs());
                ms += s * s;
            }
            a[k] = peak;
            a[2 + k] += ms;
        }
        self.frames[id as usize] = self.frames[id as usize].saturating_add(l.len() as u32);
        let base = id as usize * VALS;
        for (slot, v) in bank.vals[base..base + VALS].iter().zip(a.iter()) {
            slot.store(v.to_bits(), Ordering::Relaxed);
        }
        bank.frames[id as usize].store(self.frames[id as usize], Ordering::Relaxed);
    }

    pub fn record_limiter(&mut self, bank: &MeterBank, min_gain: f32) {
        self.sync_epoch(bank);
        self.min_limiter_gain = self.min_limiter_gain.min(min_gain);
        bank.limiter_gain
            .store(self.min_limiter_gain.to_bits(), Ordering::Relaxed);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reading_covers_period_and_resets() {
        let bank = MeterBank::default();
        let mut w = MeterWriter::default();
        let loud = [0.5f32; 64];
        let quiet = [0.01f32; 64];
        w.record(&bank, MeterId::Output, &loud, &quiet);
        w.record(&bank, MeterId::Output, &quiet, &quiet);
        let s = bank.read();
        assert!((s.output.peak_db[0] - lin_to_db(0.5)).abs() < 1e-4);
        assert!((s.output.peak_db[1] - lin_to_db(0.01)).abs() < 1e-4);
        // after the reading, a quiet block replaces the peak
        w.record(&bank, MeterId::Output, &quiet, &quiet);
        let s2 = bank.read();
        assert!((s2.output.peak_db[0] - lin_to_db(0.01)).abs() < 1e-4);
        assert!((s2.output.rms_db[0] - lin_to_db(0.01)).abs() < 1e-3);
    }

    #[test]
    fn silent_meter_reads_neg_inf() {
        let bank = MeterBank::default();
        let s = bank.read();
        assert_eq!(s.mic.peak_db[0], f32::NEG_INFINITY);
        assert_eq!(s.limiter_gr_db, 0.0);
    }
}
