# Building a Custom Real-Time Audio Mixer / Soundboard / Virtual Mic App (Linux/PipeWire first), state as of Dec 2026

Notes on sources: crate versions and dates come from the crates.io registry and GitHub release data, pulled 2026-12-02. Claims marked "(background, not re-verified this session)" come from well-known canonical docs or repos that I did not re-fetch in this session. Treat them as likely correct but check them before relying on them.

## 1. Language/framework options and their audio ecosystems; which is most recommended for new projects in 2026?

### Takeaway
For a new Linux-first app that has to create its own PipeWire virtual mic, Rust is the strongest choice in late 2026. The core crates are all maintained: pipewire-rs 0.10, cpal 0.18 (which now has a native PipeWire backend), rtrb/ringbuf, rubato 5, symphonia 0.6, kira 0.12, clack 0.2 and livi 0.9. Two exceptions: nih-plug is in maintenance mode (nice-plug is the community fork), and dasp has not been released since 2020. C++ is the main alternative. Use JUCE 9 if you want one framework for UI, devices and plugin hosting (AGPLv3 or commercial licence). Use miniaudio for a small permissive engine. Python and Go are fine for orchestration but should not run the audio callback.

### Cited Findings
**Rust: crate status (crates.io, Dec 2026)**
- **pipewire** (pipewire-rs) 0.10.1, updated 2026-08-19, about 2.47M downloads in the last 90 days. The repo is on freedesktop GitLab. — [crates.io: pipewire](https://crates.io/crates/pipewire)
- The current pipewire-rs API uses `MainLoopBox`/`ContextBox` and Rc smart-pointer variants (`MainLoopRc`, `ContextRc`, `connect_rc`). This is a newer API shape than older tutorials show. — [pipewire-rs docs](https://pipewire.pages.freedesktop.org/pipewire-rs/pipewire/)
- **cpal** 0.18.2, released 2026-08-16. — [crates.io: cpal](https://crates.io/crates/cpal); [GitHub release v0.18.2](https://github.com/RustAudio/cpal/releases)
- cpal 0.18 (June 2026) added native PipeWire and PulseAudio backends. When several backends are compiled in, cpal picks one at runtime in this order: PipeWire > PulseAudio > ALSA. — [cpal releases](https://github.com/rustaudio/cpal/releases); [r/rust announcement](https://www.reddit.com/r/rust/comments/1tzhn42/cpal_018_is_out_native_pipewire_pulseaudio/)
- Other cpal 0.18 changes: a unified error API; accurate timestamps on every backend for A/V sync; a 48 kHz default sample rate; buffer-size query methods; and streams that need an explicit `play()`. Plans for v0.19 include a duplex stream API. — [query.rs summary of the announcement](https://query.rs/posts/2026-06-07/1tzhn42/cpal-0-18-is-out-native-pipewire-and-pulseaudio-unified-errors-and-accurate-time)
- In 0.18.2, xruns are reported as `ErrorKind::Xrun` on PipeWire, CoreAudio, AAudio and WASAPI capture. `realtime` scheduling on Linux does nothing without the `realtime-dbus` feature. — [cpal v0.18.2 release notes](https://github.com/RustAudio/cpal/releases)
- cpal's UPGRADING.md already describes a v0.19 migration (for example, `NullHost` is removed), so the API is still changing. — [cpal UPGRADING.md](https://github.com/RustAudio/cpal/blob/master/UPGRADING.md)
- **rtrb** 0.4.1, updated 2026-10-25: "A realtime-safe single-producer single-consumer ring buffer". — [crates.io: rtrb](https://crates.io/crates/rtrb)
- **ringbuf** 0.6.0, updated 2026-10-30: "Lock-free SPSC FIFO ring buffer with direct access to inner data". — [crates.io: ringbuf](https://crates.io/crates/ringbuf)
- **rubato** 5.1.0, updated 2026-11-12: "Asynchronous resampling library intended for audio data". — [crates.io: rubato](https://crates.io/crates/rubato)
- **symphonia** 0.6.1, updated 2026-08-13: "Pure Rust media container and audio decoding library". — [crates.io: symphonia](https://crates.io/crates/symphonia)
- **kira** 0.12.6, updated 2026-10-28: "Expressive audio library for games". — [crates.io: kira](https://crates.io/crates/kira)
- **fundsp** 0.23.0, updated 2026-01-07: "Audio processing and synthesis library". — [crates.io: fundsp](https://crates.io/crates/fundsp)
- **livi** 0.9.0 (LV2 hosting), updated 2026-10-25. It is a small project, with about 1.9k downloads in the last 90 days. — [crates.io: livi](https://crates.io/crates/livi)
- **dasp** 0.11.0. Its last update was **2020-05-29**, so it is effectively unmaintained, although it still has about 1M recent downloads as a transitive dependency. — [crates.io: dasp](https://crates.io/crates/dasp)
- **clack** (CLAP host and plugin bindings) v0.2 "Embracing re-entrancy", released 2026-09-12. Host and plugin main-thread methods now take shared `&` references, and this is a breaking change. — [clack GitHub release](https://github.com/prokopyl/clack)
- **nih-plug**: its README says "NIH-plug the plugin framework is currently in maintenance mode". — [nih-plug GitHub](https://github.com/robbert-vdh/nih-plug)
- A third-party 2026 ranking says nih-plug entered maintenance mode in May 2026 and that **nice-plug** is the community fork. nice-plug builds VST3, CLAP and standalone apps. — [Sonore blog, "best audio plugin frameworks of 2026"](https://sonore.dev/blog/best-audio-plugin-frameworks-2026/)
- nice-plug lives at codeberg.org/RustAudio/nice-plug. It is active, with commits in Oct 2026, a 0.4 getting-started guide and an iced_audio_widget example. — [nice-plug on Codeberg](https://codeberg.org/RustAudio/nice-plug)
- There is another Rust plugin framework, **truce**, with a stable release announced on r/rust. — [r/rust: truce stable release](https://www.reddit.com/r/rust/comments/1tdi4ip/stable_release_of_truce_audiomidi_plugin/)

**C/C++**
- **JUCE 9** is out; the latest tag is 9.0.6, dated 2026-11-19. Notes for that release include AAX SDK 2.10 and fixes for input-only WASAPI. — [JUCE GitHub releases](https://github.com/juce-framework/JUCE)
- JUCE 9 kept pricing and the EULA identical to JUCE 8, and JUCE 8 subscriptions were upgraded automatically. — [JUCE forum: JUCE 9 is available](https://forum.juce.com/t/juce-9-is-available-now/69175); [KVR](https://www.kvraudio.com/news/juce-9-now-available-67802); [JUCE forum: no pricing or EULA changes](https://forum.juce.com/t/juce-9-no-pricing-or-eula-changes/69000)
- The JUCE modules are dual-licensed under AGPLv3 and a commercial licence. — [JUCE LICENSE.md](https://github.com/juce-framework/JUCE/blob/master/LICENSE.md)
- **miniaudio** 0.11.26 was released 2026-10-31 and is actively maintained. Recent fixes cover volume-smoothing glitches, a race when changing sound volume, and a ring-buffer overflow in duplex processing with resampling. — [miniaudio GitHub release](https://github.com/mackron/miniaudio)
- I could not get iPlug2 release status: the GitHub "latest release" lookup returned none. — [iPlug2 GitHub](https://github.com/iPlug2/iPlug2)

**Real projects as evidence of language choice**
- PipeWire Soundpad (PWSP) is written in Rust and was active in Dec 2026 (v1.18.0, Nov 2026). It is split into a daemon, a CLI, an egui GUI and a lib, and uses rodio plus symphonia for decoding, including Opus. — [PWSP GitHub](https://github.com/arabianq/pipewire-soundpad)
- Sonusmix, a PipeWire routing tool, is written in Rust; its repo is tagged gtk4, pipewire and rust. — [Sonusmix on Codeberg](https://codeberg.org/sonusmix/sonusmix)
- EasyEffects has a C++ core. Version 8.0 rewrote the UI from GTK4 to Qt/QML/Kirigami. — [Phoronix](https://www.phoronix.com/news/EasyEffects-8.0); [EasyEffects GitHub](https://github.com/wwmm/easyeffects)
- pulsemeeter is a Python app that routes PulseAudio/PipeWire. v2.2.0 was released 2026-07-25. — [pulsemeeter GitHub](https://github.com/theRealCarneiro/pulsemeeter)
- GoXLR Utility (Rust) v1.2.4 was released 2026-02-23. — [goxlr-utility GitHub](https://github.com/GoXLR-on-Linux/goxlr-utility)

### Inferences
- **Recommendation for this project: Rust.** pipewire-rs is the only maintained high-level binding for building a custom `Audio/Source` node with `pw_stream` or `pw_filter` (see Q5). cpal 0.18's PipeWire backend is enough for ordinary device I/O, such as monitoring to headphones. However, cpal works at the level of device streams and is unlikely to let you declare an arbitrary virtual source node with custom `media.class` and properties, so the virtual mic itself should use pipewire-rs directly.
- **Choosing a playback engine:** kira gives you mixer tracks, tweens and clip handles out of the box, and is a good fit for a soundboard if you are willing to drive kira's renderer from your own PipeWire callback. Hand-rolling an engine on rtrb + symphonia + rubato gives you full control.
- **Choosing a DSP library:** fundsp suits effect graphs. Avoid dasp in new code; write sample-format conversion yourself or use the helpers in cpal or symphonia.
- **Hosting plugins:** clack is the most actively evolving CLAP host crate. livi exists for LV2 but has a tiny user base. Hosting VST3 from Rust is still awkward; see the gap below.
- **When C++ is the better fit:** JUCE 9 is the most complete single-framework option (devices, UI, plugin hosting for VST3/LV2/CLAP, DSP). It is heavier, its AGPL/commercial licence matters if you distribute closed source, and it has no built-in way to create a PipeWire virtual source, so you would still call libpipewire directly. miniaudio is a lighter permissive option, with a node graph and decoding included.
- **Go, Python and Zig:** Go's garbage collector and goroutine scheduler, and Python's GIL and allocator, make bounded-time callbacks unreliable. pulsemeeter shows that Python works well when it only orchestrates PipeWire and does no DSP itself. Zig is real-time-friendly (no hidden allocation, C ABI) but has a thin audio ecosystem; you would call libpipewire through its C import.

### Gaps
- I found no hard survey data on what is "most popular" for new audio apps in 2026. The recommendation rests on ecosystem health (release dates and download counts) and on what the reference projects use.
- I did not verify the status of iPlug2, PortAudio, RtAudio, libsndfile or Faust releases in this session.
- Not checked: whether a maintained Rust VST3 *host* crate exists in 2026 (vst3-sys/vst3 bindings).
- Not checked: whether symphonia 0.6 decodes Opus natively. PWSP claims Opus support, but this may come from another decoder layer.
- I found no Zig-specific audio library survey.

## 2. Real-time audio programming rules and key references

### Takeaway
The rules have not changed: in the audio callback, do no allocation, locking, I/O, syscalls or unbounded work. Talk to other threads through lock-free SPSC queues and atomics. Clang 20's RealtimeSanitizer (`-fsanitize=realtime` with `[[clang::nonblocking]]`) now finds violations automatically, and a standalone runtime exists for other compilers.

### Cited Findings
- Ross Bencina's "Real-time audio programming 101: time waits for nothing" (2011) is still the canonical reference. Its principles apply to JACK, ALSA, CoreAudio, WASAPI, PortAudio and RtAudio alike: avoid locks, memory allocation, blocking I/O and unbounded algorithms in the audio callback. In the comments, Bencina points to priority inversion as the danger with mutexes and to memory barriers as essential for lock-free code. — [rossbencina.com](http://www.rossbencina.com/code/real-time-audio-programming-101-time-waits-for-nothing); [Adafruit summary](https://blog.adafruit.com/2024/07/15/real-time-audio-programming-101-time-waits-for-nothing/)
- The article's comments also suggest streaming large files by decoding ahead into a buffer on another thread, never in the callback. — [rossbencina.com comments](http://www.rossbencina.com/code/real-time-audio-programming-101-time-waits-for-nothing)
- **RealtimeSanitizer (RTSan)** ships in Clang 20. You mark functions `[[clang::nonblocking]]` and compile with `-fsanitize=realtime`. At run time it reports malloc, `std::vector::resize`, locks and other blocking calls made in a real-time context. You can mark your own functions `[[clang::blocking]]`, and `__rtsan::ScopedDisabler` or `__rtsan_disable()`/`__rtsan_enable()` turn it off for a scope. — [Clang RTSan docs](https://clang.llvm.org/docs/RealtimeSanitizer.html); [Clang 20.1.0 docs](https://releases.llvm.org/20.1.0/tools/clang/docs/RealtimeSanitizer.html)
- RTSan shares the `[[clang::nonblocking]]` attribute with Clang's compile-time Function Effect Analysis, so the same annotations give static and dynamic checking. — [Clang 20.1.0 RTSan docs](https://releases.llvm.org/20.1.0/tools/clang/docs/RealtimeSanitizer.html)
- An **RTSan standalone** runtime works with compilers other than Clang 20 through `__rtsan::Initialize()` and `__rtsan::ScopedSanitizeRealtime`. It is published at the realtime-sanitizer/rtsan hub, which also collects related tooling. — [github.com/realtime-sanitizer/rtsan](https://github.com/realtime-sanitizer/rtsan)
- Practitioner write-ups on RTSan for audio-thread checking: [cppdoctor blog](https://www.cppdoctor.com/blog/realtime-sanitizer); [pbTechLab](https://pbtechlab.com/realtime-sanitizer-audio-thread-notes/?lang=en)
- The Rust SPSC primitives are rtrb ("realtime-safe SPSC ring buffer") and ringbuf ("lock-free SPSC FIFO"), and both were maintained in Oct 2026. — [rtrb](https://crates.io/crates/rtrb); [ringbuf](https://crates.io/crates/ringbuf)
- cpal on Linux needs the `realtime-dbus` feature to raise the audio thread's priority (through rtkit); `realtime` alone does nothing. — [cpal v0.18.2 release notes](https://github.com/RustAudio/cpal/releases)

### Inferences
- **Suggested architecture:**
  - Control thread(s) (UI, hotkeys, IPC) send commands through an rtrb queue: PlayClip(id, handle to pre-decoded Arc buffer), SetGain, Stop, ChokeGroup.
  - The audio thread drains the queue at the start of each quantum and applies changes with per-block parameter smoothing.
  - Meters and playhead positions return through a second SPSC queue or atomics (store an `f32` as `AtomicU32` bits).
  - Freed buffers go back to a non-RT "garbage" thread through a third queue, so `Arc` drops never run on the audio thread. This is the usual pattern, also used by basedrop and the triple-buffer crate in the Rust ecosystem.
- **Denormals:** set FTZ/DAZ (MXCSR) at the start of the audio callback on x86, or add a tiny DC offset in feedback paths (IIR, reverb tails).
- **Block size:** in PipeWire it is the graph quantum. It can change at run time, typically 256–1024 at 48 kHz, so the DSP must handle variable `n_samples` up to a preallocated maximum.
- **Rust RTSan:** a Rust binding to the standalone runtime (an rtsan-standalone crate) appears to exist under the realtime-sanitizer org, but I did not confirm it this session.
- **Talks:** Timur Doumler's talks (ADC and CppCon "C++ in the Audio Industry" and "Real-time 101", with David Rowland) are standard references, but I did not fetch them this session.

### Gaps
- I did not retrieve specific timur doumler or ADC talk URLs or dates this session.
- I did not confirm the existence or maturity of Rust RTSan bindings, or of the `assert_no_alloc` crate's status.
- I found no authoritative 2026 source on PipeWire's default quantum or its quantum ranges; see the PipeWire docs.

## 3. Soundboard engine specifics: decoding, preloading vs streaming, resampling, loudness, polyphony, fades/loops/choke

### Takeaway
Decode and resample clips off the audio thread, ideally to the graph rate (48 kHz) at load time, and cache them as `Arc<[f32]>`. The audio thread then only mixes, applies gain and fades, and loops. Stream only long files, through a decoder thread feeding a ring buffer. rubato and symphonia (Rust) or miniaudio (C) cover decoding and resampling. Loudness normalization (EBU R128 / LUFS) should be computed once per clip and stored as a gain offset.

### Cited Findings
- PWSP uses rodio plus symphonia for decoding ("broad audio support… including Opus"). It keeps two independent streams, one for the virtual mic and one for monitoring, each with its own volume, and it supports per-sound `--volume` on play. — [PWSP GitHub](https://github.com/arabianq/pipewire-soundpad)
- PWSP's own README correction is instructive. Audio goes through rodio, so the node appears as `alsa_playback.pwsp-daemon`. The PipeWire API is used only for the graph (virtual mic, device discovery, links), and the README admits that "direct PipeWire API for lowest latency" was an overstatement. — [PWSP GitHub, README commit message](https://github.com/arabianq/pipewire-soundpad)
- rubato 5.1.0 (Nov 2026) is an asynchronous (arbitrary-ratio) resampler. — [crates.io: rubato](https://crates.io/crates/rubato)
- symphonia 0.6.1 (Aug 2026) is a pure-Rust container and codec decoder. — [crates.io: symphonia](https://crates.io/crates/symphonia)
- kira 0.12.6 (Oct 2026) is a game audio library ("expressive"); it offers static and streaming sounds, mixer tracks, tweens/fades and clocks (feature list from background knowledge). — [crates.io: kira](https://crates.io/crates/kira); [kira GitHub](https://github.com/tesselode/kira)
- miniaudio 0.11.26 fixed bugs in `ma_sound` (sound ends being cut off), in volume smoothing, and in scheduled node start times. This shows its high-level sound and node-graph API is in active use and being hardened. — [miniaudio release notes](https://github.com/mackron/miniaudio)

### Inferences
- **Preload vs stream:** soundboard clips are usually short (under 30 s). At 48 kHz stereo f32, one minute is about 23 MB, so preloading fully decoded PCM is fine for typical libraries. Stream anything over N minutes (music beds) from a decoder thread into an rtrb buffer holding about 0.5–2 s.
- **Resampling:** resample at load time to the current graph rate. If the graph rate changes (PipeWire can renegotiate), re-render the cache in the background. If you want rate-independent playback without a re-render, run a real-time resampler per voice; rubato's fixed-in/fixed-out modes allocate up front and can process in the callback.
- **Loudness:** on import, compute integrated LUFS (for example with the ebur128 crate or libebur128) and store `gain_db = target − measured`, applied per voice.
- **Voice model:** a fixed-capacity voice pool (no allocation). Each voice holds clip, position, gain, pan, loop region, fade state and choke group. Playing a clip in a choke group fades out the other voices in that group over about 5–20 ms to avoid clicks. Use a "retrigger" policy per pad: restart, overlap (polyphony) or toggle.
- **Ducking and limiting:** always place a short-lookahead true-peak limiter on the virtual-mic bus, because summing a mic and clips easily clips.

### Gaps
- I did not verify which formats symphonia 0.6 decodes natively (MP3/AAC/FLAC/Vorbis/WAV are known from earlier releases; Opus is unclear).
- I did not check the status of libsamplerate, soxr or r8brain releases in 2026, or of Rust bindings to them (`samplerate`, `soxr` crates).
- I did not verify the status of the ebur128 crate.

## 4. Mixer graph design: buses, sends, ducking, metering, plugin hosting in-app vs PipeWire filter-chain

### Takeaway
Keep a simple fixed topology inside one process: input strips, a clips bus, a monitor bus and a virtual-mic bus. Run it as a single DSP callback, with sends implemented as gain matrices and ducking as a sidechain envelope. For effects, you can host CLAP/LV2 in-app with clack or livi (or JUCE), or you can delegate to PipeWire's filter-chain module. filter-chain already supports LADSPA, LV2 and built-in filters and can expose virtual sources and sinks.

### Cited Findings
- PipeWire's filter-chain module (docs for PipeWire 1.6.12) builds processing graphs from LADSPA, LV2 and built-in filters, such as mixers and equalizers. Its docs include example configurations for virtual sources and sinks. — [PipeWire filter-chain docs](https://docs.pipewire.org/page_module_filter_chain.html)
- PipeWire also documents an example filter module meant as a starting point for custom filters. — [PipeWire Example Filter](https://docs.pipewire.org/page_module_example_filter.html)
- EasyEffects (formerly PulseEffects) is a layered architecture: PipeWire at the base, a C++ core that manages pipelines and plugins, and the UI on top. It moved from GStreamer to native PipeWire with the GTK4 rename, then to Qt/QML/Kirigami in 8.0. — [EasyEffects GitHub](https://github.com/wwmm/easyeffects); [zread overview](https://zread.ai/wwmm/easyeffects/PKGBUILD_AUR); [Phoronix EasyEffects 8.0](https://www.phoronix.com/news/EasyEffects-8.0)
- clack v0.2 (Sept 2026) supports re-entrant host and plugin calls on the main thread, which CLAP hosting needs. — [clack](https://github.com/prokopyl/clack)
- livi 0.9.0 (Oct 2026) hosts LV2 plugins from Rust. — [crates.io: livi](https://crates.io/crates/livi)

### Inferences
- **In-app DSP vs filter-chain:**
  - In-app DSP gives sample-accurate ducking, a single place for metering, no extra graph latency, and portability beyond Linux. The costs are plugin-hosting complexity and plugin UIs (CLAP GUI embedding, and X11 vs Wayland issues for LV2 UIs).
  - Delegating to filter-chain gives effects without hosting code, run in PipeWire's RT thread. The costs: configuration is static-ish (you reload a module to change the graph), your UI cannot easily see meters, and the setup is Linux-only.
  - A hybrid works well: built-in DSP for gain, ducking, limiting and metering in the app, plus optional user effects through filter-chain or EasyEffects on the user's side.
- **Metering:** compute per-block peak and RMS on the audio thread and push them into an SPSC queue or atomics. Compute short-term or momentary LUFS on a non-RT thread from a copied ring buffer, because K-weighting plus 400 ms windows is cheap but needs state.
- **Ducking:** run an envelope follower on the mic strip that sets the gain-reduction target for the clips bus (or the reverse, depending on the "talk over music" design), with attack and release in the 5–300 ms range.

### Gaps
- I did not fetch EasyEffects' source to confirm that it currently uses one `pw_filter` node per effect, or how it hosts LV2 (lilv) and LADSPA.
- I did not check whether WirePlumber can hot-swap filter-chain graphs at run time without recreating nodes.

## 5. Two Linux architectures: (a) app is a PipeWire client with its own virtual source; (b) app orchestrates the PipeWire graph

### Takeaway
Most current soundboards are hybrids. Linux Soundboard and PWSP create a virtual mic node and do their own linking; PWSP's node is a `support.null-audio-sink`, and its audio is played by a normal client. Routing tools such as Sonusmix and pulsemeeter are pure orchestrators (b). EasyEffects is the clearest example of (a): it does its own DSP inside PipeWire nodes. For a mixer with ducking and precise timing, (a) is preferable: one `pw_filter` or `pw_stream` with `media.class=Audio/Source`, all mixing done internally.

### Cited Findings
- **PWSP**: "PWSP creates a `support.null-audio-sink` node itself"; "The PipeWire API is used for the graph — the virtual mic, device discovery, links — while audio goes through rodio" (the node appears as `alsa_playback.pwsp-daemon`). It runs as a daemon, a CLI and an egui GUI. — [PWSP GitHub](https://github.com/arabianq/pipewire-soundpad)
- **Linux Soundboard** (Reddit 2026) creates a virtual microphone called `Linux_Soundboard_Mic` that you select in Discord, games or OBS. Its listed features are PipeWire, Wayland hotkeys and microphone mixing. — [r/linux_gaming post](https://www.reddit.com/r/linux_gaming/comments/1uuq5xv/i_made_a_native_linux_soundboard_for_discord/)
- Another project, Virtual Mic Soundboard, also routes audio through a PipeWire virtual mic. — [antimassv.github.io/virtual-mic-soundboard](https://antimassv.github.io/virtual-mic-soundboard/)
- **Soundux** used "PulseAudio modules or PipeWire linking". Its last release was v0.2.7 on **2021-06-04**, so it is effectively unmaintained; it was C++ with a web-based UI. — [Soundux GitHub](https://github.com/Soundux/Soundux); [linuxlinks](https://www.linuxlinks.com/best-free-open-source-linux-soundboards/)
- A Steam forum user recommends PWSP as the Soundux replacement. — [Steam discussion](https://steamcommunity.com/app/221410/discussions/0/657108053777410398/)
- **Sonusmix**: "Next-gen PipeWire audio routing tool". It creates and manages virtual devices, controls volume, routes applications and keeps routing setups. — [Sonusmix Codeberg](https://codeberg.org/sonusmix/sonusmix); [linuxlinks](https://www.linuxlinks.com/sonusmix-gtk-audio-routing-device-management/); [Sonusmix book](https://book.sonusmix.org/)
- **pulsemeeter** v2.2.0 (July 2026) is a Voicemeeter-style router; it hides per-route volumes from system mixer menus. — [pulsemeeter release](https://github.com/theRealCarneiro/pulsemeeter)
- PipeWire streams are for exchanging data with the server. For nodes with multiple inputs and outputs, use filters (`pw_filter`). — [PipeWire Streams docs](https://docs.pipewire.org/page_streams.html)

### Inferences
- **Approach (a), app owns the DSP and the virtual source.** Create a `pw_filter` with input ports for the mic, playback ports for monitoring if you want, and output ports. Alternatively, create a `pw_stream` with `media.class = "Audio/Source"` (and `node.virtual = true`) so that Discord or OBS see it as a microphone. The process callback runs in PipeWire's data thread, so all of Q2's rules apply.
  - Pros: sample-accurate mixing and ducking, one latency quantum, metering inside the app, and no dependence on loading modules.
  - Cons: you must handle the session-manager policy, that is, whether WirePlumber auto-links your mic input. Request a target with `target.object` or link explicitly. You must also handle quantum and rate changes.
  - The PipeWire repo's `src/examples` (e.g. `audio-src`, `audio-dsp-filter`, `audio-capture`) are the canonical starting points (background, not re-verified this session).
- **Approach (b), orchestrator.** Create a null sink or loopback through `pw-cli`/`pactl load-module`, or through WirePlumber Lua/SPA-JSON configuration. Play clips as normal streams into that sink, and link the mic and the sink monitor into a loopback whose capture side is the virtual source.
  - Pros: little or no DSP code, and Python or Go are acceptable.
  - Cons: mixing happens across several nodes, ducking is hard, created objects can leak or persist if the app crashes, behaviour depends on the WirePlumber version and policy, and Flatpak sandboxing complicates module loading.
- **Recommended for this project:** approach (a) for the audio core, borrowing (b)-style linking only to auto-connect the physical mic and the monitor output. PWSP's hybrid of rodio plus a null sink is simpler, but it gives up control over latency and mixing.

### Gaps
- I did not fetch PipeWire's `src/examples` directory listing to confirm current example names for the 1.6.x series.
- I did not verify how WirePlumber 0.5+ policy treats app-created `Audio/Source` nodes (for example, whether they can become the default source).

## 6. UI options, global hotkeys on Wayland, MIDI, Stream Deck, OSC

### Takeaway
Run a headless daemon (the audio engine) and attach the UI over IPC. PWSP's daemon/CLI/GUI split is a good model, and it lets a CLI, a Stream Deck plugin, MIDI or OSC drive the same engine. For the GUI on Linux, egui is the quickest, Qt/QML or Kirigami matches EasyEffects, GTK4/libadwaita suits GNOME, and Tauri or a web UI is the most flexible. For global hotkeys on Wayland, use the XDG GlobalShortcuts portal (GNOME 48+, KDE 5.27+). The evdev fallback needs the user to be in the `input` group.

### Cited Findings
- PWSP: the GUI is built with egui and supports Wayland and X11. Global hotkeys are "powered by evdev", which "need read access to /dev/input, i.e. membership in the `input` group… the failure is silent". — [PWSP GitHub](https://github.com/arabianq/pipewire-soundpad)
- The XDG GlobalShortcuts portal is supported by GNOME 48+ and KDE Plasma 5.27+. — [flashjot issue #20](https://github.com/mftnakrsu/flashjot/issues/20)
- Community advice: the portal is "the most widely supported, and only method supported by GNOME". — [r/linuxquestions](https://www.reddit.com/r/linuxquestions/comments/1xvsas4/is_the_globalshortcuts_portal_the_right_way_to_do/)
- GNOME 50 supports the GlobalShortcuts portal for push-to-talk-style hotkeys. — [fosslinux GNOME 50 guide](https://www.fosslinux.com/156982/wayland-only-survival-guide-running-x11-legacy-apps-on-gnome-50-tokyo.htm)
- OBS users have requested GlobalShortcuts portal support, noting that GNOME, KDE and Hyprland now have it. — [OBS ideas](https://ideas.obsproject.com/posts/2066/implement-globalshortcuts-portal)
- EasyEffects 8.0 moved to Qt/QML/Kirigami. — [Phoronix](https://www.phoronix.com/news/EasyEffects-8.0); [r/linux](https://www.reddit.com/r/linux/comments/1otszxc/easyeffects_80_released_in_porting_from_gtk4_to/)
- Sonusmix uses GTK4 (repo topic). — [Sonusmix Codeberg](https://codeberg.org/sonusmix/sonusmix)
- Linux Soundboard advertises Wayland hotkeys. — [r/linux_gaming](https://www.reddit.com/r/linux_gaming/comments/1uuq5xv/i_made_a_native_linux_soundboard_for_discord/)
- GoXLR Utility is a Rust daemon with a tray icon (SNI) on Linux. It is a reference for the daemon + tray + separate UI pattern; its web UI is served by the daemon (background, not re-verified this session). — [goxlr-utility v1.2.4](https://github.com/GoXLR-on-Linux/goxlr-utility)
- nice-plug ships an `iced_audio_widget` example, which shows that iced is used for audio UIs in Rust. — [nice-plug Codeberg](https://codeberg.org/RustAudio/nice-plug)

### Inferences
- **Hotkey strategy:** use the portal first (through the ashpd crate in Rust, background). Offer evdev as an opt-in fallback for compositors without the portal or for "hold-to-play" key-up semantics; the portal reports activation and deactivation, but check the compositor's behaviour. Always provide a CLI or D-Bus method so users can bind compositor-level shortcuts to commands.
- **MIDI:** midir (Rust) or ALSA sequencer and JACK/PipeWire MIDI ports.
- **Stream Deck:** on Linux, use OpenDeck, StreamController or streamdeck-ui and have them call the app's CLI, D-Bus or HTTP API. This is easier than talking HID directly.
- **OSC:** the rosc crate over UDP. These choices are standard ecosystem options but were not verified this session.
- **GUI choice:**
  - egui: fastest to build, but immediate mode means continuous redraw for meters (fine).
  - Slint or iced: retained-mode, more polished results.
  - Tauri: web UI, easy to restyle, but WebKitGTK on Linux adds size and occasional rendering issues.
  - For a daemon architecture, a websocket UI also enables remote control from a phone.

### Gaps
- I did not verify the current status of the ashpd, midir, rosc, Slint, iced or Tauri releases.
- I did not verify whether GNOME's portal implementation supports key-release (deactivated) signals, which push-to-talk needs.
- No Stream Deck Linux project status was checked.

## 7. Cross-platform virtual device creation: Windows and macOS

### Takeaway
Linux is easy because PipeWire nodes are just userspace. Windows still requires a kernel-mode (WDM/AVStream, Sysvad-based) virtual audio driver, with code signing. The open-source VirtualDrivers/Virtual-Audio-Driver (MIT, Sysvad-based, signed via SignPath) is the most practical base; otherwise depend on VB-Cable. On macOS a user-space AudioServerPlugIn (BlackHole, libASPL) creates virtual devices without a kernel extension. Core Audio process taps (`AudioHardwareCreateProcessTap` plus an aggregate device) can capture app audio but do not create a virtual mic.

### Cited Findings
- **Windows:** VirtualDrivers/Virtual-Audio-Driver adds a virtual speaker output and a virtual microphone input on Windows 10/11. — [GitHub](https://github.com/VirtualDrivers/Virtual-Audio-Driver)
  - It is built with the WDK on Microsoft's **Sysvad** audio sample, is MIT-licensed, and release 25.7.14 is code-signed through **SignPath**. — [PyroSoft page](https://pyrosoft.pro/software/virtual-audio-driver)
- People are asking on Microsoft Q&A in 2026 how to submit a virtual audio driver to the Microsoft Store and are getting conflicting answers, which shows the distribution and signing path is still unclear for indie developers. — [Microsoft Q&A](https://learn.microsoft.com/en-us/answers/questions/5688020/how-to-submit-a-virtual-audio-driver-to-microsoft)
- VB-Audio's virtual drivers had a 2026 denial-of-service CVE (CVE-2026-23762). — [SentinelOne](https://www.sentinelone.com/vulnerability-database/cve-2026-23762/)
- Soundux on Windows relied on VB-Cable and could detect and auto-configure it. — [Soundux v0.2.7 release](https://github.com/Soundux/Soundux)
- **macOS:** BlackHole is a "modern macOS audio loopback driver… zero additional latency". It can be rebuilt under a custom name and bundle ID through xcodebuild preprocessor definitions. — [BlackHole GitHub](https://github.com/existentialaudio/blackhole)
  - BlackHole is "a Core Audio plug-in, not a system extension". — [metawhisp guide](https://metawhisp.com/blog/blackhole-audio-mac-guide/)
- libASPL is a "C++17 library helping to create macOS CoreAudio Audio Server Plug-In (a.k.a User-Space CoreAudio Driver) with your custom virtual device". — [libASPL GitHub](https://github.com/gavv/libASPL)
- Apple documents "Creating an Audio Server Driver Plug-in" for building virtual devices. It also documents "Capturing system audio with Core Audio taps": you build a `CATapDescription` (processes, mute behaviour, mixdown, private/exclusive) and call `AudioHardwareCreateProcessTap`, then create an aggregate device. — [Apple: Audio Server Driver Plug-in](https://developer.apple.com/documentation/coreaudio/creating-an-audio-server-driver-plug-in); [Apple: Core Audio taps](https://developer.apple.com/documentation/coreaudio/capturing-system-audio-with-core-audio-taps)

### Inferences
- **Windows effort:** high. You need the WDK, kernel debugging, an EV certificate and attestation or WHQL signing through the Microsoft Partner Center for public distribution, plus the security exposure (see the VB-Audio CVE).
  - Practical path: bundle or require VB-Cable, or fork the MIT VirtualDrivers driver and keep its SignPath-signed builds. The app then renders into the driver's speaker endpoint over WASAPI (cpal works), and other apps capture from its mic endpoint.
- **macOS effort:** medium. An AudioServerPlugIn is user-space C/C++ installed in `/Library/Audio/Plug-Ins/HAL`. It needs Developer ID signing and notarization, and coreaudiod must restart on install. libASPL removes most of the boilerplate. The app writes into the plug-in through shared memory or its own output-device side (the BlackHole pattern: output device → input device loopback).
- **Core Audio taps:** they are only useful for *capturing* other apps' audio into the mixer, the counterpart of PipeWire per-app capture. Apple's sample shows `AudioHardwareCreateProcessTap`; the "macOS 14.2+" minimum comes from background knowledge and was not confirmed on the page.

### Gaps
- I found **no evidence** of a new Windows API (2025–2026) that creates virtual microphone endpoints from user mode without a kernel driver. The search returned nothing relevant. Treat a kernel driver as still required, but this is worth re-checking against Microsoft's audio driver docs.
- The exact Windows signing requirements for audio drivers (attestation vs HLK/WHQL, EV cert) were not verified this session.
- The minimum macOS version for Core Audio taps (14.2) was not confirmed from the Apple page text.

## 8. Testing and debugging real-time audio on Linux

### Takeaway
Use `pw-top` for per-node quantum, rate, busy time and xrun counts. Use `jack_iodelay` (through pw-jack) or a loopback cable for round-trip latency. Use cpal 0.18.2's xrun errors, or PipeWire's own xrun counters, inside the app. Use RTSan (C/C++) or allocation-assert tools in CI to catch real-time violations before they show up as glitches.

### Cited Findings
- cpal 0.18.2 reports xruns as `ErrorKind::Xrun` on its PipeWire backend, which lets the app count and display dropouts. — [cpal v0.18.2 release](https://github.com/RustAudio/cpal/releases)
- RTSan detects allocation and blocking calls in functions marked `[[clang::nonblocking]]` at run time. — [Clang RTSan docs](https://clang.llvm.org/docs/RealtimeSanitizer.html)
- PWSP's README notes that its node appears as `alsa_playback.pwsp-daemon` in the graph. Inspecting node names and classes in PipeWire tools is how you check which architecture an app really uses. — [PWSP GitHub](https://github.com/arabianq/pipewire-soundpad)
- The PipeWire ArchWiki page covers general usage, tools and troubleshooting (ALSA, Pulse and JACK clients). — [ArchWiki PipeWire](https://wiki.archlinux.org/title/PipeWire)

### Inferences
- **Tools** (background, not re-verified this session):
  - `pw-top`: live view of nodes with QUANT, RATE, WAIT, BUSY, W/Q, B/Q and ERR (xrun) columns.
  - `pw-dump` / `pw-cli ls Node` / `wpctl status`: inspect graph state.
  - `pw-link -l`: list links.
  - `PIPEWIRE_DEBUG=3`: logging.
  - `pw-metadata -n settings 0 clock.force-quantum 128`: stress-test small quanta.
  - `jack_iodelay` under `pw-jack` with a physical loopback: measure round-trip latency.
  - `cyclictest` or `rtcqs` (formerly realtimeconfigquickscan): check system RT readiness and rtkit limits.
- **CI ideas:**
  - Run the engine offline (fake quantum loop) under RTSan or an alloc-panicking global allocator (the Rust `assert_no_alloc` pattern).
  - Render golden-file comparisons for the mixer graph.
  - Fuzz command queues.

### Gaps
- I did not fetch the pw-top man page to confirm its current column names in PipeWire 1.6.
- I did not verify the status of `jack_iodelay` packaging on Debian (it is in the jack-example-tools package in recent distros; unconfirmed).
- I did not check whether PipeWire 1.6 exposes per-node xrun counts through an API the app can read.
