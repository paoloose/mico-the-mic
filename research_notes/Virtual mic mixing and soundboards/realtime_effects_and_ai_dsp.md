# Real-time Voice Processing & Effects (Classic DSP + AI) for a Live Mic Chain — State of the Art 2025–2026

Scope note: research done 2026-12-02 with a limited tool budget (~17 searches/fetches). Facts with a source link were seen in a search result or fetched page. Anything drawn from general background knowledge and NOT verified in this session is kept in "Inferences" or "Gaps" and marked "(unverified)".

## Classic DSP voice chain: which open-source implementations and plugin formats to use (gate, HPF, EQ, de-esser, compressor/limiter, R128 loudness, reverb, pitch/formant, autotune, vocoder, distortion/radio)

### Takeaway
On Linux the classic chain is a solved problem: EasyEffects is a working reference design. It builds a full PipeWire voice chain from LSP, Calf, ZAM, x42, libebur128, zita-convolver, SpeexDSP, SoundTouch, RNNoise and DeepFilterNet. A custom mixer can either host the same LV2 plugins (via lilv) or link the underlying libraries directly. For pitch shifting, Signalsmith Stretch (MIT) and Rubber Band (GPL/commercial) are the main embeddable libraries. Real-time pitch shifting costs about 20–25 ms of latency. x42-autotune (fat1.lv2, based on zita-at1) is the open-source autotune.

