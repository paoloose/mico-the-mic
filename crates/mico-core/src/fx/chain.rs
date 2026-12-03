//! Insert chains: ordered slots of processors with click-free swapping and bypass.

use super::{AudioBlock, ParamId, ProcessContext, Processor};
use crate::dsp::SmoothedGain;
use crate::{MAX_BLOCK, ms_to_frames};

/// Number of insert slots in every chain.
pub const SLOTS_PER_CHAIN: usize = 8;

/// Crossfade length used for swaps and bypass toggles.
pub const XFADE_MS: f32 = 10.0;

/// The insert chains of the engine. See the [module docs](super).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ChainId {
    MicPre,
    MicBus,
    MonitorBus,
}

impl ChainId {
    pub const ALL: [ChainId; 3] = [ChainId::MicPre, ChainId::MicBus, ChainId::MonitorBus];

    /// Channel count of the audio flowing through the chain.
    pub const fn channels(self) -> usize {
        match self {
            ChainId::MicPre => 1,
            ChainId::MicBus | ChainId::MonitorBus => 2,
        }
    }

    pub const fn key(self) -> &'static str {
        match self {
            ChainId::MicPre => "mic_pre",
            ChainId::MicBus => "mic_bus",
            ChainId::MonitorBus => "monitor_bus",
        }
    }
}

#[derive(Default)]
struct Slot {
    proc: Option<Box<dyn Processor>>,
    /// Processor that replaces `proc` once it has faded out (None = removal).
    pending: Option<Box<dyn Processor>>,
    swap_pending: bool,
    /// 0 = dry, 1 = wet.
    mix: Option<SmoothedGain>,
    bypass: bool,
}

impl Slot {
    fn mix(&mut self) -> &mut SmoothedGain {
        self.mix.get_or_insert_with(|| SmoothedGain::new(0.0))
    }

    /// Completes a pending swap once the old processor is fully faded out.
    fn finish_swap_if_faded(
        &mut self,
        xfade: u32,
        garbage: &mut dyn FnMut(Box<dyn Processor>),
    ) -> bool {
        let faded = self
            .mix
            .as_ref()
            .is_none_or(|m| !m.is_ramping() && m.current() == 0.0);
        if !(self.swap_pending && faded) {
            return false;
        }
        if let Some(old) = self.proc.take() {
            garbage(old);
        }
        self.proc = self.pending.take();
        self.swap_pending = false;
        if self.proc.is_some() && !self.bypass {
            self.mix().set(1.0, xfade);
        }
        true
    }

    /// Processes one segment with the slot's processor, blending dry/wet while ramping.
    fn run(
        &mut self,
        chans: &mut [&mut [f32]],
        frames: usize,
        ctx: &ProcessContext<'_>,
        dry: &mut [Vec<f32>; 2],
    ) {
        let Some(p) = self.proc.as_mut() else { return };
        let (ramping, value) = self
            .mix
            .as_ref()
            .map_or((false, 0.0), |m| (m.is_ramping(), m.current()));
        if !ramping && value == 0.0 {
            return; // fully dry
        }
        if !ramping {
            let mut block = AudioBlock::new(chans, frames);
            p.process(&mut block, ctx);
            return;
        }
        for (c, ch) in chans.iter().enumerate() {
            dry[c][..frames].copy_from_slice(&ch[..frames]);
        }
        let mut block = AudioBlock::new(chans, frames);
        p.process(&mut block, ctx);
        let mix = self.mix.as_mut().expect("ramping implies present");
        for i in 0..frames {
            let m = mix.next_value();
            for (c, ch) in chans.iter_mut().enumerate() {
                let d = dry[c][i];
                ch[i] = d + (ch[i] - d) * m;
            }
        }
    }
}

/// An ordered list of [`SLOTS_PER_CHAIN`] insert slots.
pub struct InsertChain {
    channels: usize,
    slots: [Slot; SLOTS_PER_CHAIN],
    dry: [Vec<f32>; 2],
    latency: u32,
    xfade: u32,
}

impl std::fmt::Debug for InsertChain {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("InsertChain")
            .field("channels", &self.channels)
            .field(
                "occupied",
                &self.slots.iter().filter(|s| s.proc.is_some()).count(),
            )
            .field("latency", &self.latency)
            .finish()
    }
}

impl InsertChain {
    /// Creates an empty chain. Allocates scratch buffers; call off the real-time thread.
    pub fn new(channels: usize) -> Self {
        assert!((1..=2).contains(&channels));
        Self {
            channels,
            slots: Default::default(),
            dry: [vec![0.0; MAX_BLOCK], vec![0.0; MAX_BLOCK]],
            latency: 0,
            xfade: ms_to_frames(XFADE_MS),
        }
    }

    pub fn channels(&self) -> usize {
        self.channels
    }

