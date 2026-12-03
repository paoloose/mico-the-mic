//! The controller: single owner of all daemon state.

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::{Arc, mpsc};
use std::time::{Duration, Instant};

use mico_backend::{
    BackendConfig, BackendEvent, BackendRequest, DeviceClass, DeviceInfo, DeviceSelector,
    MicChannelMode, MicOpen,
};
use mico_clip::ImportOptions;
use mico_config::{ClipEntry, Config, Library};
use mico_core::ENGINE_RATE;
use mico_core::clip::{ClipData, ClipId};
use mico_core::dsp::db_to_lin;
use mico_core::engine::{
    Command, EngineConfig, EngineController, Event as EngineEvent, GainTarget, Retrigger, Route,
    VoiceKey, new_engine, ramp_frames,
};
use mico_ipc::{
    ClipInfo, ClipPatch, Device, ErrorCode, Event, Level, MeterPair, Meters, MuteTarget, PROTO,
    Request, Response, RetriggerName, RouteName, ServerEnvelope, Status, Switch, Target, Topic,
};

use crate::server::ClientId;
use crate::{Backend, DaemonOptions, StartBackend};

/// Ramp for level changes made by users.
const LEVEL_RAMP_MS: f32 = 30.0;

pub enum Msg {
    Connected {
        client: ClientId,
        tx: mpsc::Sender<ServerEnvelope>,
    },
    Disconnected(ClientId),
    Request {
        client: ClientId,
        id: u64,
        req: Request,
    },
    Backend(BackendEvent),
    ClipLoaded {
        clip: String,
        result: Result<(ClipData, mico_clip::ClipInfo), String>,
    },
    Tick,
    Shutdown,
}

struct Client {
    tx: mpsc::Sender<ServerEnvelope>,
    topics: HashSet<Topic>,
}

struct LoadedClip {
    key: VoiceKey,
    data: Option<Arc<ClipData>>,
    duration: f64,
    error: Option<String>,
}

struct LoadJob {
    clip: String,
    path: PathBuf,
}

pub struct Controller {
    opts: DaemonOptions,
    start: StartBackend,
    tx: mpsc::Sender<Msg>,
    config: Config,
    config_writable: bool,
    library: Library,
    library_writable: bool,
    engine: EngineController,
    backend: Option<Box<dyn Backend>>,
    restart_at: Option<Instant>,
    backoff: Duration,
    server: String,
    clips: HashMap<String, LoadedClip>,
    keys: HashMap<VoiceKey, String>,
    next_key: u64,
    playing: HashMap<String, u32>,
    clients: HashMap<ClientId, Client>,
    devices: Vec<DeviceInfo>,
    mic: Option<DeviceInfo>,
    monitor: Option<DeviceInfo>,
    consumers: u32,
    loader: mpsc::Sender<LoadJob>,
    /// Imports waiting for their clip to load: clip id -> (client, request id).
    pending_imports: HashMap<String, (ClientId, u64)>,
    warnings_extra: Vec<String>,
    state_dirty: bool,
    running: bool,
}

fn device(d: &DeviceInfo) -> Device {
    Device {
        name: d.name.clone(),
        description: d.description.clone(),
        class: match d.class {
            DeviceClass::Source => "source".into(),
            DeviceClass::Sink => "sink".into(),
        },
        api: d.api.clone(),
        is_default: d.is_default,
    }
}

fn selector(s: &str) -> DeviceSelector {
    match s {
        "" | "default" => DeviceSelector::Default,
        "none" => DeviceSelector::None,
        name => DeviceSelector::Named(name.to_string()),
    }
}

fn channel_mode(s: &str) -> MicChannelMode {
    match s {
        "left" => MicChannelMode::Left,
        "right" => MicChannelMode::Right,
        _ => MicChannelMode::MonoMix,
    }
}

fn mic_open(s: &str) -> MicOpen {
    if s == "always" {
        MicOpen::Always
    } else {
        MicOpen::OnDemand
    }
}

fn retrigger(s: &str) -> Retrigger {
    match s {
        "overlap" => Retrigger::Overlap,
        "toggle" => Retrigger::Toggle,
        _ => Retrigger::Restart,
    }
}

fn retrigger_name(s: &str) -> RetriggerName {
    match s {
        "overlap" => RetriggerName::Overlap,
        "toggle" => RetriggerName::Toggle,
        _ => RetriggerName::Restart,
    }
}

