//! Verifies that the real-time path never allocates or frees memory.
//!
//! The whole test binary runs with `assert_no_alloc`'s allocator; any allocation or
//! deallocation inside `assert_no_alloc(|| ...)` aborts the process.

mod common;

use std::sync::Arc;

use assert_no_alloc::{AllocDisabler, assert_no_alloc};
use common::*;
use mico_core::engine::{
    Command, EngineConfig, EngineIo, GainTarget, Retrigger, Route, VoiceKey, new_engine,
};
use mico_core::fx::builtin::{Gain, Limiter};
use mico_core::fx::{ChainId, Processor};

#[global_allocator]
static ALLOC: AllocDisabler = AllocDisabler;

#[test]
fn real_time_path_does_not_allocate() {
    let (mut ctl, mut rt) = new_engine(EngineConfig {
        max_voices: 4,
        reserve_voices: 2,
        ..EngineConfig::default()
    });
    let mic = sine(440.0, 0.9, 2048);
    let mut bufs = [
        vec![0.0f32; 2048],
        vec![0.0; 2048],
        vec![0.0; 2048],
        vec![0.0; 2048],
    ];
    let clips: Vec<Arc<_>> = vec![
        clip(1, sine(1000.0, 0.9, 900)),
        clip(2, noise(2, 1.0, 300)),
        clip(3, vec![]),
    ];

    let mut step = |rt: &mut mico_core::engine::EngineRt, frames: usize, with_mic: bool| {
        let [a, b, c, d] = &mut bufs;
        let io = EngineIo {
            mic: with_mic.then(|| &mic[..frames]),
            out_mic: [&mut a[..frames], &mut b[..frames]],
            out_monitor: [&mut c[..frames], &mut d[..frames]],
        };
        assert_no_alloc(|| rt.process(io));
    };

    for round in 0..20u64 {
        // control side (allowed to allocate)
        for (i, c) in clips.iter().enumerate() {
            let _ = ctl.send(Command::Play {
                key: VoiceKey(round * 10 + i as u64),
                clip: c.clone(),
                gain: 1.5,
                retrigger: [Retrigger::Restart, Retrigger::Overlap, Retrigger::Toggle]
                    [round as usize % 3],
                route: Route::BOTH,
            });
        }
        let _ = ctl.send(Command::SetGain {
            target: GainTarget::ClipsToMic,
            linear: 0.7,
            ramp_frames: 300,
        });
        let _ = ctl.send(Command::SetMute {
            target: GainTarget::MicIn,
            muted: round % 2 == 0,
        });
        let _ = ctl.send(Command::SetMicPresent(round % 3 != 0));
        let proc: Option<Box<dyn Processor>> = match round % 3 {
            0 => Some(Box::new(Gain::default())),
            1 => Some(Box::new(Limiter::default())),
            _ => None,
        };
        let _ = ctl.insert(ChainId::ALL[round as usize % 3], (round % 2) as u8, proc);
        let _ = ctl.send(Command::SetParam {
            chain: ChainId::MicPre,
            slot: 0,
            param: 0,
            value: -3.0,
        });
        let _ = ctl.send(Command::SetBypass {
            chain: ChainId::MicBus,
            slot: 1,
            bypass: round % 4 == 0,
        });
        if round % 5 == 4 {
            let _ = ctl.send(Command::StopAll);
        }

        // real-time side (must not allocate or free)
        for frames in [64usize, 1, 333, 2048, 128] {
            step(&mut rt, frames, round % 2 == 1);
        }

        ctl.poll_events(|_| {});
        ctl.collect_garbage();
        let _ = ctl.meters();
    }
    assert_eq!(ctl.leaked(), 0);
}
