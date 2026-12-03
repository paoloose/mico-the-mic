# Existing Tools and Features: Virtual Mic Mixing, Soundboards, and Streamer Voice Chains (state as of 2026-12-02)

> Method note: GitHub numbers (stars, last push, latest release/tag, archived flag) were pulled live from the GitHub REST API and the freedesktop GitLab API on 2026-12-02. After about 30 calls the GitHub API hit its anonymous rate limit, so a few repos (Carla release details beyond tags, AmplitudeSoundboard README, w-okada details) have only partial metadata. Items marked **[bg]** come from background knowledge of long-standing, well-documented product features. Each one links to the product's canonical page, but that page was **not re-fetched this session**. Treat [bg] items as lower confidence than the rest.

## Linux tools: what exists and what is actively maintained in 2026

### Takeaway
The mature, actively maintained core of the Linux stack is **EasyEffects** (effects chain and virtual mic processing, now Qt/Kirigami), **qpwgraph/Helvum/coppwr** (graph patchbays), **Carla** (plugin host), **pulsemeeter** (Voicemeeter-style routing) and the **GoXLR Utility**. **Soundux is effectively abandoned**: its last release was in 2021 and its rewrite stalled and was locked in 2025. **NoiseTorch-ng** has had no release since 2022. **Lyrebird** is archived. 2026 brought a large wave of new, small, often AI-assisted PipeWire "Wave Link / Sonar / Voicemeeter for Linux" projects. Almost all have under 300 stars and are unproven, but they show strong unmet demand.

### Cited Findings