fn route(s: &str) -> Route {
    match s {
        "mic" => Route::MIC_ONLY,
        "monitor" => Route::MONITOR_ONLY,
        _ => Route::BOTH,
    }
}

fn route_name(s: &str) -> RouteName {
    match s {
        "mic" => RouteName::Mic,
        "monitor" => RouteName::Monitor,
        _ => RouteName::Both,
    }
}

fn route_str(r: RouteName) -> &'static str {
    match r {
        RouteName::Both => "both",
        RouteName::Mic => "mic",
        RouteName::Monitor => "monitor",
    }
}

fn retrigger_str(r: RetriggerName) -> &'static str {
    match r {
        RetriggerName::Restart => "restart",
        RetriggerName::Overlap => "overlap",
        RetriggerName::Toggle => "toggle",
    }
}

fn import_options(c: &Config) -> ImportOptions {
    ImportOptions {
        normalize: c.clips.normalize,
        target_lufs: c.clips.target_lufs,
        ..ImportOptions::default()
    }
}

fn spawn_loader(
    cache: PathBuf,
    opts: ImportOptions,
    tx: mpsc::Sender<Msg>,
) -> mpsc::Sender<LoadJob> {
    let (job_tx, job_rx) = mpsc::channel::<LoadJob>();
    std::thread::Builder::new()
        .name("mico-loader".into())
        .spawn(move || {
            while let Ok(job) = job_rx.recv() {
                let result = mico_clip::load(&job.path, ClipId(0), Some(&cache), &opts)
                    .map_err(|e| e.to_string());
                if tx
                    .send(Msg::ClipLoaded {
                        clip: job.clip,
                        result,
                    })
                    .is_err()
                {
                    break;
                }
            }
        })
        .expect("spawn loader");
    job_tx
}

impl Controller {
    pub fn new(
        opts: DaemonOptions,
        start: StartBackend,
        tx: mpsc::Sender<Msg>,
    ) -> Result<Self, String> {
        let mut warnings = Vec::new();
        let (config, config_writable) = match mico_config::load_config(&opts.paths.config_file) {
            Ok(l) => {
                if l.migrated
                    && let Err(e) = mico_config::save_config(&opts.paths.config_file, &l.value)
                {
                    warnings.push(e.to_string());
                }
                (l.value, true)
            }
            Err(e) => {
                tracing::error!(error = %e, "configuration not loaded; using defaults");
                warnings.push(format!("{e} — using default settings"));
                (Config::default(), false)
            }
        };
        let (library, library_writable) = match mico_config::load_library(&opts.paths.library_file)
        {
            Ok(l) => (l.value, true),
            Err(e) => {
                tracing::error!(error = %e, "clip library not loaded");
                warnings.push(e.to_string());
                (Library::default(), false)
            }
        };

        let (engine, rt) = new_engine(Self::engine_config(&config));
        let loader = spawn_loader(
            opts.paths.cache_dir.clone(),
            import_options(&config),
            tx.clone(),
        );
        let mut c = Self {
            opts,
            start,
            tx,
            config,
            config_writable,
            library,
            library_writable,
            engine,
            backend: None,
            restart_at: None,
            backoff: Duration::from_millis(500),
            server: String::new(),
            clips: HashMap::new(),
            keys: HashMap::new(),
            next_key: 1,
            playing: HashMap::new(),
            clients: HashMap::new(),
            devices: Vec::new(),
            mic: None,
            monitor: None,
            consumers: 0,
            loader,
            pending_imports: HashMap::new(),
            warnings_extra: warnings,
            state_dirty: true,
            running: true,
        };
        c.apply_levels(0);
        c.start_backend(rt)?;
        let ids: Vec<String> = c.library.clips.iter().map(|e| e.id.clone()).collect();
        for id in ids {
            c.queue_load(&id);
        }
        Ok(c)
    }

    fn engine_config(c: &Config) -> EngineConfig {
        EngineConfig {
            max_voices: c.clips.max_voices.clamp(1, 256),
            ..EngineConfig::default()
        }
    }

    fn backend_config(&self) -> BackendConfig {
        let a = &self.config.audio;
        BackendConfig {
            description: a.virtual_mic_name.clone(),
            latency_frames: a.latency_frames.clamp(32, 4096),
            mic: selector(&a.mic),
            monitor: selector(&a.monitor),
            mic_channel_mode: channel_mode(&a.mic_channel_mode),
            mic_open: mic_open(&a.mic_open),
            make_default: a.make_default,
            instance: format!("{}-{}", std::process::id(), ulid::Ulid::generate()),
            ..BackendConfig::default()
        }
    }