    /// Sum of the latencies of all active (non-bypassed) processors.
    pub fn latency(&self) -> u32 {
        self.latency
    }

    /// Whether any slot holds a processor.
    pub fn is_empty(&self) -> bool {
        self.slots
            .iter()
            .all(|s| s.proc.is_none() && s.pending.is_none())
    }

    fn recompute_latency(&mut self) {
        self.latency = self
            .slots
            .iter()
            .filter(|s| !s.bypass)
            .map(|s| {
                let cur = s.proc.as_ref().map_or(0, |p| p.latency());
                let next = s.pending.as_ref().map_or(0, |p| p.latency());
                cur.max(next)
            })
            .sum();
    }

    /// Replaces the processor in `slot` (None removes it), crossfading. Displaced processors
    /// are handed to `garbage`. Real-time safe.
    pub fn swap(
        &mut self,
        slot: usize,
        new: Option<Box<dyn Processor>>,
        garbage: &mut dyn FnMut(Box<dyn Processor>),
    ) {
        let Some(s) = self.slots.get_mut(slot) else {
            if let Some(p) = new {
                garbage(p);
            }
            return;
        };
        let xfade = self.xfade;
        if s.proc.is_none() {
            if let Some(old_pending) = s.pending.take() {
                garbage(old_pending);
            }
            s.swap_pending = false;
            let fade_in = new.is_some() && !s.bypass;
            s.proc = new;
            let mix = s.mix();
            mix.set_now(0.0);
            if fade_in {
                mix.set(1.0, xfade);
            }
        } else {
            if let Some(old_pending) = s.pending.take() {
                garbage(old_pending);
            }
            s.pending = new;
            s.swap_pending = true;
            s.mix().set(0.0, xfade);
        }
        self.recompute_latency();
    }

    /// Enables or disables bypass of a slot, crossfading. Real-time safe.
    pub fn set_bypass(&mut self, slot: usize, bypass: bool) {
        let xfade = self.xfade;
        if let Some(s) = self.slots.get_mut(slot) {
            s.bypass = bypass;
            let fully_dry = s
                .mix
                .as_ref()
                .is_none_or(|m| !m.is_ramping() && m.current() == 0.0);
            if !bypass && fully_dry && !s.swap_pending {
                // resuming after a full bypass: drop stale filter/delay state
                if let Some(p) = s.proc.as_mut() {
                    p.reset();
                }
            }
            if !s.swap_pending && s.proc.is_some() {
                s.mix().set(if bypass { 0.0 } else { 1.0 }, xfade);
            }
        }
        self.recompute_latency();
    }

    /// Sets a parameter of the processor in `slot` (or of the one about to replace it).
    pub fn set_param(&mut self, slot: usize, id: ParamId, value: f32) {
        if let Some(s) = self.slots.get_mut(slot) {
            let target = if s.swap_pending {
                s.pending.as_mut()
            } else {
                s.proc.as_mut()
            };
            if let Some(p) = target {
                p.set_param(id, value);
            }
        }
    }

    /// The processor currently in `slot`.
    pub fn processor(&self, slot: usize) -> Option<&dyn Processor> {
        self.slots.get(slot).and_then(|s| s.proc.as_deref())
    }

    /// Runs every slot in order over `chans[..channels][..frames]`. Real-time safe.
    ///
    /// Swaps complete sample-accurately (a slot's block is split where the old processor's
    /// fade-out ends), so the output does not depend on the host block size.
    pub fn process(
        &mut self,
        chans: &mut [&mut [f32]],
        frames: usize,
        ctx: &ProcessContext<'_>,
        garbage: &mut dyn FnMut(Box<dyn Processor>),
    ) {
        debug_assert_eq!(chans.len(), self.channels);
        debug_assert!(frames <= MAX_BLOCK);
        let xfade = self.xfade;
        let mut latency_changed = false;
        for s in self.slots.iter_mut() {
            let mut off = 0;
            loop {
                if s.finish_swap_if_faded(xfade, garbage) {
                    latency_changed = true;
                }
                if off >= frames {
                    break;
                }
                let seg = match s.mix.as_ref() {
                    // split where a fade ends so the moment a processor stops or starts
                    // running does not depend on the block size
                    Some(m) if m.is_ramping() => (m.remaining() as usize).min(frames - off),
                    _ => frames - off,
                };
                let sub_ctx = ProcessContext {
                    frames: seg,
                    frame_clock: ctx.frame_clock + off as u64,
                    sidechain: ctx.sidechain.map(|sc| &sc[off..off + seg]),
                };
                match chans {
                    [a] => {
                        let mut sub: [&mut [f32]; 1] = [&mut a[off..off + seg]];
                        s.run(&mut sub, seg, &sub_ctx, &mut self.dry);
                    }
                    [a, b] => {
                        let mut sub: [&mut [f32]; 2] =
                            [&mut a[off..off + seg], &mut b[off..off + seg]];
                        s.run(&mut sub, seg, &sub_ctx, &mut self.dry);
                    }
                    _ => unreachable!("chains have 1 or 2 channels"),
                }
                off += seg;
            }
        }
        if latency_changed {
            self.recompute_latency();
        }
    }