### Cited Findings
- EasyEffects (PipeWire effects app) ships these effects, among others: convolver, crossfeed, crosstalk canceller, crusher, de-esser, "deep noise remover", echo canceller, exciter, level meter and pitch shift. It builds them on these libraries: Calf Studio plugins (≥0.90.1), libebur128 (auto gain and level meter), ZamAudio (maximizer), zita-convolver (convolver), MDA (bass loudness), SpeexDSP (speech processor), SoundTouch (pitch shift), RNNoise (noise reduction), DeepFilterNet (deep noise remover), HushMic (DPDFNet noise remover) and x42-plugins (autotune) — [EasyEffects README](https://github.com/wwmm/easyeffects)
- A secondary summary of EasyEffects groups its noise-reduction/echo backends as RNNoise, Speex, DeepFilterNet and WebRTC, and lists LSP as a source for time/pitch/delay — [zread.ai EasyEffects overview](https://zread.ai/wwmm/easyeffects/PKGBUILD_AUR) (aggregator; treat as indicative)
- x42-autotune (aka fat1.lv2) is an auto-tuner based on Fons Adriaensen's zita-at1. It reports its latency to the host, saves its state with the session, and takes MIDI input to set target notes — [x42/fat1.lv2 GitHub](https://github.com/x42/fat1.lv2); [x42-plugins page](https://x42-plugins.com/x42/x42-autotune)
- Signalsmith Stretch is a C++11 polyphonic pitch/time library. It handles pitch shifts of several octaves, but time-stretching sounds best between 0.75x and 1.5x. Its API exposes `inputLatency()` / `outputLatency()` for latency compensation — [signalsmith-stretch GitHub](https://github.com/Signalsmith-Audio/signalsmith-stretch)
- Signalsmith Stretch supports `setTransposeSemitones(semitones, tonalityLimit)` and arbitrary frequency maps through `setFreqMap(lambda)`, which allows non-linear pitch effects. Its formant handling is configured separately — [Signalsmith Stretch docs](https://signalsmith-audio.co.uk/code/stretch/)
- Signalsmith Stretch is MIT-licensed, and a community OBS pitch-shift plugin was rebuilt on it — [note.com article on OBS pitch shift plugin](https://note.com/allegromoltov/n/nf5301c73f1d1?hl=en)
- A JUCE developer measured about 25 ms of constant latency for a realtime Rubber Band pitch shifter wrapper — [JUCE forum, Jul 2024](https://forum.juce.com/t/realtime-rubberband-pitchshifter-working-example/46874)

### Inferences
- A custom mixer has two possible architectures. (a) Embed an LV2 host (lilv/suil), optionally with CLAP (clap-host) and VST3 (vst3sdk) hosting, so users can load LSP/x42/Calf/ZAM/Dragonfly. (b) Link libraries directly: libebur128, SpeexDSP, Signalsmith Stretch, RNNoise and DeepFilterNet's C API. EasyEffects mixes both approaches, which shows both are viable.
- Suggested default mic chain, ordered cheapest to most expensive: HPF (~80 Hz) → noise gate/expander → AI denoise (optional) → EQ → de-esser → compressor → limiter → optional creative FX → loudness meter. Gate, EQ, compressor and limiter are essentially zero-latency (IIR filters, feed-forward dynamics). The exceptions are limiters with lookahead (typically 1–5 ms) and linear-phase EQ (unverified typical numbers).
- Pitch shift and autotune are the only "classic" effects with a significant latency cost. Expect about 10–30 ms depending on window size (25 ms measured for Rubber Band above). Signalsmith's latency getters make it easy to report latency to the graph.
- Background knowledge (unverified this session):
  - LSP Plugins (LGPL-3, LV2/CLAP/VST2/VST3/LADSPA/JACK) provide a gate, expander, compressor, multiband compressor, limiter, parametric/graphic EQ, de-esser (via sidechain compressor) and loudness meters.
  - Dragonfly Reverb (GPL-3) offers Hall, Room, Plate and Early Reflections models.
  - Airwindows (MIT) has hundreds of small effects, including console/tape/distortion ones.
  - ZAM plugins include ZamComp, ZamGate and ZaMaximx2.
  - Calf has a vocoder and a de-esser. LSP and x42 both have EBU R128 meters.
  - For a radio/telephone effect, a 300–3400 Hz bandpass plus saturation/bitcrush (e.g. EasyEffects' crusher) is enough.

### Gaps
- No current source checked for LSP Plugins' 2025–2026 release notes or CLAP coverage, or for the status of Calf/ZAM maintenance.
- No open-source Graillon/Little AlterBoy-style formant-shifting "voice character" plugin was confirmed in this session. Rubber Band R3 has formant preservation (unverified this session).
- Exact current Rubber Band v4 R3 vs R2 realtime latency figures were not retrieved. Only the 25 ms JUCE forum measurement was found.
- No benchmark CPU numbers per classic plugin were found. They are generally negligible (<1% of a core) but this is unverified.

## AI noise suppression, echo cancellation and voice isolation: models, latency, CPU/GPU, quality, licenses, embeddability

### Takeaway
For an embeddable Linux mic chain, there are three main open options:
- DeepFilterNet3: Rust plus LADSPA/PipeWire, 48 kHz full-band, 20 ms minimum latency in the zero-lookahead real-time model.
- RNNoise 0.2: C, tiny, about 10 ms frames.
- GTCRN: about 24–48K parameters, 16 kHz, ONNX streaming model.

DPDFNet (Ceva, Dec 2025) is the newest open DeepFilterNet2 derivative and is already integrated in EasyEffects via HushMic. NVIDIA's AFX SDK (Maxine) has a Linux build with 10 ms frames, but it is proprietary, needs an RTX GPU, and NVIDIA positions it for servers. For echo cancellation, WebRTC AEC3 and SpeexDSP remain the open standards.

### Cited Findings
**DeepFilterNet**
- DeepFilterNet (Schröter et al., Interspeech 2023 for DFN3) provides a real-time version and a LADSPA plugin with PipeWire filter-chain integration for real-time noise reduction on a mic — [DeepFilterNet GitHub](https://github.com/rikorose/deepfilternet)
- The LADSPA plugin uses a new model without lookahead. Minimum latency is 20 ms (STFT processing), plus whatever the host adds (e.g. PipeWire quantum). The README ships filter-chain configs for a denoised virtual source (mic) and a denoised virtual sink (application output), and the plugin can be built with `cargo build --release -p deep-filter-ladspa` — [DeepFilterNet LADSPA README](https://github.com/Rikorose/DeepFilterNet/blob/main/ladspa/README.md). The last commit to the LADSPA README was v0.5.3 post-release, June 2023, which suggests the project has been fairly static since.
- A third-party blog reports RTF ≈ 0.19 for DeepFilterNet on a single-threaded Intel i5, PESQ 3.5–4.0+ and 10–20 ms latency for DFN3 — [noisereducerai.com blog](https://noisereducerai.com/blogs/deepfilternet/). This is a commercial secondary blog and its PESQ claims look inflated relative to the paper; verify against the DFN3 paper.
- Community DeepFilterNet3 VST3/CLAP plugin: runs inference on a worker thread with callback-side buffering/alignment, latency calculation, a resampler and an "attenuation limit" parameter. This is the recommended pattern for hosting ML in plugins — [Shuichi346/DeepFilterNet3-VST3](https://github.com/Shuichi346/DeepFilterNet3-VST3)
- EasyEffects' "Deep Noise Remover" uses DeepFilterNet and has a "post filter (beta)" option — [EasyEffects manual](https://wwmm.github.io/easyeffects/plugins/deepfilternet.html)

**RNNoise**
- RNNoise 0.2 was released on 15 April 2024. It retrained the models using only publicly available datasets, added SSE4.1/AVX2 optimisations with run-time CPU detection, and ships a "little" model variant. The new weights are downloaded at build time — [Fora Soft explainer](https://www.forasoft.com/learn/audio-for-video/articles-audio/noise-suppression-rnnoise-krisp-rtx-voice); [xiph/rnnoise issue #221](https://github.com/xiph/rnnoise/issues/221); [Phoronix](https://www.phoronix.com/news/RNNoise-0.2-Released)

**GTCRN**
- GTCRN (Rong et al., ICASSP 2024) is an ultra-lightweight speech enhancement model. The README lists 48.2K parameters and 33.0 MMACs/s; the poster lists 23.7K parameters and 39.6 MMACs/s. On the DNS3 blind test it scores DNSMOS-P.808 3.44 (BAK 3.90, SIG 3.00, OVRL 2.70), and on VCTK-DEMAND PESQ 2.87 / STOI 0.940. The streaming version reaches RTF 0.07 on an i5-12400 — [GTCRN GitHub](https://github.com/Xiaobin-Rong/gtcrn); [GTCRN poster](https://sigport.org/sites/all/modules/pubdlcnt/pubdlcnt.php?fid=9363)
- A third-party HF repo distributes `gtcrn_stream.onnx` for ONNX Runtime with 16 ms chunks at 16 kHz — [HF Vasubuha/gtcrn-speech-enhancement](https://huggingface.co/Vasubuha/gtcrn-speech-enhancement) (third-party; its benchmarks are on a custom "defence" noise set)
- GTCRN is being used as the backbone for 2025 work, such as Samsung's dual-channel IVA+GTCRN system for low SNR at Interspeech 2025 — [Samsung Research blog](https://research.samsung.com/blog/-INTERSPEECH-2025-A-Lightweight-Hybrid-Dual-Channel-Speech-Enhancement-System-under-Low-SNR-Conditions); [arXiv 2505.19597](https://arxiv.org/html/2505.19597v1)

**Newer models (2025–2026)**
- DPDFNet (Ceva, arXiv 2512.16420, Dec 2025) is a causal single-channel speech enhancement model. It extends the DeepFilterNet2 architecture with dual-path RNN blocks, comes as a family of models for real-time noise suppression, and has code on GitHub and weights on Hugging Face — [arXiv 2512.16420](https://arxiv.org/html/2512.16420v1); [ceva-ip/DPDFNet](https://github.com/ceva-ip/DPDFNet); [HF Ceva-IP/DPDFNet](https://huggingface.co/Ceva-IP/DPDFNet/blob/27c8c7f334058e346b2f7dc62dbeba35993db3ec/README.md)
- CAGCRN (Interspeech 2025) is a lightweight model that does joint acoustic echo cancellation and noise suppression in real time — [ISCA archive](https://www.isca-archive.org/interspeech_2025/wang25d_interspeech.pdf)

**Commercial reference**
- NVIDIA Audio Effects (AFX) SDK / Maxine has a Linux build: a C API in `libnv_audiofx.so` loaded via dlopen, with a denoiser feature. NVIDIA's docs say the Linux SDK "is designed and optimized for server-side (datacenter/cloud) deployments". Frames are 10 ms — [NVIDIA AFX SDK user guide PDF](https://docs.nvidia.com/maxine/afx/latest/nvidia-afx-sdk-user-guide.pdf); [AFX programming guide](https://docs.nvidia.com/deeplearning/maxine/audio-effects-sdk/index.html)
- A community project, "linux-broadcast", implements NVIDIA Broadcast-style RTX voice processing on Linux with the AFX SDK and PipeWire. It supports Noise Removal and "Studio Voice Low Latency" models — [arzvaak/linux-broadcast](https://github.com/arzvaak/linux-broadcast)

### Inferences
- Recommended tiers for the mixer:
  - (1) RNNoise as the "always-on, near-free" option: about 10 ms frame, tiny CPU cost, BSD license. It is a C library, so it is trivial to embed.
  - (2) DeepFilterNet3 or DPDFNet as "high quality": about 20 ms, a few percent of one core. DFN is MIT/Apache dual-licensed (unverified this session), and has a Rust crate with a C API/LADSPA.
  - (3) GTCRN via ONNX Runtime/tract as an ultra-light 16 kHz option. Note that it is wideband only, which is worse for streaming/music-quality voice.
  - (4) Optional NVIDIA AFX on RTX GPUs, as a proprietary plug-in path.
- Expose an "attenuation limit" or mix parameter. Both the DFN3 VST3 and EasyEffects offer one, and full suppression tends to make voices sound artifacted.
- Background knowledge (unverified this session):
  - WebRTC AEC3 (BSD) is the de-facto open AEC and ships in PipeWire's `module-echo-cancel` through the webrtc-audio-processing library. SpeexDSP's AEC is older and lower quality.
  - Krisp and Microsoft Teams/Windows Voice Clarity are closed. Krisp has no Linux SDK for end users.
- AEC only matters if the mixer plays far-end audio through speakers. For headset streamers, NS plus a gate is enough. A soundboard that plays into the user's own speakers would need AEC with the soundboard as reference, or to be routed to headphones.

### Gaps
- PESQ/DNSMOS figures for DPDFNet vs DFN3 were not retrieved (paper not fully read). Its license (Ceva) is also unverified.
- No 2025/2026 ICASSP/Interspeech DNS-challenge leaderboard was located in this session. The DNS challenge series appears to have ended after 2023 (unverified).
- Krisp, Microsoft and NVIDIA quality numbers were not retrieved.
- Exact current licenses were not re-verified: DeepFilterNet (MIT/Apache-2.0), RNNoise (BSD-3), GTCRN (MIT?).

## AI real-time voice conversion / voice changers: achievable latency, GPU needs, quality, legal/ethical issues

### Takeaway
The practical open-source landscape splits in two:
- Production voice changers (RVC via w-okada/Applio, Seed-VC real-time): GPU-bound, roughly 150–450 ms end-to-end latency. Fine for streaming and voice chat, unusable for comfortable self-monitoring.
- Research streaming models: algorithmic latency down to 20–60 ms. LLVC (CPU, <20 ms, open, any-to-one) is old but still unique for open low latency. Zero-VC (2026, 20 ms algorithmic, RTF 0.063 on CPU), StreamVC (60 ms), RT-VC (47 ms), DualVC3 (40 ms), MeanVC 2 and StyleStream 2.0 (300 ms chunks) are mostly closed or recent research code.

### Cited Findings
- Seed-VC (Plachtaa; arXiv 2411.09943): zero-shot VC, real-time VC and singing VC, cloning from a 1–30 s reference. The README claims about 300 ms algorithmic delay plus about 100 ms device-side delay for real-time use. Fine-tuning needs as little as 1 utterance per speaker and about 2 minutes on a T4 — [Seed-VC GitHub](https://github.com/Plachtaa/seed-vc)
- Seed-VC real-time on an RTX 3060 Laptop GPU with model seed-uvit-xlsr-tiny (25M params, 22.05 kHz): 10 diffusion steps, block time 0.18 s, crossfade 0.04 s, 2.5 s left context, 0.02 s right context → 430 ms latency, 150 ms inference per chunk. The README strongly recommends a GPU, notes that throughput drops when other GPU tasks such as games run, and says setting CFG to 0 gives about 1.5x speed-up — [Seed-VC GitHub](https://github.com/Plachtaa/seed-vc)
- LLVC (Koe AI, arXiv 2311.00873, Nov 2023, now older): any-to-one VC with under 20 ms latency at 16 kHz, running about 2.8x faster than real time on a consumer CPU. It uses GAN training plus knowledge distillation and is open source (code and weights). In the paper's comparison, No-F0 RVC had 189.8 ms end-to-end latency and RTF 1.114. WVMOS was 3.605 for LLVC vs 2.465 for RVC; Resemblyzer similarity was 0.829 vs 0.846 — [LLVC paper](https://arxiv.org/pdf/2311.00873); [LLVC demo](https://koeai.github.io/llvc-demo/)
- Zero-VC (CUHK-Shenzhen / Amphion, arXiv 2606.20218, Jun 2026): strictly causal, zero-lookahead streaming zero-shot VC that uses speaker anonymization as the perturbation. Algorithmic latency is 20 ms vs DualVC3 40 ms, StreamVC 60 ms and RT-VC 47 ms (inference time excluded). RTF is 0.063 on a Xeon Platinum 8468V CPU, NMOS 3.81±0.07. The authors note that "the majority of highly optimized models (e.g., StreamVC, RT-VC) remain closed-source" — [Zero-VC arXiv](https://arxiv.org/html/2606.20218v1)
- StreamVC (Google, arXiv 2401.03078) is a real-time VC built on a SoundStream-style architecture. It needs a multi-frame window for f0 estimation, which adds about 60 ms of algorithmic lookahead — [HF paper page](https://huggingface.co/papers/2401.03078); [Zero-VC arXiv](https://arxiv.org/html/2606.20218v1)
- RT-VC (Liu et al., ACL 2025 System Demos) is real-time zero-shot VC using speech articulatory coding — [StyleStream 2.0 refs](https://arxiv.org/html/2610.28940v1)
- StyleStream 2.0 (arXiv 2610.28940, Oct 2026) is streaming voice style conversion with 4 sampling steps (vs 12 in v1.0) and 300 ms chunks (vs 600 ms) — [StyleStream 2.0](https://arxiv.org/html/2610.28940v1)
- Other 2025–2026 streaming VC papers: MeanVC 2 ("robust low-latency streaming zero-shot VC", arXiv 2606.09050), SynthVC (end-to-end low-latency streaming VC trained on synthetic data, arXiv 2510.09245), X-VC (zero-shot streaming VC in codec space, arXiv 2604.12456) and DarkStream (real-time speech anonymization, arXiv 2509.04667) — [MeanVC 2](https://arxiv.org/pdf/2606.09050); [SynthVC](https://arxiv.org/abs/2510.09245); [X-VC](https://arxiv.org/html/2604.12456v3); [DarkStream](https://arxiv.org/abs/2509.04667)
- w-okada voice-changer users report needing to make sure RVC uses the GPU correctly while gaming. There are open issues about RTX 50xx support — [w-okada issue #1512](https://github.com/w-okada/voice-changer/issues/1512)
- On Windows, audio driver buffering adds a lot of delay in w-okada: one report cites 180 ms for a 1024-sample chunk via MME — [YouTube: optimizing AI Voice Changer client](https://www.youtube.com/watch?v=dZ_2HELnWJU)

### Inferences
- For a Linux mixer, the realistic integration is to run the VC as an external process (Python/PyTorch, w-okada server, Seed-VC GUI) or as an ONNX model in a worker thread. The mixer then treats it as a high-latency "AI voice" bus. Expect at least 150 ms for RVC-class models and about 400 ms for Seed-VC zero-shot. LLVC-class or Zero-VC-class models are the only options compatible with self-monitoring, but they are any-to-one or research-grade.
- Do not route AI-VC output to the user's own monitor by default. Hearing yourself 200–400 ms late is disorienting; offer "monitor dry, send wet".
- GPU contention with games is a real problem (both Seed-VC and w-okada note it). Prefer CPU-capable models or let users pick the device.
- Legal/ethical, from background knowledge (unverified this session):
  - Cloning a real person's voice without consent can violate right-of-publicity and impersonation laws, e.g. Tennessee's ELVIS Act (2024).
  - EU AI Act Article 50 transparency obligations require disclosure of deepfake audio, applicable from August 2026.
  - Platforms (Twitch, Discord) have impersonation policies.
  - A mixer should ship only consented or synthetic target voices, label AI-converted output, and avoid bundling celebrity RVC models.

### Gaps
- No primary 2025–2026 benchmark comparing RVC v2 / Applio / w-okada end-to-end latency on Linux was found. Commercial Voicemod AI voices were not researched (Windows/macOS only).
- Code/weights availability and licenses for Zero-VC, MeanVC 2, SynthVC and X-VC were not verified.
- Specific legal citations (ELVIS Act, EU AI Act Art. 50, NO FAKES Act status) were not fetched in this session.

## Other "crazy" real-time effects: speech→text→speech, live translation, beat-synced/granular/looper, spatial/binaural, sidechain ducking

### Takeaway
Simultaneous speech-to-speech translation with voice preservation is real and open: Kyutai's Hibiki (Feb 2025) and Hibiki-Zero (Feb 2026). However, it lags speech by about 5–7 seconds, so it is a "translated voice channel" feature, not an effect. ASR→LLM→TTS pipelines have similar multi-second latency. Most other creative effects (granular, looper, HRTF, ducking) are cheap classic DSP.

### Cited Findings
- Hibiki (Kyutai, Feb 2025) is a decoder-only multistream model for simultaneous speech-to-speech and speech-to-text translation, running at a 12.5 Hz frame rate. It is billed as on-device capable. Fr→En results: Hibiki ASR-BLEU 25.9, speaker similarity 0.52, average lag 5.6 s; Hibiki-M (smaller, on-device) ASR-BLEU 26.0, lag 4.9 s. Human ratings: quality 3.78, speaker similarity 3.43, naturalness 3.73 — [Kyutai Hibiki blog](https://kyutai.org/blog/2025-02-10-hibiki/); [arXiv 2502.03382](https://arxiv.org/html/2502.03382v1); [ICML 2025 / PMLR](https://proceedings.mlr.press/v267/labiausse25a.html)
- Hibiki-Zero (Kyutai, Feb 2026) is simultaneous S2ST trained without aligned data. Fr→En: BLEU 30.6, ASR-BLEU 28.7, speaker similarity 61.3, average lag 6.1 s (vs Hibiki 6.8 s on that eval). Es→En: ASR-BLEU 31.5, lag 5.6 s — [Kyutai Hibiki-Zero blog](https://kyutai.org/blog/2026-02-12-hibiki-zero/)
- Kyutai TTS (2025) is a real-time voice-cloning TTS that starts producing audio about 220 ms after receiving text (community report) — [r/LocalLLaMA](https://www.reddit.com/r/LocalLLaMA/comments/1lqycp0/kyutai_tts_is_here_realtime_voicecloning/)
- EasyEffects already includes a convolver (zita-convolver), crossfeed and a crosstalk canceller. These are the building blocks for HRTF/binaural rendering through impulse-response convolution — [EasyEffects README](https://github.com/wwmm/easyeffects)

### Inferences
- "Live translation voice" and "STT→TTS voice replacement" should be designed as an async side-channel with seconds of delay: subtitles plus delayed dubbed audio, not an insert effect. A 220 ms TTS first-audio time plus streaming ASR finalization (often 0.5–2 s, unverified) means sentence-level delays.
- Background knowledge (unverified this session):
  - Sidechain ducking (music ducks under voice) is a compressor with an external sidechain. LSP's sidechain compressors support it, or it can be implemented natively with an envelope follower (zero latency).
  - Binaural/HRTF can use SOFA HRIRs with libmysofa plus partitioned convolution; Steam Audio is free but not open. 3D panning of soundboard sources is cheap.
  - Granular and looper effects are simple to write natively. Beat-synced effects need a tempo source, such as an Ableton Link SDK peer (GPL-2/commercial) or a JACK transport.

### Gaps
- Hibiki license, model size, and GPU requirements were not fetched. SeamlessStreaming (Meta, 2023, older) and newer commercial S2ST (e.g. Google/ElevenLabs/DeepL voice) were not compared.
- No sources were collected for granular/looper/HRTF libraries in this session.

## Inference runtimes for real-time audio and how to run ML safely next to an audio thread

### Takeaway
Don't run neural inference directly in the RT callback. The established pattern (anira, the DFN3 VST3 plugin) is lock-free ring buffers feeding a worker thread or pool. This adds one buffer of latency, which must be reported for compensation. Benchmarks (DAFx26) show ONNX Runtime behaves much better than LibTorch under contention.

### Cited Findings
- anira (arXiv 2506.12665, 2025) is a C++ library for real-time-safe NN inference in audio applications. Backends are ONNX Runtime, LibTorch and TensorFlow Lite. The authors observe that every inference engine shows real-time violations when called naively, which is why anira decouples inference from the audio thread — [anira arXiv](https://arxiv.org/abs/2506.12665); [anira GitHub](https://github.com/anira-project/anira)
- DAFx26 benchmark ("Real-time neural audio on Apple Silicon") compared LibTorch, ONNX Runtime, anira-LibTorch and anira-ONNX RT:
  - Direct LibTorch/ORT add 0 latency but are not RT-safe. anira variants add one buffer of latency and handle contention.
  - With 16 plugin instances, anira-LibTorch had 44,324 LSTM-Large underruns and 14,022 TCN-Large underruns. anira-ONNX RT had zero underruns for all three architectures.
  - The authors conclude that the backend's per-inference cost, not anira's scheduling, decides this.
  - Neural p99 was about 0.06–0.08 ms for small models.
  - Source: [DAFx26 paper 16](https://dafx26.mit.edu/assets/papers/DAFx26_paper_16.pdf)
- Neural audio models are usually stateful (LSTM hidden/cell state, TCN receptive-field buffers), so state has to persist across callbacks — [DAFx26 paper 16](https://dafx26.mit.edu/assets/papers/DAFx26_paper_16.pdf)
- The DeepFilterNet3 VST3/CLAP plugin splits work into `bridge.rs` (callback-side buffering, alignment and fallback), `worker.rs` (worker lifecycle and queues) and `dsp.rs` (latency calculation), plus a persistent resampler — [DeepFilterNet3-VST3](https://github.com/Shuichi346/DeepFilterNet3-VST3)
- DeepFilterNet itself runs its real-time path in Rust, using the `tract` inference engine per its README (unverified this session; the README mentions the Rust framework and LADSPA) — [DeepFilterNet GitHub](https://github.com/rikorose/deepfilternet)

### Inferences
- Recommended architecture for the mixer:
  - The RT thread does only DSP plus lock-free SPSC ring-buffer push/pop.
  - Each ML node owns a worker thread (SCHED_FIFO at lower priority than the audio thread, or a niced normal thread). The worker pulls fixed model-sized frames (10 ms for RNNoise, 10 ms hop / 20 ms window for DFN, 16 ms for GTCRN).
  - The node reports `frame + one buffer` latency to the graph so dry/wet and video sync can be compensated.
  - On a deadline miss, output dry or attenuated audio (the "fallback" pattern) instead of glitching.
- Runtime choice for Linux:
  - ONNX Runtime (C API, CPU EP; CUDA/TensorRT EP for GPU VC) for general models.
  - tract (pure Rust, no deps) for small streaming models like DFN/GTCRN.
  - Skip LibTorch unless a model only exists in TorchScript.
  - TensorRT only for heavy GPU VC models.
  - RTNeural (header-only C++) suits tiny LSTM/GRU/conv models, e.g. amp-sim-style distortion (background knowledge, unverified).
- Python-based VC (RVC/Seed-VC) is best kept out of process: communicate via PipeWire nodes or shared memory and treat it as an external device with large latency.

### Gaps
- No Linux/x86-specific contention benchmark was found (the DAFx26 study is Apple Silicon). Results may differ with x86 ORT and MKL.
- tract vs ORT performance for DFN/GTCRN on x86 was not found.

## Latency budgets: acceptable total latency for voice chat vs self-monitoring

### Takeaway
For voice chat, ITU-T G.114 says one-way mouth-to-ear delay under 150 ms is acceptable for most applications. Network and codec already use most of that, so a local effects chain should add only tens of ms. That rules out about 400 ms zero-shot VC for conversational use, though such delays are tolerable for one-way streaming. For self-monitoring (hearing yourself), the budget is far tighter, roughly under 10–20 ms. Practically, AI denoise (20 ms) is borderline for monitoring, and AI VC is not usable for monitoring.

### Cited Findings
- ITU-T G.114: keeping one-way delay below 150 ms means most applications are not significantly affected. The 1996 version explicitly bands 0–150 ms as "acceptable for most user applications", noting some highly interactive applications may degrade even within that range — [ITU-T G.114 (05/2003)](https://www.itu.int/rec/dologin_pub.asp?lang=e&id=T-REC-G.114-200305-I!!PDF-E); [ITU-T G.114 (02/96)](https://www.itu.int/rec/dologin_pub.asp?lang=e&id=T-REC-G.114-199602-S!!PDF-E&type=items)
- In networked music performance studies, musicians tolerated more delay than previously thought — [ResearchGate: Audio Delay in Web Conference Tools](https://www.researchgate.net/publication/364109175_Audio_Delay_in_Web_Conference_Tools)
- Measured or claimed per-component latencies (all from sources cited above):

| Component | Latency |
| --- | --- |
| DeepFilterNet LADSPA | ≥20 ms + host buffer |
| NVIDIA AFX | 10 ms frames |
| GTCRN stream | 16 ms chunks |
| LLVC | <20 ms |
| Zero-VC | 20 ms algorithmic |
| DualVC3 | 40 ms |
| RT-VC | 47 ms |
| StreamVC | 60 ms |
| RVC (no-F0, per LLVC paper) | ~190 ms end-to-end |
| Seed-VC RT | ~430 ms on RTX 3060 Laptop |
| Rubber Band pitch shift | ~25 ms |
| Hibiki S2ST | 4.9–6.8 s average lag |

### Inferences
- Suggested budgets for the mixer design:
  - (a) Self-monitor path: target 10 ms or less total round-trip (PipeWire quantum 64–128 at 48 kHz ≈ 1.3–2.7 ms per period). Exclude ML nodes or allow only RNNoise-class ones, and offer "monitor pre-AI".
  - (b) Chat/stream send path: local processing at 50 ms or less with NS + classic chain + pitch; up to about 200 ms is acceptable when the user enables an AI voice changer.
  - (c) Translation/TTS: asynchronous, seconds.
- Background knowledge (unverified this session): self-monitoring studies commonly put audibility thresholds around 5–10 ms for singers on in-ears, and 20–30 ms is distracting for speech. Delayed auditory feedback around 200 ms disrupts speech fluency (this is the classic DAF effect).
- Latency figures in papers are often algorithmic only. Real end-to-end = algorithmic + inference + host buffers (PipeWire quantum, Bluetooth, driver) + any resampling (e.g. 48→16 kHz for GTCRN/LLVC).

### Gaps
- No primary 2025–2026 study on self-monitoring latency thresholds for speech was retrieved in this session. The numbers above are unverified background knowledge.
- No measured PipeWire filter-chain end-to-end figures for DFN/RNNoise were found.