    fn start_backend(&mut self, rt: mico_core::engine::EngineRt) -> Result<(), String> {
        let tx = self.tx.clone();
        let sink: mico_backend::EventSink = Box::new(move |e| {
            let _ = tx.send(Msg::Backend(e));
        });
        match (self.start)(self.backend_config(), rt, sink) {
            Ok(b) => {
                self.backend = Some(b);
                self.restart_at = None;
                self.backoff = Duration::from_millis(500);
                Ok(())
            }
            Err(e) => Err(e.to_string()),
        }
    }

    /// Sends every level and mute from the config to the engine.
    fn apply_levels(&mut self, ramp: u32) {
        let m = self.config.mix.clone();
        let levels = [
            (GainTarget::MicIn, m.mic_db),
            (GainTarget::ClipsToMic, m.clips_to_mic_db),
            (GainTarget::ClipsToMonitor, m.clips_to_monitor_db),
            (GainTarget::MicToMonitor, m.mic_to_monitor_db),
            (GainTarget::Master, m.master_db),
            (GainTarget::MonitorMaster, m.monitor_db),
        ];
        for (t, db) in levels {
            let _ = self.engine.send(Command::SetGain {
                target: t,
                linear: db_to_lin(db),
                ramp_frames: ramp,
            });
        }
        for (t, muted) in [
            (GainTarget::MicIn, m.mic_muted),
            (GainTarget::ClipsToMic, m.clips_muted),
            (GainTarget::ClipsToMonitor, m.clips_muted),
            (GainTarget::MonitorMaster, m.monitor_muted),
        ] {
            let _ = self.engine.send(Command::SetMute { target: t, muted });
        }
    }

    pub fn run(&mut self, rx: mpsc::Receiver<Msg>) {
        while self.running {
            let Ok(msg) = rx.recv() else { break };
            self.handle(msg);
            // handle bursts before publishing state
            while let Ok(msg) = rx.try_recv() {
                self.handle(msg);
                if !self.running {
                    break;
                }
            }
            if self.state_dirty {
                self.state_dirty = false;
                self.broadcast(Topic::State, Event::Status(self.status()));
            }
        }
        if let Some(b) = self.backend.take() {
            b.shutdown();
        }
        self.engine.collect_garbage();
    }

    fn handle(&mut self, msg: Msg) {
        match msg {
            Msg::Connected { client, tx } => {
                self.clients.insert(
                    client,
                    Client {
                        tx,
                        topics: HashSet::new(),
                    },
                );
            }
            Msg::Disconnected(client) => {
                self.clients.remove(&client);
            }
            Msg::Request { client, id, req } => {
                if let Some(reply) = self.request(client, id, req) {
                    self.send_to(client, reply);
                }
            }
            Msg::Backend(e) => self.backend_event(e),
            Msg::ClipLoaded { clip, result } => self.clip_loaded(clip, result),
            Msg::Tick => self.tick(),
            Msg::Shutdown => self.running = false,
        }
    }

    fn send_to(&self, client: ClientId, env: ServerEnvelope) {
        if let Some(c) = self.clients.get(&client) {
            let _ = c.tx.send(env);
        }
    }

    fn broadcast(&self, topic: Topic, e: Event) {
        for c in self.clients.values().filter(|c| c.topics.contains(&topic)) {
            let _ = c.tx.send(ServerEnvelope::event(e.clone()));
        }
    }

    // ------------------------------------------------------------ periodic work

    fn tick(&mut self) {
        self.engine.collect_garbage();
        let mut events = Vec::new();
        self.engine.poll_events(|e| events.push(e));
        for e in events {
            self.engine_event(e);
        }
        if self
            .clients
            .values()
            .any(|c| c.topics.contains(&Topic::Meters))
        {
            let m = self.engine.meters();
            let pair = |r: mico_core::dsp::MeterReading| MeterPair {
                peak: r.peak_db[0].max(r.peak_db[1]),
                rms: r.rms_db[0].max(r.rms_db[1]),
            };
            self.broadcast(
                Topic::Meters,
                Event::Meters(Meters {
                    mic: pair(m.mic),
                    clips: pair(m.clips),
                    output: pair(m.output),
                    monitor: pair(m.monitor),
                    limiter_gr_db: m.limiter_gr_db,
                }),
            );
        }
        // supervise the backend
        if self.backend.as_ref().is_some_and(|b| b.is_finished()) {
            tracing::warn!("audio backend stopped; restarting");
            if let Some(b) = self.backend.take() {
                b.shutdown();
            }
            self.restart_at = Some(Instant::now() + self.backoff);
            self.state_dirty = true;
        }
        if let Some(at) = self.restart_at
            && Instant::now() >= at
        {
            self.restart_backend();
        }
    }