    /// Removes every processor immediately (no fade), handing them to `garbage`.
    pub fn clear(&mut self, garbage: &mut dyn FnMut(Box<dyn Processor>)) {
        for s in self.slots.iter_mut() {
            if let Some(p) = s.proc.take() {
                garbage(p);
            }
            if let Some(p) = s.pending.take() {
                garbage(p);
            }
            s.swap_pending = false;
            s.mix = None;
        }
        self.latency = 0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fx::builtin::Gain;
    use crate::fx::{ProcessConfig, Processor};

    fn gain_proc(db: f32) -> Box<dyn Processor> {
        let mut g = Gain::default();
        g.prepare(&ProcessConfig {
            sample_rate: 48_000,
            max_block: MAX_BLOCK,
            channels: 1,
        });
        g.set_param(Gain::PARAM_GAIN_DB, db);
        g.snap();
        Box::new(g)
    }

    fn run(chain: &mut InsertChain, n: usize, garbage: &mut Vec<Box<dyn Processor>>) -> Vec<f32> {
        let mut buf = vec![1.0f32; n];
        let ctx = ProcessContext {
            frames: n,
            frame_clock: 0,
            sidechain: None,
        };
        {
            let mut chans: [&mut [f32]; 1] = [&mut buf];
            chain.process(&mut chans, n, &ctx, &mut |p| garbage.push(p));
        }
        buf
    }

    #[test]
    fn insert_fades_in_then_is_fully_wet() {
        let mut chain = InsertChain::new(1);
        let mut garbage = Vec::new();
        chain.swap(0, Some(gain_proc(-6.0206)), &mut |p| garbage.push(p));
        let first = run(&mut chain, 480, &mut garbage);
        assert!(first[0] > 0.99 && (first[479] - 0.5).abs() < 1e-3);
        let second = run(&mut chain, 64, &mut garbage);
        assert!(second.iter().all(|x| (x - 0.5).abs() < 1e-4));
        assert!(garbage.is_empty());
    }

    #[test]
    fn swap_fades_out_returns_old_then_fades_in_new() {
        let mut chain = InsertChain::new(1);
        let mut garbage = Vec::new();
        chain.swap(0, Some(gain_proc(-6.0206)), &mut |p| garbage.push(p));
        run(&mut chain, 1000, &mut garbage);
        chain.swap(0, Some(gain_proc(-20.0)), &mut |p| garbage.push(p));
        let out = run(&mut chain, 480, &mut garbage);
        // fading from 0.5 (wet) towards 1.0 (dry)
        assert!(out[479] > 0.99);
        assert_eq!(garbage.len(), 1, "old processor returned once faded out");
        run(&mut chain, 480, &mut garbage);
        let settled = run(&mut chain, 16, &mut garbage);
        assert!((settled[0] - 0.1).abs() < 1e-4);
    }

    #[test]
    fn bypass_crossfades_to_dry() {
        let mut chain = InsertChain::new(1);
        let mut garbage = Vec::new();
        chain.swap(0, Some(gain_proc(-6.0206)), &mut |p| garbage.push(p));
        run(&mut chain, 1000, &mut garbage);
        chain.set_bypass(0, true);
        run(&mut chain, 480, &mut garbage);
        let out = run(&mut chain, 16, &mut garbage);
        assert!(out.iter().all(|&x| x == 1.0));
        chain.set_bypass(0, false);
        run(&mut chain, 480, &mut garbage);
        let out = run(&mut chain, 16, &mut garbage);
        assert!(out.iter().all(|x| (x - 0.5).abs() < 1e-4));
    }

    #[test]
    fn removing_returns_processor() {
        let mut chain = InsertChain::new(1);
        let mut garbage = Vec::new();
        chain.swap(3, Some(gain_proc(0.0)), &mut |p| garbage.push(p));
        run(&mut chain, 1000, &mut garbage);
        chain.swap(3, None, &mut |p| garbage.push(p));
        run(&mut chain, 1000, &mut garbage);
        assert_eq!(garbage.len(), 1);
        assert!(chain.is_empty());
    }

    #[test]
    fn out_of_range_slot_returns_processor() {
        let mut chain = InsertChain::new(1);
        let mut garbage = Vec::new();
        chain.swap(99, Some(gain_proc(0.0)), &mut |p| garbage.push(p));
        assert_eq!(garbage.len(), 1);
    }
}