**Effects / voice chain**
- **EasyEffects** (wwmm/easyeffects): about 10.6k stars, last push 2026-12-02, 294 open issues, latest tags v8.3.1 to v8.3.3. Very actively maintained. — [GitHub](https://github.com/wwmm/easyeffects) (API, 2026-12-02)
- EasyEffects 8.0.0 (9 Nov 2025) moved the UI from GTK4/libadwaita to Qt6/QML/Kirigami. It added global shortcuts for effects on/off and the mic monitor, plus a tray applet with preset switching. The echo canceller is now based on WebRTC and the Crystalizer gained an adaptive mode. The Flatpak moved to the KDE runtime. — [UbuntuHandbook](https://ubuntuhandbook.org/index.php/2025/11/easy-effects-8-0-0-switched-from-gtk4-to-qt-kde-framework/); [Phoronix via reader](https://hn.jakechampion.name/reader/https://www.phoronix.com/news/EasyEffects-8.0); [GamingOnLinux](https://www.gamingonlinux.com/2025/11/the-popular-easy-effects-app-swaps-from-gtk-to-qt-qml-and-kirigami-with-a-big-new-release)
- EasyEffects 8.1.0 (Jan 2026) added a "Crusher" plugin for input and output. Debian sid packages 8.1.x. — [UbuntuHandbook](https://ubuntuhandbook.org/index.php/2026/01/easy-effects-8-1-0-released-with-crusher-plugin-many-improvements/); [Debian sources](https://sources.debian.org/src/easyeffects/8.1.5%2Bds-1/README.md)
- **NoiseTorch-ng**: about 10.4k stars. Last release v0.12.2 on 2022-06-17, last push 2025-01-13. Its README still carries a notice about a "suspected security breach of the update server and code repository" (an audit found no malicious code). It uses RNNoise and needs `setcap CAP_SYS_RESOURCE`. Treat it as **stale / maintenance mode**. — [GitHub](https://github.com/noisetorch/NoiseTorch)
- **werman/noise-suppression-for-voice** (RNNoise as LADSPA/LV2/VST plugin): about 7.0k stars, release v1.22 on 2026-10-25. Active. — [GitHub](https://github.com/werman/noise-suppression-for-voice)
- **DeepFilterNet**: about 5.2k stars, last tagged release v0.5.6 (Aug 2023), but repo pushed 2026-11-06. Releases are slow but the code is alive. — [GitHub](https://github.com/Rikorose/DeepFilterNet)
- **HushMic** (new in 2026): a system-wide denoised virtual mic using DPDFNet on CPU. v1.0.0 on 2026-11-26, about 293 stars. Ships a Debian .deb. Its window "replays the last 10 seconds the way your apps hear you" and it can also clean existing files. — [GitHub](https://github.com/Fovty/HushMic)
- Other 2026 neural-denoise virtual-mic projects, all tiny: UMCEKO/hush (NVIDIA Maxine in Rust, about 49 stars), OneNoted/hushward, BxnnyG/sordino, londospark/broadcast (per-application noise suppression). — GitHub search API, 2026-12-02 ([hush](https://github.com/UMCEKO/hush), [broadcast](https://github.com/londospark/broadcast))
- **Lyrebird** voice changer: about 1.85k stars, **archived** (last push 2023-12-13). — [GitHub](https://github.com/lyrebird-voice-changer/lyrebird)
- **w-okada/voice-changer** (realtime RVC AI voice changer): about 21.5k stars, pushed 2026-11-17. Active. — [GitHub](https://github.com/w-okada/voice-changer)
- Linux-native RVC voice changers are tiny and new: alirexha/woys (RVC on ONNX Runtime CUDA, PipeWire-native, TUI), DevL0rd/RVC-Voice-Changer (daemon plus Plasma 6 applet), ZeroDay-Labz/voice-changer, voicenux ("VoiceMod for Linux", 9 stars), Zebratic/voice-modulation-linux. — GitHub search API ([woys](https://github.com/alirexha/woys), [voicenux](https://github.com/voicenux/voicenux))

**Soundboards**
- **Soundux**: about 2.1k stars, 121 open issues. **Last release 0.2.7 on 2021-06-04.** The only 2026 commits (2026-01-01) are "metadata: small fixes". The README says it "is undergoing a major rewrite". — [GitHub](https://github.com/Soundux/Soundux) (API)
- Soundux rewrite tracking issue #591 was opened 2022-04-21. The last maintainer update was 2024-09-14. In Feb 2025 users noted the progress percentages had not moved and the `soundux-ui-next` repo was private. **The thread was locked on 2025-03-30.** Verdict: effectively abandoned. — [Soundux issue #591](https://github.com/Soundux/Soundux/issues/591)
- **Linux-SoundBoard** (germanua): about 88 stars, v2.4.4 (2026-08-30). It has a PipeWire virtual mic `Linux_Soundboard_Mic`, mic passthrough, **LUFS normalization**, and global hotkeys on both Wayland and X11. The GTK4 UI and the audio engine are separate processes "so the virtual microphone can remain available after the window closes". — [GitHub](https://github.com/germanua/Linux-SoundBoard)
- **AmplitudeSoundboard**: cross-platform (Win/macOS/Linux), about 178 stars, release 2.17.0 on 2026-12-02. Very active. — [GitHub](https://github.com/dan0v/AmplitudeSoundboard)
- **OpenWire**: about 25 stars, pushed Sept 2026, and the README says part of the UI was designed with AI help. Features: unlimited pads, **one-shot / loop / toggle** modes, **separate monitor vs virtual-mic volume**, waveform trim, pitch and formant shifting, radio FX, mic **ducking while pads play**, and a "Hear Yourself" switch. — [GitHub](https://github.com/AdrescorGiti/OpenWire)
- **CasterSoundboard** (podcast hotkey soundboard, about 38 stars, pushed 2026-12-01). Other small soundboards: HonkHonk (Rust + Iced + PipeWire, Wayland-native), SimplySoundboard (evdev hotkeys plus a virtual mic), viluon/afx (Rust). — GitHub search API ([CasterSoundboard](https://github.com/covarianttensor/CasterSoundboard), [HonkHonk](https://github.com/wrzonance/HonkHonk))

**Routing / Voicemeeter-style mixers**
- **pulsemeeter**: about 794 stars, v2.2.0 (2026-07-25), last push 2026-11-01. Features: virtual inputs and outputs, routing between hardware and virtual devices, volume and mute, channel layout, port selection and port-to-port mapping. Active. — [GitHub](https://github.com/theRealCarneiro/pulsemeeter)
- **wiremix** (TUI PipeWire mixer): about 1.1k stars, pushed 2026-11-27. — [GitHub](https://github.com/tsowell/wiremix)
- **OpenXLR**: about 145 stars, v0.9.8 (2026-12-01), packaged for AUR, COPR and an Ubuntu PPA. It is a Wave Link replacement with per-app channels, virtual mics, monitor mixes, ducking, mic EQ, **LV2, CLAP and VST3 inserts**, an **OpenDeck (Stream Deck) plugin**, and a terminal mixer. It also drives Elgato Wave hardware over reverse-engineered USB. — [GitHub](https://github.com/emaspa/openxlr)
- **Gleem Crossfade**: about 8 stars, v0.10.0 (Nov 2026). GTK4 dual-mix design where each channel has a Monitor fader and a Stream fader, and the stream mix is exposed as a virtual mic. An optional **VOD mix** keeps music out of recordings for DMCA reasons. App-name **patterns** (e.g. `Firefox*`) assign streams automatically. — [GitHub](https://github.com/gleem-gg/crossfade)
- **Sink** ("basically SteelSeries Sonar for Linux"): about 57 stars, v0.1.42 (Nov 2026). Features:
  - per-app channels that remember their assignment, and custom mixes such as "everything except music"
  - a mic chain of RNNoise or DeepFilterNet, then gate, EQ, compressor, limiter
  - a 10-band parametric EQ with AutoEq import
  - a **chatmix balance slider**, profiles, and global hotkeys via the portal

  — [GitHub](https://github.com/NC1107/sink)
- Other new 2026 Voicemeeter/Wave-Link clones on PipeWire (all under 60 stars): linuxmeeter, Weir, BananaSplit (cross-platform Banana-style strips and buses), vox-obscurus, flupmix (GPUI), OpenMeeter, VeeMeeter (Rust pulsemeeter rewrite), LibreWave, Waveline, tideline, headroom, LinuxLink, arulan/bridge (crossfade between two virtual outputs), PipeWireController (GTK4, about 204 stars), Arctis-Sound-Manager (Sonar alternative for Arctis headsets, about 223 stars). — GitHub search API, 2026-12-02 (e.g. [linuxmeeter](https://github.com/dslapelis/linuxmeeter), [BananaSplit](https://github.com/LudaLunizz/BananaSplit), [Arctis-Sound-Manager](https://github.com/loteran/Arctis-Sound-Manager), [PipeWireController](https://github.com/knightinfected/PipeWireController))
- **VM-Remote**: controls Windows Voicemeeter from a Steam Deck or Linux over the VBAN protocol. — [GitHub](https://github.com/BOBWORKS-XR/VM-Remote)

**Patchbays / hosts / network audio**
- **qpwgraph**: about 757 stars, pushed 2026-11-12. Active. — [GitHub](https://github.com/rncbc/qpwgraph)
- **Helvum**: hosted on freedesktop GitLab. Tags 0.6.1 and 0.6.2 in May 2026, last activity 2026-11-27. Active. — [GitLab](https://gitlab.freedesktop.org/pipewire/helvum)
- **coppwr** (PipeWire inspector/control tool): about 659 stars, pushed 2026-12-02. — [GitHub](https://github.com/dimtpap/coppwr)
- **Carla** (plugin host): about 2.2k stars, 734 open issues, last release v2.5.10 (2025-07-31), pushed 2026-11-12. Alive, but releases are infrequent and the issue backlog is large. — [GitHub](https://github.com/falkTX/Carla)
- **SonoBus** (peer-to-peer low-latency network audio): about 2.26k stars, **last release 1.7.2 on 2023-12-11**, last push 2026-09-04. Releases have slowed or stalled. — [GitHub](https://github.com/sonosaurus/sonobus)

### Inferences
- For a Debian user today, the "best of breed" DIY stack would be: PipeWire virtual sinks/sources (or pulsemeeter) for routing, EasyEffects or Carla with LV2 plugins (RNNoise/DeepFilterNet, LSP, x42) for the voice chain, and a separate soundboard such as Linux-SoundBoard or AmplitudeSoundboard feeding a virtual mic. **No single mature Linux app combines all three** (mixer + soundboard + voice FX with stream/monitor mixes). That gap is what the dozens of new 2026 projects are trying to fill.
- The 2026 explosion of tiny clones, several openly AI-assisted (OpenWire's README says so), suggests that building such an app on PipeWire is now cheap. Differentiation has to come from robustness, UX, and "crazy" features rather than the basic routing.
- OpenXLR and Sink appear to be the most feature-complete new entrants, judging only by READMEs and release cadence.

### Gaps
- I did not verify Flathub listings, Flathub install counts, or Debian package availability for the new projects. Only OpenXLR (PPA) and HushMic (.deb) document Debian/Ubuntu packages.
- I could not confirm whether Carla 2.5.x supports CLAP. Check Carla's changelog.
- The JACK-specific tool landscape (e.g. JACK Rack, Non-Mixer, jack_mixer) was not surveyed this session.
- AmplitudeSoundboard's feature list was not retrieved (README fetch 404'd on the `main` branch).
- Star counts measure popularity, not quality. The new projects have had no independent reviews.

## Windows/macOS reference products: what defines "state of the art"

### Takeaway
State of the art in 2026 is a **routing matrix of N inputs to M independent output mixes**. Each input carries per-app capture, insert effects (VST3/AU), and per-mix levels. On top of that sit ducking, a maximizer or limiter per mix, and deep control-surface and automation integration. **Elgato Wave Link 3.0** (free since March 2026, works with any mic) is the clearest exemplar. **Voicemeeter** is still the power-user reference on Windows, and **SteelSeries Sonar** defines the gamer "per-channel virtual device + chatmix + streamer mode" model.

### Cited Findings
- **Elgato Wave Link 3.0** shipped 2026-03-03, free on Windows and macOS, and is a full redesign. — [Elgato macOS release notes](https://help.elgato.com/hc/en-us/articles/44408452111505-Elgato-Wave-Link-3-0-0-macOS-Release-Notes); [Elgato Windows release notes](https://help.elgato.com/hc/en-us/articles/44408325264017-Elgato-Wave-Link-3-0-0-Windows-Release-Notes)
- Wave Link 3.0 key features:
  - **no Elgato hardware required**
  - up to 4 Elgato Wave devices plus **8 software channels** (each channel can hold several apps)
  - a **routing table** with inputs as rows and mixes as columns, and a "+" to send an input to a mix
  - **up to 5 independent output mixes**, renamable, sent to several hardware outputs
  - **VST3 on Windows and Audio Unit on macOS**, applied per input and carried into every mix, available from the Elgato Marketplace or your own plugins
  - Windows 11 and macOS 15+

  — [Elgato: Wave Link 3.0](https://www.elgato.com/eu/en/explorer/products/wave/wave-link-30-redefining-creator-audio-control/)
- Wave Link 3.0 on macOS adds Siri and Shortcuts control and lower latency for app audio routing. — [Elgato macOS release notes](https://help.elgato.com/hc/en-us/articles/44408452111505-Elgato-Wave-Link-3-0-0-macOS-Release-Notes)
- In March 2026 Elgato brought **native Voicemod voice effects into Wave Link and Stream Deck**, so audio no longer has to be routed through several apps. — [TechPowerUp](https://www.techpowerup.com/347279/elgato-brings-native-voicemod-effects-to-wave-link-and-stream-deck); [Corsair newsroom](https://www.corsair.com/newsroom/press-release/elgato-brings-native-voicemod-effects-to-wave-link-and-stream-deck?amp=1)
- **SteelSeries Sonar** (inside SteelSeries GG, free) creates one virtual Windows audio device per channel (Game, Chat, Media, Aux by default) and applies Spatial Audio, EQ, Voice Clarity and Noise Reduction per channel. It has a "Streamer mode" with a separate stream mix, used as a single "Sonar Stream" source in OBS. A Feb 2026 update reorganised Streamer mode access, and a July 2026 update added EQ presets. — [SteelSeries support](https://support.steelseries.com/hc/en-us/articles/16955010049933-Why-do-I-have-so-many-Virtual-devices-in-Windows); [Sonar for streamers](https://steelseries.com/en-ca/gg/sonar-for-streamers); [SteelSeries tech blog](https://techblog.steelseries.com/)
- **VB-Audio Voicemeeter** (Standard/Banana/Potato, Windows): x.1.3.0 shipped Sept 2026 as a "major update marking 10 years". It adds a multichannel mode selector on virtual inputs, new limiter features, a **Sub-Mix View**, and a **Windows Audio Map** that shows system audio routing. A Dec 2025 update added Windows 24H2 and ARM64 support. Licensing is donationware with "pay what you want" activation codes. — [VB-Audio blog](https://vb-audio.com/archive/Blog/index.htm); [Voicemeeter Dec 2025 update](https://voicemeeter.com/?p=236392); [Potato page](https://vb-audio.com/Voicemeeter/potato.htm)
- **[bg]** Voicemeeter's long-standing differentiators: **VBAN** (audio and MIDI/text over LAN), **Macro Buttons** (scriptable buttons bound to hotkeys and MIDI), a Remote API (DLL) used by Stream Deck plugins and others, and built-in recorder/player. Potato offers 8 inputs (5 virtual) and 8 buses. — [VB-Audio Potato](https://vb-audio.com/Voicemeeter/potato.htm)
- **Rogue Amoeba (macOS)**: SoundSource 6 (Dec 2025) added fine-grained AirPlay, output-device groups, "Quick Configs" and device priority ordering. 6.1 shipped July 2026. A Loopback beta was running in early 2026, with "more news" promised, but I found no 2026 Loopback release notes. — [SoundSource 6](https://weblog.rogueamoeba.com/2025/12/04/soundsource-6-is-here/); [SoundSource 6.1](https://weblog.rogueamoeba.com/2026/07/21/soundsource-6-1-is-here/); [Rogue Amoeba 2026 status report](https://weblog.rogueamoeba.com/2026/01/15/rogue-amoebas-2026-status-report/); [Daring Fireball](https://daringfireball.net/linked/2025/12/28/soundsource-6)
- **Voicemod**: Windows and macOS only, **no Linux version** as of 2026. AlternativeTo lists Whispering Tiger, Lyrebird, CasterSoundboard and JACK Rack as Linux alternatives. — [EaseUS (Feb 2026)](https://multimedia.easeus.com/voice-changer-tips/linux-voice-changer.html); [AlternativeTo](https://alternativeto.net/software/voicemod-for-desktop/?platform=linux)
- **NVIDIA Broadcast 2.3** (13 Oct 2026, Windows, RTX only) adds offline File Processor mode and upscaled Studio Voice profiles. It also ships an **MCP server for AI-agent control**. — [TweakTown](https://www.tweaktown.com/news/114077/nvidia-broadcast-2-3-0-adds-rtx-video-upscaling-and-frame-generation-to-video-files-and-webcams/index.html); [PBX Science](https://pbxscience.com/nvidia-broadcast-2-3-adds-file-processing-rtx-video-beta-effects-and-rtx-spark-support/); [NVIDIA release notes](https://www.nvidia.com/en-sg/geforce/broadcasting/broadcast-app/release-notes/)
- **Discord built-in soundboard** limits:
  - using sounds inside a server needs no Nitro; using them in other servers needs Nitro
  - automatic **entrance sounds** are a Nitro perk
  - uploading needs the "Create Expressions" permission
  - unboosted servers reportedly get 8 slots (third-party figure, not verified)
  - there is a public soundboard API

  — [Discord Soundboard FAQ](https://support.discord.com/hc/articles/12612888127767); [Discord Nitro](https://discord.com/nitro); [Beebom](https://beebom.com/how-add-sounds-discord-soundboard); [Discord developer docs](https://docs.discord.com/developers/resources/soundboard)
- **[bg]** **OBS Studio** audio:
  - per-source filters: gain, noise suppression (RNNoise / NVIDIA), noise gate, compressor, limiter, expander, upward compressor, VST 2 plugins
  - **sidechain-capable compressor (ducking)**
  - **6 audio tracks** for multitrack recording
  - per-source monitoring
  - a **Replay Buffer**
  - application audio capture (Windows natively; on Linux via the community obs-pipewire-audio-capture plugin)
  - a WebSocket remote API (obs-websocket, built in since OBS 28)

  — [OBS](https://obsproject.com/)
- **[bg]** **Resanance** (free Windows soundboard with virtual-cable output) and **EXP Soundboard** (Java, cross-platform, long unmaintained) are older-generation soundboards. **Soundpad** (paid, Windows, on Steam) is the dominant Windows soundboard. None were re-checked this session. — [Resanance](https://resanance.com/); [EXP Soundboard](https://sourceforge.net/projects/expsoundboard/); [Soundpad](https://store.steampowered.com/app/629520/Soundpad/)

### Inferences
- The industry has converged on these shared design traits, which define "state of the art":
  - a matrix router with 5+ mixes
  - per-app channels with several apps per channel
  - insert plugins carried into every mix the input feeds
  - per-mix "maximizer" or limiter and ducking
  - control from Stream Deck, Siri/Shortcuts, or, newly, AI agents via MCP (NVIDIA Broadcast)
  - voice changers built into the mixer instead of being a separate app (Wave Link plus Voicemod)
- Free mixers from hardware vendors (Wave Link, Sonar) have commoditised basic routing. Paid value is moving to effects marketplaces (Elgato Marketplace) and AI voice processing.

### Gaps
- Voicemeeter's exact x.1.3.0 per-edition changelog and current suggested license prices were not retrieved.
- Loopback's 2026 version and features are unknown. It was in beta at the time of the January 2026 status report.
- I could not confirm whether Wave Link 3.0 has a documented public API or WebSocket. The official page does not mention one.
- I did not retrieve SteelSeries Sonar's full Streamer-mode feature list. SteelSeries publishes only marketing copy.
- Voicemod's 2026 feature claims (AI voices, Disney soundboards, "Key Pocket" hardware) come only from a low-quality aggregator (AIXploria), so I left them out.

## Hardware: Rodecaster, GoXLR, Elgato Wave XLR, Beacn, TC-Helicon

### Takeaway
Hardware streamer mixers combine physical faders, multiple USB virtual devices (per-app channels), separate stream and monitor mixes, sample pads, and on-device voice FX. Their Linux support comes almost entirely from **community reverse-engineering**:
- the GoXLR Utility (mature)
- OpenXLR for Elgato Wave devices
- several RØDECaster utilities and PipeWire configs
- beacn-utility (small, active)

### Cited Findings
- **RØDECaster Pro II / Duo** firmware (March 11, 2026):
  - "RØDECaster Sync" lets the **audio mixer and SMART pads control RØDECaster Video CORE devices**
  - wireless channels became their own type, so they can run alongside XLR channels
  - the Duo gained **two extra virtual faders** (a 9-stereo-channel mixer)
  - an earlier 2025 change lets a single RØDE Central instance control two units

  — [RØDE release notes](https://update.rode.com/notes/rcp2/); [rode.com release notes](https://rode.com/release-notes/rodecaster)
- RØDECaster units can also take RØDE wireless mics over USB (firmware feature). — [RØDE news](https://rode.com/about/news-info/rodecaster-pro-ii-and-duo-can-now-connect-rode-wireless-mics-via-usb)
- RØDECaster on Linux (all community projects):
  - PipeWire configs that expose its multiple virtual USB channels: parzival-space (30 stars), Jordan-Milner, rewalo (Duo)
  - a Linux alternative to RØDE Central: **rodecaster-control**
  - rodecaster-utility, CasterManager (StreamerX/Duo), rcp2-cli (TUI)
  - **rodecaster-vad**, a virtual audio driver that lets the physical mixer faders control apps

  — GitHub search API, 2026-12-02 ([rodecaster-pro-2-virtual-devices-pipewire](https://github.com/parzival-space/rodecaster-pro-2-virtual-devices-pipewire), [rodecaster-control](https://github.com/Jordan-Milner/rodecaster-control), [rodecaster-vad](https://github.com/v4lr4vn/rodecaster-vad), [CasterManager](https://github.com/ernestoacostame/CasterManager))
- **GoXLR Utility** (community, Rust, Linux/macOS/Windows): about 1.09k stars, release v1.2.4 (2026-02-23), last push 2026-09-18, only 14 open issues. It is the most mature open-source hardware-mixer controller. — [GitHub](https://github.com/GoXLR-on-Linux/goxlr-utility)
- GoXLR status: a 2026 buyer's guide says existing GoXLRs "still work – for now". I found no official discontinuation notice, so this is weak evidence. — [GamerHardware](https://gamerhardware.org/best-goxlr-alternative/)
- **[bg]** GoXLR features: 4 faders assignable to per-app USB channels (Game, Music, Chat, System, Sample), separate Stream and Headphone mixes ("submixes" in later firmware), a **sampler with 3 banks of 4 pads** (one-shot / hold / loop modes), FX (reverb, echo, pitch, gender, megaphone, robot, hardtune), a mic chain (gate, compressor, EQ, de-esser), bleep and cough buttons. — [GoXLR Utility](https://github.com/GoXLR-on-Linux/goxlr-utility); [TC-Helicon GoXLR](https://www.tc-helicon.com/product.html?modelCode=0803-AAA)
- **Beacn**: reviews call the Mix Create Beacn's answer to the GoXLR and say Beacn was founded by former GoXLR designers. There is no official Linux app. The earlier community project raleighlittles/beacn-linux is archived. — [Tom's Hardware](https://www.tomshardware.com/reviews/beacn-mic-and-mix-create); [GamesRadar](https://gamesradar.com/beacn-mix-create-review); [awesome.ecosyste.ms](https://awesome.ecosyste.ms/projects/github.com%2Fraleighlittles%2Fbeacn-linux)
- A newer community **beacn-utility** exists (52 stars, pushed 2026-12-02, 2 open issues). It is small but active. — [GitHub](https://github.com/beacn-on-linux/beacn-utility)
- **Elgato Wave XLR / Wave XLR Pro**: the Wave XLR Pro runs **five hardware mixes on-device**, with per-mix ducking and a "Mix Maximizer". It was slated for Q2 2026, and I found no confirmation that it shipped. — [Corsair newsroom ("Wave Next")](https://www.corsair.com/newsroom/press-release/elgato-unveils-wave-next-the-audio-ecosystem-powering-a-new-era?amp=1); [Elgato](https://www.elgato.com/eu/en/explorer/products/wave/wave-link-30-redefining-creator-audio-control/)
- **OpenXLR** drives Elgato hardware (Wave XLR, Wave XLR MK.2, XLR Dock, Wave:1/3, Wave Neo, Wave XLR Pro) from Linux over reverse-engineered USB. It controls gain, mute, phantom power, ClipGuard, on-unit EQ and compressor, the mic/PC crossfade, and on the Pro, routing and on-unit ducking. — [GitHub](https://github.com/emaspa/openxlr)

### Inferences
- The hardware feature set worth emulating in software: physical-fader-to-app mapping, a bleep/cough button, sample pads with play modes, and a "mic/PC crossfade" monitor-balance knob (Elgato's equivalent of Sonar's chatmix). Hardware Linux support is a community effort, which validates a vendor-neutral PipeWire mixer.
- MIDI controllers or Stream Deck (via OpenDeck) are the realistic Linux substitute for the dedicated hardware surfaces.

### Gaps
- No 2026 official statement on GoXLR / TC-Helicon product status was found.
- Beacn Mix Create's 2026 software features and whether Beacn still operates as an independent company were not verified.
- RØDECaster SMART pad specifics (e.g. pad FX, MIDI pads, sound pads with loop/latch modes) were not re-verified this session.
- Wave XLR Pro shipping status is unconfirmed.

## Feature catalogue (incl. innovative / "crazy" features) for inspiration

### Takeaway
Beyond basic routing, the most interesting ideas found are:
- **multiple independent mixes**, including a DMCA-safe VOD mix
- a **routing matrix** in the UI
- **chatmix balance** sliders and **ducking while pads play**
- **LUFS-normalised clips**
- a "**hear what apps hear**" replay buffer
- app-name **pattern routing** with memory
- an engine that keeps the virtual mic alive with the UI closed
- **plugin inserts** in LV2, CLAP and VST3
- control via Stream Deck/OpenDeck, Siri/Shortcuts, VBAN, and **AI agents over MCP**
- hardware faders driving software apps
- AI voice conversion (RVC) as an insert

### Cited Findings
**Mix architecture**
- **N inputs × M mixes routing table** (up to 5 mixes), with effects applied once per input and carried into every mix. — [Elgato Wave Link 3.0](https://www.elgato.com/eu/en/explorer/products/wave/wave-link-30-redefining-creator-audio-control/)
- **Two faders per channel (Monitor and Stream)**, plus an optional **third VOD mix** that keeps copyrighted music off the recording while it stays on the live stream. — [Gleem Crossfade](https://github.com/gleem-gg/crossfade)
- **Subtractive mixes** ("everything except music") that update automatically when channels change, and a mix that carries the processed mic plus app audio as one input device. — [Sink](https://github.com/NC1107/sink)
- **Sub-Mix View** and a **Windows Audio Map** that visualises system routing. — [VB-Audio blog](https://vb-audio.com/archive/Blog/index.htm)
- **Crossfader between two virtual outputs**. — [arulan/bridge](https://github.com/arulan/bridge)
- **Per-mix Mix Maximizer and per-mix ducking** running on device DSP. — [Corsair newsroom](https://www.corsair.com/newsroom/press-release/elgato-unveils-wave-next-the-audio-ecosystem-powering-a-new-era?amp=1)

**Per-application routing**
- One virtual device per channel (Game/Chat/Media/Aux). — [SteelSeries](https://support.steelseries.com/hc/en-us/articles/16955010049933-Why-do-I-have-so-many-Virtual-devices-in-Windows)
- Several apps per channel. — [Elgato](https://www.elgato.com/eu/en/explorer/products/wave/wave-link-30-redefining-creator-audio-control/)
- App assignments remembered across restarts, with a "last seen" list of offline apps. — [Sink](https://github.com/NC1107/sink)
- **Glob patterns** such as `Firefox*` auto-assign streams. — [Crossfade](https://github.com/gleem-gg/crossfade)
- **Per-application noise suppression**. — [londospark/broadcast](https://github.com/londospark/broadcast)

**Chatmix / balance**
- A balance slider that blends two channels (game vs chat), with hotkeys. — [Sink](https://github.com/NC1107/sink)
- The hardware equivalent is the mic/PC crossfade on Elgato Wave devices. — [OpenXLR](https://github.com/emaspa/openxlr)

**Soundboard specifics**
- one-shot / loop / toggle pad modes, waveform trim, separate monitor vs virtual-mic volume, a global stop, and **mic ducking while pads play** — [OpenWire](https://github.com/AdrescorGiti/OpenWire)
- **LUFS normalization** of clips, and the engine runs as a separate process so the virtual mic persists after the UI closes — [Linux-SoundBoard](https://github.com/germanua/Linux-SoundBoard)
- entrance sounds triggered automatically on voice-channel join — [Discord Nitro](https://discord.com/nitro)
- **[bg]** sampler banks with several pad play modes — [GoXLR Utility](https://github.com/GoXLR-on-Linux/goxlr-utility)
- I found no source this session describing **choke groups** in any streamer soundboard. This is a possible differentiator taken from DAW/drum-machine practice.

**Voice processing**
- **Mic chain order**: noise suppression, then gate, then EQ, then compressor, then limiter, with a self-monitor button. **Two-tier denoise**: RNNoise ("Light", built-in) or DeepFilterNet ("Strong", 53 MB, downloaded only after asking the user). — [Sink](https://github.com/NC1107/sink)
- WebRTC echo canceller; Crystalizer with adaptive intensity; Crusher. — [UbuntuHandbook EE 8.0](https://ubuntuhandbook.org/index.php/2025/11/easy-effects-8-0-0-switched-from-gtk4-to-qt-kde-framework/); [EE 8.1](https://ubuntuhandbook.org/index.php/2026/01/easy-effects-8-1-0-released-with-crusher-plugin-many-improvements/)
- Pitch and formant shift, radio FX (band-pass, saturation, noise bed). — [OpenWire](https://github.com/AdrescorGiti/OpenWire)
- AI voice conversion: realtime RVC — [w-okada/voice-changer](https://github.com/w-okada/voice-changer); Linux-native RVC on ONNX/CUDA — [woys](https://github.com/alirexha/woys). Voicemod effects built into the mixer — [TechPowerUp](https://www.techpowerup.com/347279/elgato-brings-native-voicemod-effects-to-wave-link-and-stream-deck).
- **Replay of the last 10 s "the way your apps hear you"**: a self-check buffer of the processed output. — [HushMic](https://github.com/Fovty/HushMic)
- Offline file processing with the same voice chain. — [NVIDIA Broadcast 2.3](https://pbxscience.com/nvidia-broadcast-2-3-adds-file-processing-rtx-video-beta-effects-and-rtx-spark-support/); [HushMic](https://github.com/Fovty/HushMic)
- **[bg]** Bleep/censor and cough (momentary mute) buttons on hardware mixers. — [TC-Helicon GoXLR](https://www.tc-helicon.com/product.html?modelCode=0803-AAA)

**Plugin hosting**
- VST3 on Windows and AU on macOS, plus an effects **marketplace**. — [Elgato](https://www.elgato.com/eu/en/explorer/products/wave/wave-link-30-redefining-creator-audio-control/)
- **LV2, CLAP and VST3 inserts on Linux**, plus yabridge packaging for Windows VSTs. — [OpenXLR](https://github.com/emaspa/openxlr)

**EQ ecosystem**
- AutoEq text import/export and bundled community presets. — [Sink](https://github.com/NC1107/sink)

**Control surfaces and automation**
- Stream Deck on Linux via an **OpenDeck plugin**. — [OpenXLR](https://github.com/emaspa/openxlr)
- **Siri / Apple Shortcuts**. — [Elgato macOS notes](https://help.elgato.com/hc/en-us/articles/44408452111505-Elgato-Wave-Link-3-0-0-macOS-Release-Notes)
- **MCP server for AI agents**. — [TweakTown](https://www.tweaktown.com/news/114077/nvidia-broadcast-2-3-0-adds-rtx-video-upscaling-and-frame-generation-to-video-files-and-webcams/index.html)
- **VBAN network remote control** from Linux or Steam Deck. — [VM-Remote](https://github.com/BOBWORKS-XR/VM-Remote)
- **Physical hardware faders controlling PC apps**. — [rodecaster-vad](https://github.com/v4lr4vn/rodecaster-vad)
- One device's pads controlling **video** gear (RØDECaster Sync). — [RØDE notes](https://update.rode.com/notes/rcp2/)
- Global shortcuts via the XDG portal (works on KDE, recent GNOME, Hyprland). — [Sink](https://github.com/NC1107/sink); [EasyEffects 8.0](https://ubuntuhandbook.org/index.php/2025/11/easy-effects-8-0-0-switched-from-gtk4-to-qt-kde-framework/)
- **[bg]** obs-websocket; Voicemeeter Macro Buttons and Remote API; MIDI learn in Voicemeeter. — [OBS](https://obsproject.com/); [VB-Audio](https://vb-audio.com/Voicemeeter/potato.htm)

**Scenes / presets / profiles**
- Profiles switchable from tray or hotkey — [Sink](https://github.com/NC1107/sink)
- Tray preset switching — [EasyEffects 8.0](https://ubuntuhandbook.org/index.php/2025/11/easy-effects-8-0-0-switched-from-gtk4-to-qt-kde-framework/)
- "Quick Configs" — [SoundSource 6](https://daringfireball.net/linked/2025/12/28/soundsource-6)
- EasyEffects per-device autoload profiles (files stored in `~/.local/share/easyeffects`) — [UbuntuHandbook](https://ubuntuhandbook.org/index.php/2025/11/easy-effects-8-0-0-switched-from-gtk4-to-qt-kde-framework/)

**Spatial audio**
- Per-channel Spatial Audio. — [SteelSeries Sonar](https://support.steelseries.com/hc/en-us/articles/16955010049933-Why-do-I-have-so-many-Virtual-devices-in-Windows)

**Network audio**
- Peer-to-peer low-latency audio (SonoBus, stale releases). — [GitHub](https://github.com/sonosaurus/sonobus)
- **[bg]** VBAN streams. — [VB-Audio](https://vb-audio.com/Voicemeeter/potato.htm)

**UX**
- Both a GUI and a **TUI** for the same mixer, plus skins. — [OpenXLR](https://github.com/emaspa/openxlr); [wiremix](https://github.com/tsowell/wiremix)
- Plain-JSON config ("nothing is hidden"). — [Sink](https://github.com/NC1107/sink)
- Install scripts that **record your audio setup first so uninstalling restores it**. — [Linux-SoundBoard](https://github.com/germanua/Linux-SoundBoard)

### Inferences
- Combinations that no surveyed Linux product offers together, and that could differentiate a custom mixer:
  1. soundboard pads with **choke groups**, loops, and LUFS normalisation, feeding a matrix of stream, monitor and VOD mixes
  2. **sidechain ducking** of music or game by voice *and* of the voice by pads
  3. a "**what they hear**" replay buffer plus a clip/replay buffer of the stream mix
  4. RVC / pitch-formant voice changer as an insert
  5. **TTS injection** into the virtual mic
  6. remote control via **OSC / WebSocket / MCP** plus OpenDeck and MIDI learn
- I found no verified source this session for TTS injection or OSC control in the streamer-mixer products surveyed. These look underserved, but that is an absence-of-evidence inference.

### Gaps
- No sources were retrieved on choke groups, OSC APIs, TTS injection, or auto-leveling/loudness normalisation of the live mic (as opposed to clips) in mainstream streamer tools.
- Replay-buffer and clipping features of Sonar, Wave Link and Voicemod were not verified.

## Common user complaints and gaps (especially Linux)

### Takeaway
The recurring Linux pain points are:
- abandoned flagship apps (Soundux, Lyrebird, stale NoiseTorch)
- fragmentation into many tiny, unproven clones
- no Linux version of Voicemod, NVIDIA Broadcast, Wave Link, Sonar or Beacn software
- hotkeys under Wayland
- regressions after big UI rewrites (EasyEffects 8)
- hardware that only works through community reverse-engineering

Sourced evidence for complaints is thinner than for features (see Gaps).

### Cited Findings
- Soundux users complained in 2025 that rewrite progress had not moved and the developers were not replying. The maintainers then locked the thread (2025-03-30). — [Soundux #591](https://github.com/Soundux/Soundux/issues/591)
- NoiseTorch suffered a suspected compromise of its update server and repo. Updates now come only from GitHub releases. The last release was June 2022. — [NoiseTorch README](https://github.com/noisetorch/NoiseTorch)
- After the Qt migration, one user commented that EasyEffects had "teething issues" and had not matched the earlier PulseEffects experience (anecdotal). — [GamingOnLinux comments / search summary](https://www.gamingonlinux.com/2025/11/the-popular-easy-effects-app-swaps-from-gtk-to-qt-qml-and-kirigami-with-a-big-new-release)
- Voicemod has no Linux version, and users are pointed to Lyrebird (archived), CasterSoundboard and JACK Rack instead. — [EaseUS](https://multimedia.easeus.com/voice-changer-tips/linux-voice-changer.html); [AlternativeTo](https://alternativeto.net/software/voicemod-for-desktop/?platform=linux); [Lyrebird repo (archived)](https://github.com/lyrebird-voice-changer/lyrebird)
- Global hotkeys on Linux depend on the global-shortcuts portal (KDE Plasma, recent GNOME, Hyprland) or X11. Other compositors are unsupported. Some soundboards fall back to evdev (raw input) hotkeys instead. — [Sink README](https://github.com/NC1107/sink); [SimplySoundboard](https://github.com/bekto/SimplySoundboard); [Linux-SoundBoard](https://github.com/germanua/Linux-SoundBoard)
- In OBS, mixes should be added as audio inputs rather than "Desktop Audio". This is a common setup pitfall that Sink documents. — [Sink README](https://github.com/NC1107/sink)
- NoiseTorch needs `setcap CAP_SYS_RESOURCE` and a manual tarball install, which adds install friction. — [NoiseTorch README](https://github.com/noisetorch/NoiseTorch)
- Hardware mixers (Beacn, Elgato, RØDECaster) have **no official Linux software**. Users rely on community reverse-engineered tools. — [OpenXLR](https://github.com/emaspa/openxlr); [rodecaster-control](https://github.com/Jordan-Milner/rodecaster-control); [beacn-linux archived](https://awesome.ecosyste.ms/projects/github.com%2Fraleighlittles%2Fbeacn-linux)
- Carla has 734 open issues and infrequent releases (latest v2.5.10, July 2025). — [GitHub](https://github.com/falkTX/Carla)

### Inferences
- The Linux user's core complaint is that "you must glue 3–5 tools together (pulsemeeter/qpwgraph + EasyEffects + a soundboard + a denoiser) and the glue breaks". The 2026 surge of all-in-one PipeWire clones is the market responding to that.
- A custom mixer that keeps the audio engine headless and persistent, stores config as plain files, works with any compositor's hotkeys (portal, evdev fallback, MIDI), and is packaged as a .deb or Flatpak would address the most visible pain points.

### Gaps
- I did not retrieve Reddit threads (r/linuxaudio, r/linux_gaming, r/Twitch), so no quantified or community-wide complaint data is included. The complaint list above comes from READMEs, issue trackers and one comment thread.
- Latency, xrun and Bluetooth-headset issues with PipeWire virtual devices were not researched this session.
- Windows-side complaints (e.g. Voicemeeter complexity, Sonar virtual-device clutter, Wave Link 3.0 launch bugs) were not systematically gathered. SteelSeries does have a support article answering "Why do I have so many virtual devices", which hints at user confusion. — [SteelSeries support](https://support.steelseries.com/hc/en-us/articles/16955010049933-Why-do-I-have-so-many-Virtual-devices-in-Windows)