    fn restart_backend(&mut self) {
        // A fresh engine: the old real-time half died with the backend thread.
        let (engine, rt) = new_engine(Self::engine_config(&self.config));
        self.engine = engine;
        self.playing.clear();
        self.apply_levels(0);
        match self.start_backend(rt) {
            Ok(()) => tracing::info!("audio backend restarted"),
            Err(e) => {
                self.backoff = (self.backoff * 2).min(Duration::from_secs(5));
                self.restart_at = Some(Instant::now() + self.backoff);
                tracing::warn!(error = %e, retry_in = ?self.backoff, "backend restart failed");
            }
        }
        self.state_dirty = true;
    }

    fn engine_event(&mut self, e: EngineEvent) {
        match e {
            EngineEvent::VoiceStarted { key, .. } => {
                if let Some(id) = self.keys.get(&key).cloned() {
                    *self.playing.entry(id.clone()).or_default() += 1;
                    self.broadcast(Topic::Voices, Event::ClipStarted { clip: id });
                }
            }
            EngineEvent::VoiceEnded { key, .. } => {
                if let Some(id) = self.keys.get(&key).cloned() {
                    if let Some(n) = self.playing.get_mut(&id) {
                        *n = n.saturating_sub(1);
                        if *n == 0 {
                            self.playing.remove(&id);
                        }
                    }
                    self.broadcast(Topic::Voices, Event::ClipEnded { clip: id });
                }
            }
            EngineEvent::VoiceStolen { .. } | EngineEvent::VoiceDropped { .. } => {}
        }
    }

    fn backend_event(&mut self, e: BackendEvent) {
        match e {
            BackendEvent::Ready { server } => self.server = server,
            BackendEvent::Devices(d) => {
                self.devices = d;
                self.broadcast(
                    Topic::State,
                    Event::Devices {
                        devices: self.devices.iter().map(device).collect(),
                    },
                );
            }
            BackendEvent::MicConnected(d) => {
                self.mic = Some(d);
                let _ = self.engine.send(Command::SetMicPresent(true));
            }
            BackendEvent::MicLost { .. } => {
                self.mic = None;
                let _ = self.engine.send(Command::SetMicPresent(false));
            }
            BackendEvent::MonitorConnected(d) => self.monitor = d,
            BackendEvent::Consumers(n) => self.consumers = n,
            BackendEvent::Disconnected { reason } => {
                tracing::warn!(%reason, "sound server connection lost");
            }
        }
        self.state_dirty = true;
    }

    // ------------------------------------------------------------ clips

    fn key_for(&mut self, clip: &str) -> VoiceKey {
        if let Some(c) = self.clips.get(clip) {
            return c.key;
        }
        let key = VoiceKey(self.next_key);
        self.next_key += 1;
        self.keys.insert(key, clip.to_string());
        self.clips.insert(
            clip.to_string(),
            LoadedClip {
                key,
                data: None,
                duration: 0.0,
                error: None,
            },
        );
        key
    }

    fn queue_load(&mut self, clip: &str) {
        let Some(entry) = self.library.clips.iter().find(|e| e.id == clip) else {
            return;
        };
        let path = self.opts.paths.clip_file(&entry.file);
        self.key_for(clip);
        let _ = self.loader.send(LoadJob {
            clip: clip.to_string(),
            path,
        });
    }

    fn clip_loaded(
        &mut self,
        clip: String,
        result: Result<(ClipData, mico_clip::ClipInfo), String>,
    ) {
        let key = self.key_for(&clip);
        let entry = self.clips.get_mut(&clip).expect("inserted by key_for");
        match result {
            Ok((mut data, info)) => {
                data.id = ClipId(key.0);
                entry.duration = info.duration_secs;
                entry.data = Some(Arc::new(data));
                entry.error = None;
            }
            Err(e) => {
                tracing::warn!(clip, error = %e, "clip failed to load");
                entry.error = Some(e);
                entry.data = None;
            }
        }
        if let Some((client, id)) = self.pending_imports.remove(&clip) {
            let reply = match self.clip_info(&clip) {
                Some(info) if info.loaded => ServerEnvelope::ok(id, Response::Clip(info)),
                Some(info) => {
                    // remove the failed import again
                    let msg = info.error.clone().unwrap_or_default();
                    self.remove_clip_entry(&clip);
                    ServerEnvelope::err(id, ErrorCode::ImportFailed, msg)
                }
                None => ServerEnvelope::err(id, ErrorCode::Internal, "clip vanished"),
            };
            self.send_to(client, reply);
        }
        self.broadcast(
            Topic::State,
            Event::Clips {
                clips: self.clip_list(),
            },
        );
    }

