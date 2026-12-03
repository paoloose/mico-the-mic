# Linux audio stack (PipeWire + WirePlumber, 2025–2026): virtual microphones, routing and mixing

Research date: 2026-12-02. Reference system (the user's own machine, checked locally): Debian testing/unstable, kernel `7.1.5+deb14-amd64`, **PipeWire 1.6.9** (`pipewire-bin 1.6.9-2`, `pipewire-pulse`, `pipewire-jack`, `pipewire-alsa` installed), **WirePlumber 0.5.18** (`wireplumber 0.5.18-1`). `pactl info` reports `Server Name: PulseAudio (on PipeWire 1.6.9)` and `float32le 2ch 48000Hz`. Graph settings metadata (`pw-metadata -n settings`): `clock.rate 48000`, `clock.allowed-rates [ 48000 ]`, `clock.quantum 1024`, `clock.min-quantum 32`, `clock.max-quantum 2048`. Default sink is a Bluetooth (`bluez_output.*`) device. Default source is a USB mic (`alsa_input.usb-BLUE_MICROPHONE_Blue_Snowball…mono-fallback`). These are local observations, not web-sourced.

Access note: gitlab.freedesktop.org (PipeWire wiki, issues, Helvum, pipewire-rs) and wiki.archlinux.org returned Anubis bot-protection "Access Denied" pages to the fetch tool, and Phoronix returned HTTP 403. Most primary documentation below therefore comes from (a) the **installed PipeWire 1.6.9 man pages and default config files** on the reference system, which are the same text as docs.pipewire.org, (b) the GitHub mirror of PipeWire's NEWS file, (c) the WirePlumber docs on pipewire.pages.freedesktop.org, and (d) GitHub, crates.io and PyPI metadata.

---

## Q1. Which PipeWire nodes and modules create virtual sources and sinks, and what are the pros and cons of each for a "virtual mic"?

### Takeaway
There are four practical building blocks. (1) A `support.null-audio-sink` adapter node created with `media.class = "Audio/Source/Virtual"`: a passive mix bus with input ports that apps see as a normal mic. (2) `libpipewire-module-loopback` or `pw-loopback`: a capture→playback stream pair, one end of which can be made into an `Audio/Source`. (3) `libpipewire-module-filter-chain`: a loopback with a DSP graph in the middle, including a builtin 8-input `mixer`. (4) An app-owned `pw_stream` whose own `media.class` is `Audio/Source`, with mixing done in the app. The PulseAudio-compat modules (`module-null-sink`, `module-remap-source`, `module-virtual-source`) still work through `pipewire-pulse`, but they are thin wrappers over the same PipeWire primitives. The older "null sink + `.monitor`" pattern is a PulseAudio-era approach and is a poor fit for browsers (see Q2).

### Cited Findings

**support.null-audio-sink as a virtual source (recommended native "mix bus" mic).** The stock `pipewire.conf` (1.6.9) ships this commented example under the heading "This creates a new Source node. It will have input ports that you can link, to provide audio for this source." — [PipeWire default config, /usr/share/pipewire/pipewire.conf (mirror: src/daemon/pipewire.conf.in)](https://github.com/PipeWire/pipewire/blob/master/src/daemon/pipewire.conf.in)
```
context.objects = [
    { factory = adapter
        args = {
            factory.name     = support.null-audio-sink
            node.name        = "my-mic"
            node.description = "Microphone"
            media.class      = "Audio/Source/Virtual"
            audio.position   = "FL,FR"
            monitor.passthrough = true
        }
    }
]
```
- An open-source Rust soundboard (pw-soundboard) uses exactly this design: a "`support.null-audio-sink` node with `media.class = Audio/Source/Virtual`, owned by the app". A playback stream ("mic feed") is "linked into its input ports by the app itself", and users select "Soundboard Virtual Mic" in Discord or OBS. Optional real-mic passthrough "always records an explicit device, never the virtual mic itself, so it can't feed back." — [TheYopi/pw-soundboard README](https://github.com/TheYopi/pw-soundboard)

**libpipewire-module-loopback / pw-loopback.** "The loopback module passes the output of a capture stream unmodified to a playback stream. It can be used to construct a link between a source and sink but also to create new virtual sinks or sources or to remap channel between streams. Because both ends of the loopback are built with streams, the session manager can manage the configuration and connection with the sinks and sources." — [libpipewire-module-loopback(7), PipeWire 1.6.9](https://docs.pipewire.org/page_module_loopback.html)
- Options: `node.description`, `target.delay.sec` (since 0.3.60), `capture.props = {}`, `playback.props = {}`, plus general `audio.rate`, `audio.channels`, `audio.position`, `node.latency`, `node.group`, `node.link.group`, `node.virtual`, and a per-stream `media.class`. If `node.name` is not given per stream, the global name is prefixed with `input.`/`output.`. Channel handling: "Channels from the capture stream are copied, in order… remaining streams are ignored… or filled with silence." — [libpipewire-module-loopback(7)](https://docs.pipewire.org/page_module_loopback.html)
- The man page's own "virtual source" example (a mono source from one channel of a USB interface):
```
# ~/.config/pipewire/pipewire.conf.d/my-loopback-2.conf
context.modules = [
{   name = libpipewire-module-loopback
    args = {
        node.description = "Scarlett Focusrite Line 1"
        capture.props = {
            audio.position = [ FL ]
            stream.dont-remix = true
            node.target = "alsa_input.usb-Focusrite_Scarlett_Solo_USB_Y7ZD17C24495BC-00.analog-stereo"
            node.passive = true
        }
        playback.props = {
            node.name = "SF_mono_in_1"
            media.class = "Audio/Source"
            audio.position = [ MONO ]
        }
    }
}
]
```
  The "source to sink link" example notes `#stream.capture.sink = true` to "capture sink monitor ports", and uses `node.passive = true` and `node.dont-reconnect = true` on both ends. — [libpipewire-module-loopback(7)](https://docs.pipewire.org/page_module_loopback.html)
- `pw-loopback` CLI (1.6.9 `--help`): `-n/--name`, `-g/--group`, `-c/--channels` (default 2), `-m/--channel-map` (default `[ FL, FR ]`), `-l/--latency` (ms), `-d/--delay` (s), `-C/--capture` (source name or serial), `-i/--capture-props`, `-P/--playback` (sink name or serial), `-o/--playback-props`. — local `pw-loopback --help` (PipeWire 1.6.9)
- PipeWire 1.4.0 added "Latency configuration support … in loopback and raop-sink." — [PipeWire NEWS](https://github.com/PipeWire/pipewire/blob/master/NEWS)

**libpipewire-module-combine-stream.** It can make "a new virtual sink that forwards audio to other sinks" or "a new virtual source that combines audio from other sources". Members are selected with match rules. Options include `combine.mode = capture | playback | sink | source`, `combine.latency-compensate` ("use delay buffers to match stream latencies"), `combine.on-demand-streams`, `combine.props`, `stream.props`, and `stream.rules` with `create-stream` actions. — [libpipewire-module-combine-stream(7)](https://docs.pipewire.org/page_module_combine_stream.html)
- The man page's example "makes a 4.0 virtual audio source from 2 separate stereo sources" with `combine.mode = source`. It maps the channels side by side (FL FR + SL SR) and does not sum them. — [libpipewire-module-combine-stream(7)](https://docs.pipewire.org/page_module_combine_stream.html)
- 1.4.0: "The combine-stream module can now also mix streams." 1.5.81 (1.6 RC): "module-combine-stream has better Latency reporting." — [PipeWire NEWS](https://github.com/PipeWire/pipewire/blob/master/NEWS)

**libpipewire-module-filter-chain.** It supports "LADSPA, LV2, sofa, ffmpeg and builtin filters" (node `type` is one of ladspa, lv2, builtin, sofa, ebur128 or ffmpeg). Its args are `filter.graph`, `capture.props`, and `playback.props`. "The mixer plugin has up to 8 input ports labeled 'In 1' to 'In 8'". Use a mixer "if you have multiple input signals that need to be mixed", and "the copy builtin filter if the stream signal needs to be routed to multiple filters." — [libpipewire-module-filter-chain(7)](https://docs.pipewire.org/page_module_filter_chain.html)
- 1.6 cycle: "Support source and sink only module-filter-chain" and "Improve default channel handling in module-filter-chain." — [PipeWire NEWS](https://github.com/PipeWire/pipewire/blob/master/NEWS)
- Example configs shipped in 1.6.9 at `/usr/share/pipewire/filter-chain/`: `source-rnnoise.conf`, `source-duplicate-FL.conf`, `sink-eq6.conf`, `sink-virtual-surround-*.conf`, `sink-mix-FL-FR.conf`, and others. — local package contents (pipewire 1.6.9-2)

**PulseAudio-compat modules (via pipewire-pulse, loadable with `pactl load-module`).**
- `module-null-sink`: options `sink_name`, `sink_properties`, `format`, `rate`, `channels`, `channel_map`. — [pipewire-pulse-module-null-sink(7)](https://docs.pipewire.org/page_pulse_module_null_sink.html)
- `module-remap-source`: `source_name`, `source_properties`, `master`, `master_channel_map`, `format`, `rate`, `channels`, `channel_map`, `resample_method`, `remix`. It is backed by `libpipewire-module-loopback` ("SEE ALSO"). — [pipewire-pulse-module-remap-source(7)](https://docs.pipewire.org/page_pulse_module_remap_source.html)
- `module-virtual-source`: `source_name`, `source_properties`, `master`, `uplink_sink` (optional), `channels`, `channel_map`, `use_volume_sharing`, `force_flat_volume`. It is also implemented on top of `libpipewire-module-loopback`. — [pipewire-pulse-module-virtual-source(7)](https://docs.pipewire.org/page_pulse_module_virtual_source.html)
- Other soundboards use these: Soundpad-linux "loads a null sink as a mix bus, then a remap-source built from that sink's monitor, which Discord sees as a microphone." — [Konzumik/soundpad-linux](https://github.com/Konzumik/soundpad-linux)

**App-owned stream as the source.** In a Linux-SoundBoard PR (Nov 2026), the virtual mic was rewritten so that "The virtual mic is now a single PipeWire stream with media.class=Audio/Source … No playback stream writes into the mic anymore, and no pactl module is loaded." — [germanua/Linux-SoundBoard PR #32](https://github.com/germanua/Linux-SoundBoard/pull/32). OzzSoundBoard (C++23/Qt6) "publishes an Audio/Source node that can be set as the system default input." — [Ozzadar/OzzSoundBoard](https://github.com/Ozzadar/OzzSoundBoard)

**Relevant node properties** — [pipewire-props(7)](https://docs.pipewire.org/page_man_pipewire-props_7.html)
- `node.passive`: "This is a passive node and so it should not keep sinks/sources busy". It is typically used for filters in front of a sink or source.
- `node.dont-reconnect`: "When the node has a target configured and the target is destroyed, destroy the node as well". It also prevents moves.
- `target.object`: a node.name or object.serial. It replaces the deprecated `node.target`.
- `object.linger`: "If the object should outlive its creator."
- `node.always-process`: the node is always joined with a driver "even when nothing is linked to the node".
- `priority.session`: the priority "for selecting this node as the default source or sink."
- `node.link-group`: "Nodes from the same link group are not automatically linked to each other by the session manager". Its documented purpose is avoiding feedback loops.
- `monitor.channel-volumes`: "The volume of the input channels is applied to the volume of the monitor ports."

### Inferences
- **Pros and cons, as a design matrix:**
  - *null-audio-sink as `Audio/Source/Virtual`*: zero DSP, many writers can be linked to its input ports and PipeWire sums them at the port. It persists in config (`context.objects`), or for runtime use via `pw-cli create-node adapter '{ factory.name=support.null-audio-sink node.name=miko-mic media.class=Audio/Source/Virtual audio.position=[FL FR] object.linger=true }'`. That command is derived from the adapter/factory syntax in the config example above and was not tested here. Con: it has no gain or mixing control of its own, so per-input volume must come from the feeding streams. It also needs explicit links, because WirePlumber does not auto-route arbitrary streams into its input ports. And it is a "feeder stream into a source" topology (see the Discord gotcha in Q2).
  - *loopback*: the best way to bring the **real mic** into a bus, because it is session-manager-aware (it re-targets when the mic disappears unless `node.dont-reconnect`). It adds one stream→stream hop. Use `node.passive = true` on the capture side so the mic is not kept busy when nothing listens.
  - *filter-chain*: a single node that both mixes (builtin `mixer`, up to 8 inputs with per-input `Gain N` controls) and applies EQ, compression and noise suppression. Con: the graph shape is fixed at load time (changing it means reloading the module). Inputs arrive as channels of the capture stream, so mixing N independent stereo sources means a capture stream with 2N channels and `audio.position` like `[AUX0 … AUXn]`. That is workable but unusual.
  - *combine-stream (`combine.mode = source`)*: designed for channel aggregation of multiple devices, with mixing only since 1.4. It is less suitable than filter-chain or app-side mixing for a mic+FX mix.
  - *pactl modules*: the right tool when the controller must speak only libpulse (e.g., an existing PulseAudio-API app). On PipeWire they are just front-ends to the native modules above. `pactl load-module module-null-sink media.class=Audio/Source/Virtual sink_name=… channel_map=front-left,front-right` is a widely used PipeWire-specific trick that turns the "null sink" into a virtual source. It comes from background knowledge of the PipeWire wiki "Virtual Devices" page, which could not be fetched this session.
  - *App-owned `pw_stream` with `media.class=Audio/Source`*: the app does mixing, ducking, gain and effects in its own RT callback. The result is one node with no external links to manage, it disappears cleanly when the app exits, and it avoids the Discord bug. Con: the app must run a real-time-safe process callback and capture the real mic itself, through a second capture stream.
- For a dedicated mixer app, the most robust pattern seems to be: an app-owned `Audio/Source` stream (output to apps) + an app-owned capture stream (`target.object` = real mic) + an app-owned playback stream (`target.object` = headphones, for monitoring), with all mixing inside the app. That gives full per-source gain, metering and ducking, and no reliance on WirePlumber linking.

### Gaps
- The PipeWire wiki "Virtual Devices" page and the ArchWiki PipeWire page (both blocked) could not be checked verbatim for the current recommended `pactl`/`pw-cli` recipes.
- No source was found on whether WirePlumber 0.5 will auto-link a new `Stream/Output/Audio` into an `Audio/Source/Virtual` node when `target.object` points to it. By default, playback streams link to sinks.

---

## Q2. How do apps distinguish "Audio/Source" vs "Audio/Source/Virtual" vs monitor sources? Common gotchas

### Takeaway
To WirePlumber and pipewire-pulse, `Audio/Source/Virtual` is a first-class source class. It is eligible as the default source and is exposed to PulseAudio-API clients as a normal source. A sink's *monitor*, by contrast, is reported to PulseAudio clients as "monitor of sink X", and Chromium-based apps (Chrome, Electron, so likely Discord desktop) deliberately refuse monitor inputs. That is why the PulseAudio-era null-sink + `.monitor` approach needs a remap-source in front of it. Other gotchas: Discord behaves oddly when a playback "feeder" stream writes into the virtual mic, Krisp/noise suppression eats sound effects, double capture shows up in OBS, the pulse-server enforces a minimum quantum, and Bluetooth output adds latency to monitoring.

### Cited Findings
- WirePlumber 0.5.18's default-node selection treats `Audio/Source/Virtual` as a candidate source. `pushSelectDefaultNodeEvent(..., "audio.source", "out", { "Audio/Source", "Audio/Source/Virtual", "Audio/Duplex", "Audio/Sink" })` means sinks (via monitor ports) are also candidates. Video uses `"Video/Source", "Video/Source/Virtual"`. — [WirePlumber default-nodes/rescan.lua (installed at /usr/share/wireplumber/scripts/default-nodes/rescan.lua)](https://gitlab.freedesktop.org/pipewire/wireplumber/-/blob/master/src/scripts/default-nodes/rescan.lua)
- A forum `pw-dump` shows a virtual source created by the stack as `media.class = "Audio/Source"` with `node.virtual = "true"`. So "virtual" is expressed either by the media.class suffix or by the `node.virtual` property. — [Arch Linux forums thread 290814](https://bbs.archlinux.org/viewtopic.php?id=290814)
- Chromium on Linux refuses monitor inputs. A Chromium change titled "PulseAudio: Filter out unavailable inputs and refuse to open monitor inputs" is cited as the cause, along with Chromium issues 931749 ("could not start audio source") and 1155954 (a proposed `--allow-monitor-inputs` flag). — [w3c public-webrtc-logs, Sep 2020](https://lists.w3.org/Archives/Public/public-webrtc-logs/2020Sep/0103.html); [gist "Chromium and Chrome refuse to list or capture monitor devices on Linux"](https://gist.github.com/53e00c6765aa256362fb52c08e82d189)
- The documented workaround is `module-remap-source` over the monitor (e.g., `master=virtmic.monitor source_name=virtmic`), so Chromium sees a non-monitor source. — [gist 53e00c67](https://gist.github.com/53e00c6765aa256362fb52c08e82d189); [Chromium media-dev thread](https://groups.google.com/a/chromium.org/g/media-dev/c/TrQViZJncVA/m/M-ebc0veBAAJ). There are reports of *silence* with that remap method in Chromium 104 / MediaRecorder. — [guest271314/SpeechSynthesisRecorder #17](https://www.github.com/guest271314/SpeechSynthesisRecorder/issues/17); [media-dev "MediaRecorder records only silence for remapped null sink"](https://groups.google.com/a/chromium.org/g/media-dev/c/TrQViZJncVA/m/CaXwKZ-ZAAAJ)
- A community guide states that the monitor block "has been lifted" and is controlled by Chrome flag `#pulseaudio-loopback-for-screen-share`. — [edisionnano/Screenshare-with-audio-on-Discord-with-Linux](https://github.com/edisionnano/Screenshare-with-audio-on-Discord-with-Linux). This conflicts with the older sources above, and the current Chromium behavior was not verified.
- **Discord gotcha (Nov 2026):** "Discord does not create `discord_capture` for screen-share audio while the `linuxsoundboard.virtual_mic_feeder` stream exists." Bisecting showed the playback (`Stream/Output/Audio`) feeder alone caused it. The fix was a single `pw_stream` with `media.class=Audio/Source`. A stale null sink "left by an older version or a crashed engine owns the same node name, so it is unloaded once at startup." The maintainer closed the PR on Nov 21, 2026, saying the next version changes the audio architecture. — [germanua/Linux-SoundBoard PR #32](https://github.com/germanua/Linux-SoundBoard/pull/32)
- Discord desktop uses "a Node plugin with its own WebRTC stack" for capture, separate from Chromium's, so the Discord client and Chrome can differ. — [Arch bug FS#70989](https://bugs.archlinux.org/task/70989). In Vesktop/venmic, a report says screen-share listed no PipeWire audio sources including virtual devices. — [Vencord/venmic #24](https://github.com/Vencord/venmic/issues/24)
- pw-soundboard known issues: Discord's **Krisp noise suppression may cut sound effects**, so set it to Standard or off. **OBS can record the sounds twice** (desktop audio + virtual mic), so send the speaker output to real hardware, and EasyEffects users should exclude the app. — [TheYopi/pw-soundboard README](https://github.com/TheYopi/pw-soundboard)
- pipewire-pulse quantum floor: 1.5.84 "Increase min.quantum to 256/48000. (#4875)". The pulse.conf comments list `pulse.min.quantum = 256/48000 # 5.3ms`, `pulse.default.req = 960/48000 # 20 milliseconds`, and a VM override `pulse.min.quantum = 1024/48000 # 22ms`. — [PipeWire NEWS](https://github.com/PipeWire/pipewire/blob/master/NEWS); local `/usr/share/pipewire/pipewire-pulse.conf` (1.6.9)
- 1.5.81: "node.terminal and node.physical properties are now copied to the ports to make it possible to create virtual sources and sinks for JACK applications." So JACK clients (via pw-jack) can see a virtual mic as "physical" capture ports. — [PipeWire NEWS](https://github.com/PipeWire/pipewire/blob/master/NEWS)
- `node.link-group` keeps nodes in the same group from being auto-linked to each other, which is the documented guard against feedback loops. — [pipewire-props(7)](https://docs.pipewire.org/page_man_pipewire-props_7.html)

### Inferences
- **Use a real `Audio/Source*` node, not a monitor.** Exposing the mix as `Audio/Source/Virtual` (null-audio-sink) or `Audio/Source` (stream or loopback playback side) avoids the Chromium monitor filter entirely. This is the reason modern PipeWire soundboards moved away from null-sink+monitor.
- **The Discord feeder-stream issue argues for the app-owned-source design.** Mixing in-process and publishing one `Audio/Source` stream avoids any `Stream/Output/Audio` node targeting the virtual mic. Loopback-based designs also create a `Stream/Output/Audio` ("output.*") node, so they may trigger the same Discord behavior. This was not verified.
- **Sample rate:** the reference graph is locked to 48 kHz (`clock.allowed-rates [ 48000 ]`). Clips should be decoded and resampled to 48 kHz in-app (as pw-soundboard does, "resampled to 48 kHz stereo") to avoid adapter resampling cost. Channel mismatches (mono USB mic `mono-fallback` vs stereo bus) are up- or downmixed by the adapter unless `stream.dont-remix = true`.
- **Echo, the feedback loop:** never capture the virtual mic (or the default source, which may *become* the virtual mic if it has the highest `priority.session`) into itself. Capture the real mic by explicit `target.object` and set a low `priority.session`, or leave the default untouched, unless the user wants the virtual mic as the system default.
- **Echo, hearing yourself:** the user should hear clips but normally not their own voice. Route only the clip mix to headphones, and keep the mic out of the monitor path.
- **Bluetooth monitoring:** the user's current default sink is Bluetooth. Local monitoring of clips over BT will lag noticeably behind what Discord receives (typical A2DP latency is well over 100 ms; general knowledge, not sourced here).
- **Flatpak:** Flatpak Discord, browsers, and OBS normally use the PulseAudio socket (pipewire-pulse), so they see all sources including virtual ones. The native-protocol `libpipewire-module-portal` / `module-access` path (installed in 1.6.9) gates Flatpak access to the native PipeWire socket. A controller app shipped as a Flatpak that needs to create links or nodes on the native protocol would need appropriate sandbox permissions. This is inferred and not verified against Flatpak manifests.

### Gaps
- It was not confirmed whether current Chrome (2026) still hides monitor sources, given the conflicting sources above.
- No official Discord statement was found on which PulseAudio/PipeWire source classes it enumerates. There was also no confirmation of whether the PR #32 behavior affects loopback-based virtual mics.
- No source verified how pipewire-pulse maps `Audio/Source/Virtual` into the PulseAudio source list (flags, `node.virtual`). Its practical visibility is supported only by soundboard READMEs.

---

## Q3. How to route links programmatically: pw-link, WirePlumber 0.5 scripts and config, the libpipewire C API, Rust (pipewire-rs), Python, libpulse

### Takeaway
Use `pw-link` for scripts. Use WirePlumber 0.5 SPA-JSON `.conf` rules for persistent policy, and 0.5 Lua components for event-driven policy. Use libpipewire (`pw_stream`, `pw_filter`, the link-factory) for an app. In Rust, the official `pipewire` crate is at 0.10.1 (Aug 2026), has 4M+ downloads, and is the de-facto choice. The pure-Rust `pipewire-native` client (0.2.0) is experimental. Python has no mature native libpipewire binding; use `pulsectl` (libpulse) or CLI wrappers. libpulse via pipewire-pulse remains a valid control plane for loading modules and moving streams, but it cannot create arbitrary port links.

### Cited Findings
- `pw-link` (1.6.9): list with `-o/-i/-l` (outputs, inputs, links), `-t/--latency` ("List port latencies"), `-m/--monitor`, `-I/--id`, `-v`. Connect with `pw-link [options] output input`, with `-L/--linger` (default unless `-m`), `-P/--passive`, `-p/--props=PROPS` (JSON), `-w/--wait`. Disconnect with `pw-link -d output input` or `pw-link -d link-id`. — local `pw-link --help` (PipeWire 1.6.9)
- PipeWire 1.4.0: "link-factory now checks that the port and node belong together." "Error reporting when making links was improved." 1.5.81: "The link negotiation code was refactored and improved… Drivers now always have a lower priority in deciding the final format." "pw-stream and pw-filter will now refuse to queue a buffer that was not dequeued before." "Backwards compatibility with the v0 protocol was removed." — [PipeWire NEWS](https://github.com/PipeWire/pipewire/blob/master/NEWS)
- **WirePlumber 0.5 migration:** "Lua configuration is gone", and a 0.4 `wireplumber.conf` with `config/lua` components fails with "…is likely an old WirePlumber 0.4 config and is not supported anymore." Config is now SPA-JSON in `~/.config/wireplumber/wireplumber.conf.d/`. Custom scripts become `wireplumber.components` entries with `type = script/lua` and a `provides` name, which a profile requires (e.g., `custom.my-script = required`). Scripts live in `~/.local/share/wireplumber/scripts/` (XDG). Rules use `matches` / `actions` / `update-props`, with `~` for regex. Linking options moved to `wireplumber.settings`, e.g. `linking.allow-moving-streams = false`, and can be changed at runtime with `wpctl`. — [WirePlumber migration guide](https://pipewire.pages.freedesktop.org/wireplumber/daemon/configuration/migration.html)
- WirePlumber linking settings: `linking.allow-moving-streams` (true; lets "default" metadata `target.object` move streams), `linking.follow-default-target` (true), `linking.pause-playback` (true, via MPRIS), `linking.role-based.duck-level` (0.3, when `policy.linking.role-based` is enabled), `stream.restore-props` / `stream.restore-target` (true). `wpctl settings` lists, changes, saves and resets them. — [WirePlumber settings](https://pipewire.pages.freedesktop.org/wireplumber/daemon/configuration/settings.html)
- WirePlumber Lua object selection: `Interest { type = "node", Constraint { "node.name", "matches", "alsa*", type = "pw-global" } }` passed to an `ObjectManager`. Verbs are `equals`, `matches`, and `in-list`. `ObjectManager:lookup{...}` returns one object. — [WirePlumber Lua Object Interest API](https://pipewire.pages.freedesktop.org/wireplumber/scripting/lua_api/lua_object_interest_api.html). The installed 0.5.18 scripts are organized into event-hook directories (`client/`, `default-nodes/`, `device/`, `linking/`, `monitors/`, `node/`, `lib/`). — local `/usr/share/wireplumber/scripts/`
- **Rust:** crate `pipewire` 0.10.1 (updated 2026-08-19, ~4.14M downloads) and `libspa` 0.10.1, repo gitlab.freedesktop.org/pipewire/pipewire-rs. The docs.rs build of 0.10.1 *failed* and links to an old successful build. Its dependencies are `pipewire-sys ^0.10`, `libspa ^0.10`, `bitflags ^2`, `rustix ^1.1`. The README says: "These bindings are providing a safe API that can be used to interface with PipeWire." — [crates.io API: pipewire](https://crates.io/crates/pipewire); [docs.rs/pipewire](https://docs.rs/pipewire/latest/pipewire/)
- Crate `pipewire-native` 0.2.0 (2026-09-30, created 2025-09-09, ~3.8k downloads) is "A Rust implementation of the PipeWire client library" (repo pipewire/pipewire-native-rs on freedesktop GitLab). Crate `wireplumber` is 0.0.1 from 2023 with no repo. `libpulse-binding` is 2.30.1 (2025-04-19, ~7.36M downloads). — [crates.io: pipewire-native](https://crates.io/crates/pipewire-native); [crates.io: wireplumber](https://crates.io/crates/wireplumber); [crates.io: libpulse-binding](https://crates.io/crates/libpulse-binding)
- pw-soundboard (Rust/egui) talks "to the PipeWire API directly", and notes that `libpipewire` is not bundled in the AppImage "so it must match the system's PipeWire". soundpad-linux (Rust) uses the PulseAudio modules. — [TheYopi/pw-soundboard](https://github.com/TheYopi/pw-soundboard); [Konzumik/soundpad-linux](https://github.com/Konzumik/soundpad-linux)
- **Python:** `pipewire_python` 0.2.3 is a "Python controller, player and recorder via pipewire's commands" (it wraps the CLI tools). `pulsectl` is 24.12.0 and `pulsectl-asyncio` 1.3.2 (libpulse). — [PyPI pipewire-python](https://pypi.org/project/pipewire-python/); [PyPI pulsectl](https://pypi.org/project/pulsectl/); [PyPI pulsectl-asyncio](https://pypi.org/project/pulsectl-asyncio/)
- 1.6.0 is "API and ABI compatible with previous 1.4.x releases", but "Support for v0 clients was removed." — [PipeWire NEWS](https://github.com/PipeWire/pipewire/blob/master/NEWS)

### Inferences
- **A sample WirePlumber 0.5 rule fragment** to pin properties of a virtual mic, using the documented `matches`/`actions`/`update-props` syntax; the property choice is illustrative:
```
# ~/.config/wireplumber/wireplumber.conf.d/50-miko-mic.conf
node.rules = [
  { matches = [ { node.name = "miko-mic" } ]
    actions = { update-props = { priority.session = 500  node.description = "Miko Virtual Mic" } } }
]
```
- **pw-link shell recipe** (port names follow `node.name:port`, e.g. `capture_FL`, `playback_FL`, `input_FL`, `monitor_FL`; confirm with `pw-link -io`):
```
pw-link "alsa_input.usb-BLUE_MICROPHONE_…mono-fallback:capture_MONO" "miko-mic:input_FL"
pw-link "alsa_input.usb-BLUE_MICROPHONE_…mono-fallback:capture_MONO" "miko-mic:input_FR"
pw-link "soundboard-player:output_FL" "miko-mic:input_FL"
pw-link "soundboard-player:output_FR" "miko-mic:input_FR"
```
  Links made by `pw-link` linger by default, but they are destroyed when either node goes away, and nothing re-creates them on reconnect (e.g., USB mic replug). A daemon that watches the registry (`pw-link -m`, or a registry listener in code) is needed for robustness.
- **C (libpipewire)**: the typical app-side primitives are `pw_stream_new_simple()` with props `PW_KEY_MEDIA_CLASS="Audio/Source"`, `PW_KEY_NODE_NAME`, and `PW_KEY_NODE_DESCRIPTION`, connected with `PW_DIRECTION_OUTPUT` and `PW_STREAM_FLAG_AUTOCONNECT|MAP_BUFFERS|RT_PROCESS` (this publishes a source). Next is a capture `pw_stream` with `PW_KEY_TARGET_OBJECT` = the mic. For explicit links, use `pw_core_create_object(core, "link-factory", PW_TYPE_INTERFACE_Link, PW_VERSION_LINK, props{link.output.port, link.input.port, object.linger})` after discovering port IDs via a `pw_registry` listener. `pw_filter` is the alternative for DSP nodes with arbitrary ports. This follows standard libpipewire usage and the PipeWire examples. These exact calls were not re-verified against the 1.6 headers this session.
- **Rust maturity:** `pipewire` 0.10.x wraps `pw_main_loop`/`pw_thread_loop`, `Context`, `Core`, `Registry`, `stream::Stream`, `filter`, `link`, and properties via `pipewire-sys`. Real soundboards ship with it. The docs.rs failure looks like a build-environment issue (missing system lib), not a crate-quality one, so read the docs from the freedesktop-hosted pages or build locally. Expect breaking changes between 0.x minor versions.
- **libpulse as control plane:** `pactl load-module`/`unload-module`, `move-source-output`, and `set-default-source` all work over pipewire-pulse. That is a stable, well-bound API (`libpulse-binding`, `pulsectl`), but it has no concept of PipeWire port-level links or of `Audio/Source/Virtual` input ports.
- **WirePlumber GObject API:** libwireplumber-0.5 (C, GObject-introspectable) is the other programmatic route (`WpObjectManager`, `WpLink`). No maintained Rust binding exists (the `wireplumber` crate is a 2023 placeholder).

### Gaps
- No primary page for the WirePlumber 0.5 Lua `Link` constructor or the linking-hook API was fetched. The interest/ObjectManager page does not cover link creation.
- No native, maintained Python binding to libpipewire was found. It is unknown whether PyGObject + WirePlumber GIR (`Wp-0.5`) is packaged in Debian.
- pipewire-rs changelog and API stability notes for 0.9→0.10 could not be read (GitLab blocked).

---

## Q4. Latency: quantum and clock settings, achievable round-trip latency, real-time scheduling, PIPEWIRE_LATENCY, pro-audio, pw-jack

### Takeaway
Per-hop graph latency is `quantum / rate`. The defaults are 1024/48000 (~21.3 ms), with `min-quantum` 32 and `max-quantum` 2048. Apps can request lower latency with `node.latency` or `PIPEWIRE_LATENCY`. PulseAudio-API clients such as Discord and Chrome are floored at 256/48000 (~5.3 ms) since 1.5.84. Real-time scheduling comes from `libpipewire-module-rt` (rt.prio 88, nice −11, rtkit fallback). Round trips of about 6–7 ms at quantum 64 are reported on good hardware, but these are anecdotal. JACK apps run through `pw-jack` or the 1.4+ native JACK server.

### Cited Findings
- 1.6.9 `pipewire.conf` defaults (commented): `default.clock.rate = 48000`, `default.clock.allowed-rates = [ 48000 ]`, `default.clock.quantum = 1024`, `default.clock.min-quantum = 32`, `default.clock.max-quantum = 2048`, `default.clock.quantum-limit = 8192`, `default.clock.quantum-floor = 4`. `link.max-buffers = 16` ("version < 3 clients can't handle more"). The `libpipewire-module-rt` block sets `nice.level = -11`, `rt.prio = 88`, and `#rtkit.enabled = true`. A VM override sets `default.clock.min-quantum = 1024`. — local `/usr/share/pipewire/pipewire.conf` ([mirror](https://github.com/PipeWire/pipewire/blob/master/src/daemon/pipewire.conf.in))
- Env vars: `PIPEWIRE_LATENCY` "Sets a specific latency for a stream or filter. This is only a suggestion but the configured latency will not be larger." `PIPEWIRE_QUANTUM` "Forces a specific rate and buffer-size for the stream or filter." `PIPEWIRE_RATE` is a suggestion, switched "when the graph is idle". `PIPEWIRE_NODE` targets a specific object.serial or node.name. `PIPEWIRE_PROPS` adds properties. `DISABLE_RTKIT` "Disables the use of RTKit or the Realtime Portal for realtime scheduling." — [pipewire(1)](https://docs.pipewire.org/page_man_pipewire_1.html)
- Node properties: `node.latency` is "a suggested latency … as a fraction" (e.g., 1024/48000) and may be forced higher. `node.lock-quantum` locks the graph quantum while the node is active. `node.force-quantum` forces a quantum, where "the last to activate wins" and 0 removes it. — [pipewire-props(7)](https://docs.pipewire.org/page_man_pipewire-props_7.html)
- Runtime control: the `settings` metadata exposes `clock.quantum`, `clock.min-quantum`, `clock.max-quantum`, `clock.force-quantum`, and `clock.force-rate` (e.g., `pw-metadata -n settings 0 clock.force-quantum 128`). — local `pw-metadata -n settings` output (1.6.9)
- pulse-server: `pulse.min.req = 256/48000 # 5.3ms`, `pulse.default.req = 960/48000 # 20 milliseconds`, `pulse.min.quantum = 256/48000 # 5.3ms`, raised to 256/48000 in 1.5.84 (#4875). — local `/usr/share/pipewire/pipewire-pulse.conf`; [PipeWire NEWS](https://github.com/PipeWire/pipewire/blob/master/NEWS)
- Async processing (1.2.0, 2024-06-27): nodes can be scheduled asynchronously, using the previous cycle's output, which "adds one cycle of latency but it can avoid having some nodes blocking the processing graph". Non-RT streams and filters use it. 1.5.81: "Async links now correctly report 1 extra quantum of latency." — [PipeWire 1.2 coverage (alternativeto)](https://alternativeto.net/news/2024/6/pipewire-1-2-brings-asynchronous-processing-explicit-sync-metadata-and-more); [PipeWire NEWS](https://github.com/PipeWire/pipewire/blob/master/NEWS)
- 1.6 adds "Loops now have locking with priority inversion… better real-time behaviour because inter-thread synchronization does not have to pass eventfd/epoll", and "rlimits can now be set in the config file". JACK apps keep RT priorities across fork (RESET_ON_FORK disabled). — [PipeWire NEWS](https://github.com/PipeWire/pipewire/blob/master/NEWS)
- 1.4.0 (2025-03-06): native JACK server implementation (`pipewire_jackserver`) and a JACK control API. `client-rt.conf` was merged into `client.conf`. — [alternativeto: PipeWire 1.4.0](https://alternativeto.net/news/2025/3/pipewire-1-4-0-released-with-risc-v-support-midi2-support-bluetooth-improvements-and-more); [PipeWire NEWS](https://github.com/PipeWire/pipewire/blob/master/NEWS)
- Measured round trip: one user reports ~6.5 ms with buffer 64 (jack_iodelay), similar to JACK. — [Arch forums 270879](https://bbs.archlinux.org/viewtopic.php?id=270879). Another user measured 70 ms round trip as "far too high" and estimated ~21–25 ms for 512/48 kHz including system latency. — [Ardour discourse](https://discourse.ardour.org/t/trouble-with-latency-compensation-and-pipewire/108177). "Just because your interface is capable of 64/48000 doesn't mean your system is." — [Ubuntu discourse](https://discourse.ubuntu.com/t/how-to-best-switch-between-normal-and-lowlatency-sound-in-ubuntu-studio/60041)
- `pw-link -t` lists port latencies. — local `pw-link --help`

### Inferences
- **Budget for a soundboard virtual mic:** real mic (ALSA, one quantum) → app/loopback (same cycle if synchronous) → virtual source → Discord (pulse client, ≥256/48000 and in practice its own ~10–20 ms WebRTC framing) → network. The PipeWire part is small next to Discord's codec and jitter buffer. A quantum of 256 (5.3 ms) is a reasonable target. Going to 64 matters only for live monitoring of one's own voice, which a soundboard usually does not need.
- An app can set `node.latency = "256/48000"` on its streams rather than forcing the global quantum, so other apps keep power-efficient defaults. Use `node.force-quantum` only in a "low-latency mode".
- **Pro-audio profile:** WirePlumber exposes an ALSA card profile "Pro Audio" that presents raw device channels (AUX0…) without UCM mixing. It is useful for multichannel interfaces, not needed for a USB mic. This is background knowledge; the ArchWiki page could not be fetched.
- **pw-jack:** `pipewire-jack` is installed, so `pw-jack <app>` (e.g., Carla) runs JACK clients on the PipeWire graph. Since 1.5.81, virtual sources and sinks can appear to JACK apps as physical/terminal ports.

### Gaps
- No controlled, reproducible PipeWire round-trip benchmark was found. All figures are single-user reports with unspecified hardware.
- The exact current text on the "Pro Audio" profile and the rtkit vs `rtprio` limits setup (ArchWiki, PipeWire wiki "Performance tuning") could not be read.

---

## Q5. Monitoring soundboard clips locally while sending them to the virtual mic, and in-graph effects

### Takeaway
Send each clip twice: once into the virtual mic and once to the headphones sink. One way is two playback streams, or one stream plus a passive link from its output ports to both destinations. PipeWire allows fan-out from one output port to many input ports. In-graph effects use `filter-chain`: builtin biquads, `param_eq`, `convolver`, `delay`, `mixer`, `copy`, `ebur128`, `dcblock`, LADSPA, LV2, ffmpeg AVFilterGraph, and (1.6) ONNX models like silero VAD. Noise suppression via the shipped `source-rnnoise.conf` example and `libpipewire-module-echo-cancel` are available for the mic path.

### Cited Findings
- pw-soundboard plays sounds to headphones through a "Speakers" routing setting while feeding the virtual mic. It warns that OBS double-records if the speaker output is also captured, and recommends sending it to real hardware. — [TheYopi/pw-soundboard](https://github.com/TheYopi/pw-soundboard)
- `pw-link -P/--passive` creates passive links. `-L/--linger` keeps links after pw-link exits. — local `pw-link --help`
- `libpipewire-module-combine-stream` in `combine.mode = sink` makes "a new virtual sink that forwards audio to other sinks". It can serve as a "clips bus" that fans out to the virtual mic and to headphones. — [libpipewire-module-combine-stream(7)](https://docs.pipewire.org/page_module_combine_stream.html)
- Filter-chain builtins: biquads `bq_lowpass`, `bq_highpass`, `bq_bandpass`, `bq_lowshelf`, `bq_highshelf`, `bq_peaking`, `bq_notch`, `bq_allpass`, and `bq_raw` (coefficients via config). A parametric EQ "chains a number of biquads together. It is more efficient than specifying a number of chained biquads". The `convolver` ("usually used for reverbs or virtual surround") takes `blocksize`, `tailsize`, `gain`, `delay`, `filename`, `offset`, `length`, `channel`, `resample_quality`, and `latency`. `delay` can delay a signal, and "the copy builtin filter" duplicates a signal to multiple filters. LV2 controls use the symbols shown by `lv2info`, and LADSPA uses port names from `analyseplugin`. — [libpipewire-module-filter-chain(7)](https://docs.pipewire.org/page_module_filter_chain.html)
- 1.4.0: "The module-filter-chain graph code was moved to a separate filter-graph SPA plugin… EBUR128, param_eq and dcblock plugins were added… fftw for doing convolutions", and audioconvert can "insert extra filter-graphs in the processing pipeline". — [PipeWire NEWS](https://github.com/PipeWire/pipewire/blob/master/NEWS)
- 1.6.0: "The filter-graph has an ffmpeg and ONNX plugin. The ffmpeg plugin can run an audio AVFilterGraph. The ONNX plugin can run some models such as the silero VAD." The delay filter gained feedback and feedforward. Convolver latency now defaults sensibly ("0 by default and N/2 for hilbert"), and inline convolver filenames are supported. — [PipeWire NEWS](https://github.com/PipeWire/pipewire/blob/master/NEWS)
- 1.6.5 removed the `pipe` filter from filter-graph as "broken by design" and a security problem. — [Linuxiac 1.6.5](https://linuxiac.com/?p=212385)
- Shipped examples: `/usr/share/pipewire/filter-chain/source-rnnoise.conf`, `sink-eq6.conf`, `source-duplicate-FL.conf`, and others. The `libpipewire-module-echo-cancel` and `libpipewire-module-parametric-equalizer` man pages are installed (1.6.9). — local package contents
- 1.5.81: "Passive leaf nodes are now handled better. Now they will also run when the peer is active. (#4915)" — [PipeWire NEWS](https://github.com/PipeWire/pipewire/blob/master/NEWS)

### Inferences
- **A pure-config "Miko" graph** for a mic+clips virtual source with an EQ'd mic. The structure is derived from the documented filter-chain syntax, and the parameter values are illustrative and untested:
```
# ~/.config/pipewire/pipewire.conf.d/60-miko-mic.conf
context.modules = [
{ name = libpipewire-module-filter-chain
  args = {
    node.description = "Miko Virtual Mic"
    media.name       = "Miko Virtual Mic"
    filter.graph = {
      nodes = [
        { type = builtin name = hp  label = bq_highpass control = { "Freq" = 80.0 } }
        { type = builtin name = mix label = mixer       control = { "Gain 1" = 1.0 "Gain 2" = 0.7 } }
      ]
      links = [ { output = "hp:Out" input = "mix:In 1" } ]
      inputs  = [ "hp:In" "mix:In 2" ]   # ch0 = mic, ch1 = clips (mono example)
      outputs = [ "mix:Out" ]
    }
    capture.props  = { node.name = "miko_mic_in"  audio.position = [ AUX0 AUX1 ] stream.dont-remix = true node.passive = true }
    playback.props = { node.name = "miko-mic"     media.class = "Audio/Source" audio.position = [ MONO ] }
  }
}
]
```
  The capture side would then need explicit links (mic → `miko_mic_in:input_AUX0`, clips player → `input_AUX1`). In practice that makes app-side mixing simpler for a dedicated mixer application.
- **Monitoring design options:**
  - (a) App plays each clip into two `pw_stream`s, one to the virtual-mic path and one with `target.object` = the headphones. Volumes are independent, but the two decodes run in lockstep.
  - (b) One clip stream whose output ports are linked both to the virtual mic input and to the headphones sink. One output port can feed many links. Volume per destination is then not independent unless a filter is used.
  - (c) An app-internal mixer that writes the clip bus to a monitor playback stream and (clip bus + mic) to the `Audio/Source` stream. This is the most flexible, and it matches pro mixer designs (separate "monitor mix" and "stream mix").
- Runtime gain for filter-chain controls can be changed with `pw-cli set-param <node-id> Props '{ params = [ "mix:Gain 2" 0.5 ] }'`, the commonly used syntax for filter-chain control updates. This is background knowledge, not verified this session.
- ONNX silero VAD (1.6) could, in principle, drive auto-ducking of clips under speech inside the graph. No example of that was found.

### Gaps
- No primary-source example was found of fan-out monitoring for soundboards (most READMEs do not explain the mechanism).
- The exact `pw-cli set-param` syntax for filter-chain controls in 1.6 was not verified from docs.

---

## Q6. Graph and patchbay tools: qpwgraph, Helvum, Coppwr, Carla, current status

### Takeaway
qpwgraph (Qt, rncbc) is the most actively maintained general patchbay (v1.0.5 tag, commits in Nov 2026, packaged in Debian at 1.0.4). Coppwr (Rust/egui, a low-level PipeWire inspector and controller) is very active, with commits up to the research date. Helvum (GTK4, Rust, hosted on freedesktop GitLab) is packaged in Debian at 0.6.2, but its activity could not be verified. Carla (falkTX) has no release since v2.5.10 (Jul 2025), though its repo still has commits, and it has no installable candidate in the reference system's apt sources.

### Cited Findings
- qpwgraph: GitHub `rncbc/qpwgraph`, last push 2026-11-12, not archived. Latest tags are v1.0.5, v1.0.4, v1.0.3, v1.0.2. The Debian candidate on the reference system is `1.0.4-1`. — [GitHub rncbc/qpwgraph](https://github.com/rncbc/qpwgraph); local `apt-cache policy`
- Helvum: Debian candidate `0.6.2+ds-2.1`. The crates.io `helvum` crate's latest is 0.4.99 (2023-12-09), "A GTK patchbay for pipewire". The project moved to freedesktop GitLab (pipewire/helvum), which was not reachable. — [crates.io helvum](https://crates.io/crates/helvum); local `apt-cache policy`
- Coppwr: GitHub `dimtpap/coppwr`, last push 2026-12-02, not archived. It is not in the reference system's apt sources and is not on crates.io under that name. — [GitHub dimtpap/coppwr](https://github.com/dimtpap/coppwr)
- Carla: latest GitHub release `v2.5.10` (2025-07-31), repo last push 2026-11-12. `apt-cache policy carla` shows "Candidate: (none)" on the reference system. — [GitHub falkTX/Carla](https://github.com/falkTX/Carla)

### Inferences
- For development, use `qpwgraph` for visual patching and saving and restoring "patchbay" link sets, `coppwr` for inspecting node and port properties, metadata, and the profiler, and the CLI tools (`pw-top` for per-node quantum, rate, and xruns, `pw-dump`, `pw-link -t`, `pw-mon`, `wpctl status`/`inspect`).
- Carla is useful as a pw-jack host for LV2/LADSPA effects. For a shipped product, filter-chain or in-app DSP avoids that dependency.

### Gaps
- Helvum's 2025–2026 upstream activity (GitLab blocked) and Coppwr's latest release version (only the push date was checked) are unverified.

---

## Q7. Latest PipeWire version and recent features relevant to this use case (1.2 / 1.4 / 1.6)

### Takeaway
The current stable series is **1.6.x**. 1.6.0 "Penicillin" was released on 2026-02-19, and point releases have reached at least 1.6.11, a Bluetooth security maintenance release. Debian testing/unstable ships 1.6.9. 1.4.x is in maintenance. Relevant features include the filter-graph split, mixing in combine-stream, and loopback latency config (1.4); the ffmpeg and ONNX filter-graph plugins, `audio.layout`, enforced `node.exclusive`, priority-inheritance loop locks, async-link latency reporting, and the pulse min.quantum of 256 (1.6); and async processing (1.2).

### Cited Findings
- 1.6.0 (2026-02-19): API/ABI compatible with 1.4.x. Highlights: LDAC decoder; SpanDSP PLC; safe POD parsing; metadata features; capability params; `audio.layout = "5.1"` shorthand; priority-inversion-safe loop locks; channel maps on ALSA; configurable resampler windows (blackman, kaiser); ffmpeg and ONNX filter-graph plugins; v0 clients removed; jack-tunnel autoconnect; `rlimits` in config; "node.exclusive is now enforced"; "node.reliable enables reliable transport"; and new pw-cat options. — [PipeWire NEWS](https://github.com/PipeWire/pipewire/blob/master/NEWS)
- The "Penicillin" codename and the 1.6.1, 1.6.5, 1.6.9, 1.6.10, and 1.6.11 point releases are reported by secondary coverage: 1.6.9 brought "Better Resampling Quality", 1.6.10 "JACK Crash Fixes", and 1.6.11 "ships with Bluetooth security fixes". — [news.erebion.eu: PipeWire 1.6.0 (Penicillin)](https://news.erebion.eu/c/linux/p/3277/pipewire-1-6-0-penicillin-released); [Linuxiac 1.6.9](https://linuxiac.com/?p=219463); [Linuxiac 1.6.10](https://linuxiac.com/pipewire-1-6-10-multimedia-framework-released-with-jack-crash-fixes/); [linuxcompatible 1.6.11](https://www.linuxcompatible.org/story/pipewire-1611-ships-with-bluetooth-security-fixes/)
- 1.4.0 (2025-03-06): filter-graph SPA plugin (EBUR128, param_eq, dcblock, fftw convolution); combine-stream can mix; latency config in loopback; `pulse.rules` can block playback and capture; native JACK server and JACK control API; pipewire-pulse system service; MIDI 2; RISC-V. — [PipeWire NEWS](https://github.com/PipeWire/pipewire/blob/master/NEWS); [alternativeto 1.4.0](https://alternativeto.net/news/2025/3/pipewire-1-4-0-released-with-risc-v-support-midi2-support-bluetooth-improvements-and-more)
- 1.2.0 (2024-06-27): async processing, `node.sync-group`, explicit sync, multiple data-loops, CPU affinity, and Snap support. — [alternativeto 1.2](https://alternativeto.net/news/2024/6/pipewire-1-2-brings-asynchronous-processing-explicit-sync-metadata-and-more)
- WirePlumber: 0.5.18 on Debian testing (local). The 0.5 series replaced Lua config with SPA-JSON. — [WirePlumber migration](https://pipewire.pages.freedesktop.org/wireplumber/daemon/configuration/migration.html)
- **Deprecated or obsolete:** `pipewire-media-session` was replaced by WirePlumber (background knowledge; Debian ships only wireplumber here). WirePlumber 0.4 Lua config files are not supported in 0.5 (sourced above). `node.target` is deprecated in favor of `target.object` ([pipewire-props(7)](https://docs.pipewire.org/page_man_pipewire-props_7.html)). The PipeWire v0 protocol was removed in 1.6 ([NEWS](https://github.com/PipeWire/pipewire/blob/master/NEWS)). Standalone PulseAudio recipes still work through pipewire-pulse, but they are legacy for new designs.

### Inferences
- Target **PipeWire ≥ 1.4** as the minimum (combine-stream mixing, filter-graph plugins, loopback latency config). Debian 13 "trixie" stable reportedly ships the 1.4 series, but that was not verified here. Rely on 1.6-only features (ONNX, `audio.layout`) only optionally.

### Gaps
- The official 1.6.10 and 1.6.11 release notes were not read directly (GitLab blocked). The newest NEWS on the GitHub master mirror only shows up to 1.6.0, because point releases live on the 1.6 branch. Whether a 1.7.x development series has started is unknown.

---

## Q8 (short comparison). Equivalent mechanisms on Windows and macOS

### Takeaway
Windows and macOS have no user-space "graph" equivalent to PipeWire. Making a virtual mic requires installing a driver: a kernel-mode WDM/WaveRT driver on Windows (VB-Cable, VAC, built on samples like SYSVAD), or a user-space Core Audio HAL AudioServerPlugIn on macOS (BlackHole and similar). On Linux, PipeWire creates virtual devices at runtime with no driver, from config or from an unprivileged app.

### Cited Findings
- Windows: SYSVAD "uses a 'virtual audio device' instead of an actual hardware-based adapter" (WDM), and the Simple Audio Sample exposes a speaker and a mic array using WaveRT. — [Microsoft Learn: SYSVAD sample](https://learn.microsoft.com/en-us/samples/microsoft/windows-driver-samples/sysvad-virtual-audio-device-driver-sample); [Microsoft Learn: Sample audio drivers](https://learn.microsoft.com/en-sg/WINDOWS-HARDWARE/DRIVERS/audio/sample-audio-drivers). A tutorial builds a virtual cable where "a virtual speaker communicates with the virtual microphone through a custom-implemented ring buffer". — [levelup.gitconnected tutorial](https://levelup.gitconnected.com/building-a-virtual-audio-cable-with-a-custom-wdm-driver-a-guide-to-kernel-mode-audio-device-25931fac999d). Virtual Audio Cable (Muzychenko) exposes a driver API and a Kernel Streaming filter API. — [VAC API manual](https://vac.muzychenko.net/en/manual/api.htm). Thesycon TVirtAudio is a commercial SDK. — [Thesycon](https://thesycon.de/eng/virtual_audiodriver.shtml)
- macOS: BlackHole is "a virtual audio loopback driver" with no added driver latency, for macOS 10.10+, Intel and Apple Silicon, with no kernel extensions. — [ExistentialAudio/BlackHole](https://github.com/ExistentialAudio/BlackHole). Apple's AudioServerPlugIn (HAL) API is used by loopback-style drivers. One project states that on recent macOS a paid Apple Developer Program membership is required to load custom HAL drivers. — [xcbuild/loopback](https://github.com/xcbuild/loopback)

### Inferences
- A cross-platform "Miko" design would use PipeWire nodes on Linux, a bundled or required third-party virtual cable driver on Windows (VB-Cable or a custom signed SYSVAD-derived driver, which needs EV code-signing), and a BlackHole-style HAL plugin on macOS. Only on Linux can the app own the virtual device lifecycle without privileged install.

### Gaps
- VB-Cable's architecture and API were not found in sources. Windows per-process loopback capture (`AUDIOCLIENT_ACTIVATION_TYPE_PROCESS_LOOPBACK`) and any newer Windows 11 virtual-audio APIs were not researched. That BlackHole uses AudioServerPlugIn is not stated explicitly in the fetched snippets; it is widely understood to, but unverified here.