    fn clip_info(&self, id: &str) -> Option<ClipInfo> {
        let e = self.library.clips.iter().find(|c| c.id == id)?;
        let l = self.clips.get(id);
        Some(ClipInfo {
            id: e.id.clone(),
            name: e.name.clone(),
            file: e.file.clone(),
            gain_db: e.gain_db,
            retrigger: retrigger_name(&e.retrigger),
            route: route_name(&e.route),
            hotkey: e.hotkey.clone(),
            color: e.color.clone(),
            duration_secs: l.map_or(0.0, |l| l.duration),
            loaded: l.is_some_and(|l| l.data.is_some()),
            error: l.and_then(|l| l.error.clone()),
            playing: self.playing.contains_key(id),
        })
    }

    fn clip_list(&self) -> Vec<ClipInfo> {
        self.library
            .clips
            .iter()
            .filter_map(|c| self.clip_info(&c.id))
            .collect()
    }

    fn save_library(&mut self) {
        if !self.library_writable {
            return;
        }
        if let Err(e) = mico_config::save_library(&self.opts.paths.library_file, &self.library) {
            tracing::error!(error = %e, "cannot save the clip library");
        }
    }

    fn save_config(&mut self) {
        if !self.config_writable {
            return;
        }
        if let Err(e) = mico_config::save_config(&self.opts.paths.config_file, &self.config) {
            tracing::error!(error = %e, "cannot save the configuration");
        }
    }

    fn remove_clip_entry(&mut self, id: &str) {
        if let Some(pos) = self.library.clips.iter().position(|c| c.id == id) {
            let e = self.library.clips.remove(pos);
            let path = self.opts.paths.clip_file(&e.file);
            if path.starts_with(&self.opts.paths.clips_dir) {
                let _ = std::fs::remove_file(path);
            }
        }
        if let Some(l) = self.clips.remove(id) {
            let _ = self.engine.send(Command::Stop { key: l.key });
            self.keys.remove(&l.key);
        }
        self.save_library();
    }

    fn import(
        &mut self,
        client: ClientId,
        rid: u64,
        path: &str,
        name: Option<String>,
    ) -> Option<ServerEnvelope> {
        let src = Path::new(path);
        if !src.is_file() {
            return Some(ServerEnvelope::err(
                rid,
                ErrorCode::ImportFailed,
                format!("{path} is not a file"),
            ));
        }
        let stem = src
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("clip")
            .to_string();
        let name = self.library.unique_name(name.as_deref().unwrap_or(&stem));
        let ext = src
            .extension()
            .and_then(|e| e.to_str())
            .unwrap_or("audio")
            .to_lowercase();
        let mut entry = ClipEntry::new(name, String::new());
        entry.file = format!("{}.{}", entry.id, ext);
        let dest = self.opts.paths.clip_file(&entry.file);
        if let Err(e) = std::fs::create_dir_all(&self.opts.paths.clips_dir)
            .and_then(|_| std::fs::copy(src, &dest))
        {
            return Some(ServerEnvelope::err(
                rid,
                ErrorCode::ImportFailed,
                format!("cannot copy {path}: {e}"),
            ));
        }
        let id = entry.id.clone();
        self.library.clips.push(entry);
        self.save_library();
        self.pending_imports.insert(id.clone(), (client, rid));
        self.queue_load(&id);
        None
    }

    fn play(
        &mut self,
        rid: u64,
        key: &str,
        gain_db: Option<f32>,
        route_override: Option<RouteName>,
    ) -> ServerEnvelope {
        let Some(entry) = self.library.find(key).cloned() else {
            return ServerEnvelope::err(
                rid,
                ErrorCode::ClipNotFound,
                format!("no clip named '{key}'"),
            );
        };
        let Some(l) = self.clips.get(&entry.id) else {
            return ServerEnvelope::err(
                rid,
                ErrorCode::ClipNotFound,
                format!("clip '{}' is not loaded", entry.name),
            );
        };
        let Some(data) = l.data.clone() else {
            let why = l.error.clone().unwrap_or_else(|| "still loading".into());
            return ServerEnvelope::err(
                rid,
                ErrorCode::ClipNotFound,
                format!("clip '{}' is not playable: {why}", entry.name),
            );
        };
        let cmd = Command::Play {
            key: l.key,
            clip: data,
            gain: db_to_lin(entry.gain_db + gain_db.unwrap_or(0.0)),
            retrigger: retrigger(&entry.retrigger),
            route: route_override
                .map(|r| route(route_str(r)))
                .unwrap_or_else(|| route(&entry.route)),
        };
        match self.engine.send(cmd) {
            Ok(()) => ServerEnvelope::ok(rid, Response::Ok),
            Err(_) => ServerEnvelope::err(rid, ErrorCode::Busy, "the audio engine is busy"),
        }
    }

    // ------------------------------------------------------------ requests

    fn request(&mut self, client: ClientId, rid: u64, req: Request) -> Option<ServerEnvelope> {
        let ok = |r| Some(ServerEnvelope::ok(rid, r));
        match req {
            Request::Hello {
                proto,
                client: name,
            } => {
                tracing::debug!(client = %name, "client connected");
                if proto.major != PROTO.major {
                    return Some(ServerEnvelope::err(
                        rid,
                        ErrorCode::ProtocolMismatch,
                        format!(
                            "daemon speaks protocol {}.x, client {}.x",
                            PROTO.major, proto.major
                        ),
                    ));
                }
                ok(Response::Welcome {
                    proto: PROTO,
                    daemon: env!("CARGO_PKG_VERSION").into(),
                    backend: self.opts.backend.to_string(),
                })
            }
            Request::Status => ok(Response::Status(self.status())),
            Request::Subscribe { topics } => {
                if let Some(c) = self.clients.get_mut(&client) {
                    c.topics.extend(topics.iter().copied());
                }
                // initial snapshot
                if topics.contains(&Topic::State) {
                    let st = self.status();
                    let clips = self.clip_list();
                    let devices = self.devices.iter().map(device).collect();
                    self.send_to(client, ServerEnvelope::ok(rid, Response::Ok));
                    self.send_to(client, ServerEnvelope::event(Event::Status(st)));
                    self.send_to(client, ServerEnvelope::event(Event::Clips { clips }));
                    self.send_to(client, ServerEnvelope::event(Event::Devices { devices }));
                    return None;
                }
                ok(Response::Ok)
            }
            Request::ListClips => ok(Response::Clips {
                clips: self.clip_list(),
            }),
            Request::ImportClip { path, name } => self.import(client, rid, &path, name),
            Request::UpdateClip { clip, patch } => Some(self.update_clip(rid, &clip, patch)),
            Request::RemoveClip { clip } => {
                let Some(id) = self.library.find(&clip).map(|c| c.id.clone()) else {
                    return Some(ServerEnvelope::err(
                        rid,
                        ErrorCode::ClipNotFound,
                        format!("no clip named '{clip}'"),
                    ));
                };
                self.remove_clip_entry(&id);
                self.broadcast(
                    Topic::State,
                    Event::Clips {
                        clips: self.clip_list(),
                    },
                );
                ok(Response::Ok)
            }
            Request::Play {
                clip,
                gain_db,
                route,
            } => Some(self.play(rid, &clip, gain_db, route)),
            Request::Stop { clip } => {
                let Some(id) = self.library.find(&clip).map(|c| c.id.clone()) else {
                    return Some(ServerEnvelope::err(
                        rid,
                        ErrorCode::ClipNotFound,
                        format!("no clip named '{clip}'"),
                    ));
                };
                if let Some(l) = self.clips.get(&id) {
                    let _ = self.engine.send(Command::Stop { key: l.key });
                }
                ok(Response::Ok)
            }
            Request::StopAll => {
                let _ = self.engine.send(Command::StopAll);
                ok(Response::Ok)
            }
            Request::SetLevel { target, db } => {
                let db = if db.is_nan() {
                    0.0
                } else {
                    db.clamp(-200.0, 24.0)
                };
                let (gt, field) = match target {
                    Target::Mic => (GainTarget::MicIn, &mut self.config.mix.mic_db),
                    Target::ClipsToMic => {
                        (GainTarget::ClipsToMic, &mut self.config.mix.clips_to_mic_db)
                    }
                    Target::ClipsToMonitor => (
                        GainTarget::ClipsToMonitor,
                        &mut self.config.mix.clips_to_monitor_db,
                    ),
                    Target::MicToMonitor => (
                        GainTarget::MicToMonitor,
                        &mut self.config.mix.mic_to_monitor_db,
                    ),
                    Target::Master => (GainTarget::Master, &mut self.config.mix.master_db),
                    Target::Monitor => (GainTarget::MonitorMaster, &mut self.config.mix.monitor_db),
                };
                *field = if db <= -120.0 { f32::NEG_INFINITY } else { db };
                let _ = self.engine.send(Command::SetGain {
                    target: gt,
                    linear: db_to_lin(*field),
                    ramp_frames: ramp_frames(LEVEL_RAMP_MS),
                });
                self.save_config();
                self.state_dirty = true;
                ok(Response::Ok)
            }
            Request::SetMute { target, state } => {
                let m = &mut self.config.mix;
                let flag = match target {
                    MuteTarget::Mic => &mut m.mic_muted,
                    MuteTarget::Clips => &mut m.clips_muted,
                    MuteTarget::Monitor => &mut m.monitor_muted,
                };
                *flag = match state {
                    Switch::On => true,
                    Switch::Off => false,
                    Switch::Toggle => !*flag,
                };
                let muted = *flag;
                let targets: &[GainTarget] = match target {
                    MuteTarget::Mic => &[GainTarget::MicIn],
                    MuteTarget::Clips => &[GainTarget::ClipsToMic, GainTarget::ClipsToMonitor],
                    MuteTarget::Monitor => &[GainTarget::MonitorMaster],
                };
                for t in targets {
                    let _ = self.engine.send(Command::SetMute { target: *t, muted });
                }
                self.save_config();
                self.state_dirty = true;
                ok(Response::Ok)
            }
            Request::ListDevices => ok(Response::Devices {
                devices: self.devices.iter().map(device).collect(),
            }),
            Request::SetMic { device } => {
                if let Some(e) = self.check_device(rid, &device, DeviceClass::Source) {
                    return Some(e);
                }
                self.config.audio.mic = device.clone();
                self.backend_request(BackendRequest::SetMic(selector(&device)));
                self.save_config();
                ok(Response::Ok)
            }
            Request::SetMonitor { device } => {
                if let Some(e) = self.check_device(rid, &device, DeviceClass::Sink) {
                    return Some(e);
                }
                self.config.audio.monitor = device.clone();
                self.backend_request(BackendRequest::SetMonitor(selector(&device)));
                self.save_config();
                ok(Response::Ok)
            }
            Request::Doctor => ok(Response::Doctor {
                report: self.doctor(),
            }),
            Request::Shutdown => {
                self.running = false;
                ok(Response::Ok)
            }
        }
    }

    fn check_device(&self, rid: u64, name: &str, class: DeviceClass) -> Option<ServerEnvelope> {
        if matches!(name, "" | "default" | "none")
            || self
                .devices
                .iter()
                .any(|d| d.class == class && d.name == name)
        {
            return None;
        }
        Some(ServerEnvelope::err(
            rid,
            ErrorCode::DeviceNotFound,
            format!("no device named '{name}'"),
        ))
    }

    fn backend_request(&mut self, r: BackendRequest) {
        if let Some(b) = &self.backend {
            let _ = b.request(r);
        }
        self.state_dirty = true;
    }

    fn update_clip(&mut self, rid: u64, key: &str, p: ClipPatch) -> ServerEnvelope {
        let Some(id) = self.library.find(key).map(|c| c.id.clone()) else {
            return ServerEnvelope::err(
                rid,
                ErrorCode::ClipNotFound,
                format!("no clip named '{key}'"),
            );
        };
        if let Some(n) = &p.name {
            let n = n.trim();
            if n.is_empty() {
                return ServerEnvelope::err(
                    rid,
                    ErrorCode::BadRequest,
                    "clip name cannot be empty",
                );
            }
            if self
                .library
                .clips
                .iter()
                .any(|c| c.id != id && c.name.eq_ignore_ascii_case(n))
            {
                return ServerEnvelope::err(
                    rid,
                    ErrorCode::BadRequest,
                    format!("another clip is already named '{n}'"),
                );
            }
        }
        let e = self
            .library
            .clips
            .iter_mut()
            .find(|c| c.id == id)
            .expect("found above");
        if let Some(n) = p.name {
            e.name = n.trim().to_string();
        }
        if let Some(g) = p.gain_db {
            e.gain_db = g.clamp(-60.0, 24.0);
        }
        if let Some(r) = p.retrigger {
            e.retrigger = retrigger_str(r).into();
        }
        if let Some(r) = p.route {
            e.route = route_str(r).into();
        }
        if let Some(h) = p.hotkey {
            e.hotkey = h;
        }
        if let Some(c) = p.color {
            e.color = c;
        }
        self.save_library();
        self.broadcast(
            Topic::State,
            Event::Clips {
                clips: self.clip_list(),
            },
        );
        match self.clip_info(&id) {
            Some(info) => ServerEnvelope::ok(rid, Response::Clip(info)),
            None => ServerEnvelope::err(rid, ErrorCode::Internal, "clip vanished"),
        }
    }

    // ------------------------------------------------------------ reporting

    fn warnings(&self) -> Vec<String> {
        let mut w = self.warnings_extra.clone();
        if self.backend.is_none() {
            w.push("Not connected to the sound server; retrying.".into());
        }
        if self.mic.is_none() && self.config.audio.mic != "none" {
            w.push(match self.config.audio.mic.as_str() {
                "default" => "No microphone found.".to_string(),
                name => format!("Microphone '{name}' is not connected."),
            });
        }
        if let Some(m) = &self.monitor
            && m.is_bluetooth()
        {
            w.push(format!(
                "Monitor output '{}' is Bluetooth: you will hear clips later than the call does. Wired headphones avoid this.",
                m.description
            ));
        }
        let failed = self.clips.values().filter(|c| c.error.is_some()).count();
        if failed > 0 {
            w.push(format!("{failed} clip(s) could not be loaded."));
        }
        w
    }

    fn status(&self) -> Status {
        let m = &self.config.mix;
        Status {
            daemon_version: env!("CARGO_PKG_VERSION").into(),
            backend: self.opts.backend.to_string(),
            server: self.server.clone(),
            virtual_mic: self.config.audio.virtual_mic_name.clone(),
            virtual_mic_node: BackendConfig::default().node_name,
            mic: self.mic.as_ref().map(device),
            monitor: self.monitor.as_ref().map(device),
            mic_muted: m.mic_muted,
            clips_muted: m.clips_muted,
            monitor_muted: m.monitor_muted,
            levels: vec![
                Level {
                    target: Target::Mic,
                    db: m.mic_db,
                },
                Level {
                    target: Target::ClipsToMic,
                    db: m.clips_to_mic_db,
                },
                Level {
                    target: Target::ClipsToMonitor,
                    db: m.clips_to_monitor_db,
                },
                Level {
                    target: Target::MicToMonitor,
                    db: m.mic_to_monitor_db,
                },
                Level {
                    target: Target::Master,
                    db: m.master_db,
                },
                Level {
                    target: Target::Monitor,
                    db: m.monitor_db,
                },
            ],
            consumers: self.consumers,
            latency_ms: (self.engine.latency_frames() + self.config.audio.latency_frames) as f32
                * 1000.0
                / ENGINE_RATE as f32,
            playing: self.playing.keys().cloned().collect(),
            warnings: self.warnings(),
        }
    }

    fn doctor(&self) -> serde_json::Value {
        let probe = mico_backend::detect::probe_system(None);
        serde_json::json!({
            "daemon_version": env!("CARGO_PKG_VERSION"),
            "backend": self.opts.backend.to_string(),
            "backend_reason": self.opts.backend_reason,
            "backend_running": self.backend.as_ref().is_some_and(|b| !b.is_finished()),
            "server": self.server,
            "probe": {
                "pulse_server": probe.pulse_server,
                "pipewire_socket": probe.pipewire_socket,
                "libpipewire": probe.libpipewire.map(|(a, b, c)| format!("{a}.{b}.{c}")),
                "libpulse": probe.libpulse,
            },
            "virtual_mic": self.config.audio.virtual_mic_name,
            "mic": self.mic.as_ref().map(device),
            "monitor": self.monitor.as_ref().map(device),
            "consumers": self.consumers,
            "devices": self.devices.iter().map(device).collect::<Vec<_>>(),
            "clips": { "total": self.library.clips.len(), "loaded": self.clips.values().filter(|c| c.data.is_some()).count() },
            "paths": {
                "config": self.opts.paths.config_file,
                "library": self.opts.paths.library_file,
                "clips": self.opts.paths.clips_dir,
                "socket": self.opts.paths.socket(),
            },
            "config_writable": self.config_writable,
            "leaked_rt_values": self.engine.leaked(),
            "warnings": self.warnings(),
        })
    }
}
