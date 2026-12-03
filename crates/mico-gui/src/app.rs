//! The Mico window.

use std::path::PathBuf;
use std::sync::mpsc;
use std::time::{Duration, Instant};

use egui::{Color32, RichText, Ui, Vec2};
use mico_ipc::{
    ClipInfo, ClipPatch, Device, Event, Meters, MuteTarget, Request, Response, RetriggerName,
    RouteName, Status, Switch, Target,
};

use crate::link::{DaemonLink, Incoming, LinkState, is_audio, pick_audio_files};

const PAD_SIZE: Vec2 = Vec2::new(118.0, 54.0);
const TOAST_SECS: f32 = 6.0;

/// Edit dialog state for one clip.
#[derive(Debug, Clone, PartialEq)]
pub struct ClipEditor {
    pub id: String,
    pub name: String,
    pub gain_db: f32,
    pub route: RouteName,
    pub retrigger: RetriggerName,
    pub hotkey: String,
    pub color: String,
}

impl ClipEditor {
    fn from(c: &ClipInfo) -> Self {
        Self {
            id: c.id.clone(),
            name: c.name.clone(),
            gain_db: c.gain_db,
            route: c.route,
            retrigger: c.retrigger,
            hotkey: c.hotkey.clone().unwrap_or_default(),
            color: c.color.clone().unwrap_or_default(),
        }
    }
}

/// Everything the window shows; public so tests can inspect it.
pub struct MicoApp {
    pub link: Box<dyn DaemonLink>,
    pub status: Option<Status>,
    pub clips: Vec<ClipInfo>,
    pub devices: Vec<Device>,
    pub meters: Meters,
    pub toasts: Vec<(String, Instant)>,
    pub editor: Option<ClipEditor>,
    pub confirm_remove: Option<String>,
    picker: Option<mpsc::Receiver<Option<Vec<PathBuf>>>>,
    pub picker_missing: bool,
    /// Local copies of slider values so dragging feels immediate.
    levels: std::collections::HashMap<Target, f32>,
}

impl std::fmt::Debug for MicoApp {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("MicoApp")
            .field("clips", &self.clips.len())
            .finish_non_exhaustive()
    }
}

fn db_to_bar(db: f32) -> f32 {
    if !db.is_finite() {
        0.0
    } else {
        ((db + 60.0) / 60.0).clamp(0.0, 1.0)
    }
}

/// A horizontal level meter (−60…0 dBFS).
pub fn meter(ui: &mut Ui, peak_db: f32, rms_db: f32, label: &str) {
    let (rect, resp) = ui.allocate_exact_size(
        Vec2::new(ui.available_width().min(360.0), 10.0),
        egui::Sense::hover(),
    );
    let p = ui.painter();
    p.rect_filled(rect, 3.0, ui.visuals().extreme_bg_color);
    let rms_w = rect.width() * db_to_bar(rms_db);
    let peak_x = rect.left() + rect.width() * db_to_bar(peak_db);
    let color = if peak_db > -3.0 {
        Color32::from_rgb(230, 80, 60)
    } else if peak_db > -12.0 {
        Color32::from_rgb(230, 190, 60)
    } else {
        Color32::from_rgb(80, 190, 110)
    };
    p.rect_filled(
        egui::Rect::from_min_size(rect.min, Vec2::new(rms_w, rect.height())),
        3.0,
        color.gamma_multiply(0.8),
    );
    if peak_db.is_finite() {
        p.line_segment(
            [
                egui::pos2(peak_x, rect.top()),
                egui::pos2(peak_x, rect.bottom()),
            ],
            (2.0, color),
        );
    }
    let shown = if peak_db.is_finite() {
        format!("{label}: peak {peak_db:.1} dBFS")
    } else {
        format!("{label}: silent")
    };
    resp.on_hover_text(shown);
}

fn route_label(r: RouteName) -> &'static str {
    match r {
        RouteName::Both => "Call + my headphones",
        RouteName::Mic => "Call only",
        RouteName::Monitor => "My headphones only",
    }
}

fn retrigger_label(r: RetriggerName) -> &'static str {
    match r {
        RetriggerName::Restart => "Restart",
        RetriggerName::Overlap => "Play over itself",
        RetriggerName::Toggle => "Start / stop",
    }
}

impl MicoApp {
    pub fn new(link: Box<dyn DaemonLink>) -> Self {
        Self {
            link,
            status: None,
            clips: Vec::new(),
            devices: Vec::new(),
            meters: Meters::default(),
            toasts: Vec::new(),
            editor: None,
            confirm_remove: None,
            picker: None,
            picker_missing: false,
            levels: Default::default(),
        }
    }

    fn toast(&mut self, msg: impl Into<String>) {
        self.toasts.push((msg.into(), Instant::now()));
    }

    /// Applies everything received from the daemon.
    pub fn pump(&mut self) {
        for inc in self.link.poll() {
            match inc {
                Incoming::Event(Event::Status(s)) => {
                    for l in &s.levels {
                        self.levels.insert(l.target, l.db);
                    }
                    self.status = Some(s);
                }
                Incoming::Event(Event::Clips { clips }) => self.clips = clips,
                Incoming::Event(Event::Devices { devices }) => self.devices = devices,
                Incoming::Event(Event::Meters(m)) => self.meters = m,
                Incoming::Event(Event::ClipStarted { clip }) => {
                    if let Some(c) = self.clips.iter_mut().find(|c| c.id == clip) {
                        c.playing = true;
                    }
                }
                Incoming::Event(Event::ClipEnded { clip }) => {
                    if let Some(c) = self.clips.iter_mut().find(|c| c.id == clip) {
                        c.playing = false;
                    }
                }
                Incoming::Event(Event::ImportFailed { path, error }) => {
                    self.toast(format!("Could not add {path}: {error}"))
                }
                Incoming::Event(_) => {}
                Incoming::Reply(Response::Clip(info)) => {
                    if let Some(c) = self.clips.iter_mut().find(|c| c.id == info.id) {
                        *c = info;
                    } else {
                        self.toast(format!("Added '{}'", info.name));
                        self.clips.push(info);
                    }
                }
                Incoming::Reply(_) => {}
                Incoming::Error(e) => self.toast(e),
            }
        }
        if let Some(rx) = &self.picker
            && let Ok(result) = rx.try_recv()
        {
            self.picker = None;
            match result {
                Some(files) => self.import(files),
                None => self.picker_missing = true,
            }
        }
        self.toasts
            .retain(|(_, t)| t.elapsed().as_secs_f32() < TOAST_SECS);
    }

    pub fn import(&mut self, files: Vec<PathBuf>) {
        for f in files {
            if !is_audio(&f) {
                self.toast(format!(
                    "{} is not a supported audio file (WAV, MP3, OGG, FLAC)",
                    f.display()
                ));
                continue;
            }
            self.link.send(Request::ImportClip {
                path: f.display().to_string(),
                name: None,
            });
        }
    }

    fn set_level(&mut self, t: Target, db: f32) {
        self.levels.insert(t, db);
        self.link.send(Request::SetLevel { target: t, db });
    }

    fn level(&self, t: Target) -> f32 {
        self.levels
            .get(&t)
            .copied()
            .or_else(|| self.status.as_ref().map(|s| s.level(t)))
            .unwrap_or(0.0)
    }

    fn level_slider(
        &mut self,
        ui: &mut Ui,
        t: Target,
        label: &str,
        range: std::ops::RangeInclusive<f32>,
    ) {
        let mut v = self.level(t);
        let off = !v.is_finite();
        if off {
            v = *range.start();
        }
        let r = ui.add(
            egui::Slider::new(&mut v, range.clone())
                .text(label)
                .suffix(" dB")
                .fixed_decimals(1)
                .custom_formatter(|v, _| {
                    if v <= -59.9 {
                        "off".into()
                    } else {
                        format!("{v:+.1}")
                    }
                }),
        );
        if r.changed() {
            let db = if v <= *range.start() + 0.05 {
                f32::NEG_INFINITY
            } else {
                v
            };
            self.set_level(t, db);
        }
    }

    // ------------------------------------------------------------------ sections

    fn header(&mut self, ui: &mut Ui) {
        ui.horizontal(|ui| {
            ui.heading("Mico the Micophone");
            ui.with_layout(
                egui::Layout::right_to_left(egui::Align::Center),
                |ui| match self.link.state() {
                    LinkState::Connected { .. } => {
                        let n = self.status.as_ref().map_or(0, |s| s.consumers);
                        let name = self
                            .status
                            .as_ref()
                            .map_or("Mico Mic".to_string(), |s| s.virtual_mic.clone());
                        let txt = match n {
                            0 => format!("{name} ready — select it in Meet / Discord"),
                            1 => format!("{name} live in 1 app"),
                            n => format!("{name} live in {n} apps"),
                        };
                        let color = if n > 0 {
                            Color32::from_rgb(90, 200, 120)
                        } else {
                            ui.visuals().weak_text_color()
                        };
                        ui.label(RichText::new(txt).color(color));
                    }
                    LinkState::Connecting => {
                        ui.spinner();
                        ui.label("Starting…");
                    }
                    LinkState::Disconnected(why) => {
                        ui.label(
                            RichText::new("Not connected").color(Color32::from_rgb(230, 80, 60)),
                        )
                        .on_hover_text(why);
                    }
                },
            );
        });
        if let Some(s) = &self.status {
            for w in &s.warnings {
                egui::Frame::new()
                    .fill(Color32::from_rgba_unmultiplied(230, 180, 40, 40))
                    .corner_radius(4.0)
                    .inner_margin(6.0)
                    .show(ui, |ui| {
                        ui.label(format!("Warning: {w}"));
                    });
            }
        }
    }

    fn device_combo(
        &mut self,
        ui: &mut Ui,
        id: &str,
        class: &str,
        current: &str,
        label: &str,
    ) -> Option<String> {
        let mut choice = None;
        let shown = match current {
            "default" | "" => "System default".to_string(),
            "none" => "None".to_string(),
            name => self
                .devices
                .iter()
                .find(|d| d.name == name)
                .map_or(name.to_string(), |d| d.description.clone()),
        };
        egui::ComboBox::from_id_salt(id)
            .selected_text(shown)
            .width(260.0)
            .show_ui(ui, |ui| {
                if ui
                    .selectable_label(current == "default", "System default")
                    .clicked()
                {
                    choice = Some("default".to_string());
                }
                for d in self.devices.iter().filter(|d| d.class == class) {
                    let txt = if d.is_bluetooth() {
                        format!("{} (Bluetooth)", d.description)
                    } else {
                        d.description.clone()
                    };
                    if ui.selectable_label(current == d.name, txt).clicked() {
                        choice = Some(d.name.clone());
                    }
                }
                if ui.selectable_label(current == "none", "None").clicked() {
                    choice = Some("none".to_string());
                }
            })
            .response
            .on_hover_text(label);
        choice
    }

    fn mic_section(&mut self, ui: &mut Ui) {
        ui.label(RichText::new("Your microphone").strong());
        let current = self
            .status
            .as_ref()
            .and_then(|s| s.mic.as_ref().map(|d| d.name.clone()))
            .unwrap_or_else(|| "default".into());
        ui.horizontal(|ui| {
            if let Some(dev) = self.device_combo(
                ui,
                "mic-device",
                "source",
                &current,
                "Real microphone mixed into Mico Mic",
            ) {
                self.link.send(Request::SetMic { device: dev });
            }
            let muted = self.status.as_ref().is_some_and(|s| s.mic_muted);
            let b =
                egui::Button::new(if muted { "Unmute mic" } else { "Mute mic" }).selected(muted);
            if ui.add(b).clicked() {
                self.link.send(Request::SetMute {
                    target: MuteTarget::Mic,
                    state: Switch::Toggle,
                });
            }
        });
        self.level_slider(ui, Target::Mic, "Mic volume", -60.0..=20.0);
        meter(ui, self.meters.mic.peak, self.meters.mic.rms, "Microphone");
    }

    fn pads(&mut self, ui: &mut Ui) {
        ui.horizontal(|ui| {
            ui.label(RichText::new("Soundboard").strong());
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.button("Stop all").clicked() {
                    self.link.send(Request::StopAll);
                }
                if ui.button("Add clips…").clicked() && self.picker.is_none() {
                    let (tx, rx) = mpsc::channel();
                    let ctx = ui.ctx().clone();
                    std::thread::spawn(move || {
                        let _ = tx.send(pick_audio_files());
                        ctx.request_repaint();
                    });
                    self.picker = Some(rx);
                }
            });
        });
        if self.picker_missing {
            ui.label(RichText::new("No file chooser found (zenity/kdialog). Drag audio files onto this window instead.").weak());
        }
        if self.clips.is_empty() {
            egui::Frame::new().inner_margin(16.0).show(ui, |ui| {
                ui.label(
                    "No clips yet. Click “Add clips…” or drop WAV / MP3 / OGG / FLAC files here.",
                );
            });
            return;
        }
        let clips = self.clips.clone();
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = Vec2::splat(6.0);
            for c in &clips {
                let mut text = RichText::new(&c.name).strong();
                if !c.loaded {
                    text = text.weak();
                }
                let mut b = egui::Button::new(text)
                    .min_size(PAD_SIZE)
                    .selected(c.playing);
                if let Some(col) = c.color.as_deref().and_then(|h| Color32::from_hex(h).ok()) {
                    b = b.fill(col.gamma_multiply(if c.playing { 1.0 } else { 0.55 }));
                }
                let mut r = ui.add(b);
                let mut tip = format!("{:.1} s — {}", c.duration_secs, route_label(c.route));
                if let Some(h) = &c.hotkey {
                    tip.push_str(&format!("\nShortcut: {h}"));
                }
                if let Some(e) = &c.error {
                    tip.push_str(&format!("\nProblem: {e}"));
                }
                tip.push_str("\nRight-click to edit");
                r = r.on_hover_text(tip);
                if r.clicked() {
                    self.link.send(Request::Play {
                        clip: c.id.clone(),
                        gain_db: None,
                        route: None,
                    });
                }
                r.context_menu(|ui| {
                    if ui.button("Edit…").clicked() {
                        self.editor = Some(ClipEditor::from(c));
                        ui.close();
                    }
                    if ui.button("Stop").clicked() {
                        self.link.send(Request::Stop { clip: c.id.clone() });
                        ui.close();
                    }
                    if ui.button("Remove clip…").clicked() {
                        self.confirm_remove = Some(c.id.clone());
                        ui.close();
                    }
                });
            }
        });
    }

    fn clips_section(&mut self, ui: &mut Ui) {
        ui.label(RichText::new("Clip volume").strong());
        self.level_slider(ui, Target::ClipsToMic, "In the call", -60.0..=12.0);
        let hear = !self.status.as_ref().is_some_and(|s| s.monitor_muted);
        let mut h = hear;
        ui.horizontal(|ui| {
            if ui.checkbox(&mut h, "Hear clips in my headphones").changed() {
                self.link.send(Request::SetMute {
                    target: MuteTarget::Monitor,
                    state: if h { Switch::Off } else { Switch::On },
                });
            }
            let current = self
                .status
                .as_ref()
                .and_then(|s| s.monitor.as_ref().map(|d| d.name.clone()))
                .unwrap_or_else(|| "default".into());
            if let Some(dev) = self.device_combo(
                ui,
                "monitor-device",
                "sink",
                &current,
                "Where you hear the clips",
            ) {
                self.link.send(Request::SetMonitor { device: dev });
            }
        });
        if hear {
            self.level_slider(ui, Target::ClipsToMonitor, "In my headphones", -60.0..=12.0);
        }
    }

    fn advanced(&mut self, ui: &mut Ui) {
        egui::CollapsingHeader::new("Advanced")
            .id_salt("advanced")
            .show(ui, |ui| {
                self.level_slider(ui, Target::MicToMonitor, "Hear myself", -60.0..=6.0);
                self.level_slider(ui, Target::Master, "Mico Mic output", -60.0..=12.0);
                self.level_slider(ui, Target::Monitor, "Headphones output", -60.0..=12.0);
                if let Some(s) = &self.status {
                    ui.label(format!(
                        "Engine latency: {:.1} ms · {} · {}",
                        s.latency_ms, s.backend, s.server
                    ));
                }
            });
    }

    fn output_meter(&mut self, ui: &mut Ui) {
        ui.horizontal(|ui| {
            ui.label("What the call hears");
            meter(
                ui,
                self.meters.output.peak,
                self.meters.output.rms,
                "Mico Mic output",
            );
            if self.meters.limiter_gr_db < -0.5 {
                ui.label(
                    RichText::new(format!("limiting {:.0} dB", self.meters.limiter_gr_db))
                        .color(Color32::from_rgb(230, 190, 60)),
                )
                .on_hover_text("Your mix is very loud; the limiter keeps it from distorting.");
            }
        });
    }

    fn editor_window(&mut self, ctx: &egui::Context) {
        let Some(ed) = self.editor.as_mut() else {
            return;
        };
        let mut open = true;
        let mut save = false;
        egui::Window::new("Edit clip")
            .open(&mut open)
            .collapsible(false)
            .resizable(false)
            .show(ctx, |ui| {
                egui::Grid::new("clip-edit")
                    .num_columns(2)
                    .spacing([12.0, 8.0])
                    .show(ui, |ui| {
                        ui.label("Name");
                        ui.text_edit_singleline(&mut ed.name);
                        ui.end_row();
                        ui.label("Volume");
                        ui.add(egui::Slider::new(&mut ed.gain_db, -30.0..=12.0).suffix(" dB"));
                        ui.end_row();
                        ui.label("Plays in");
                        egui::ComboBox::from_id_salt("edit-route")
                            .selected_text(route_label(ed.route))
                            .show_ui(ui, |ui| {
                                for r in [RouteName::Both, RouteName::Mic, RouteName::Monitor] {
                                    ui.selectable_value(&mut ed.route, r, route_label(r));
                                }
                            });
                        ui.end_row();
                        ui.label("Pressing again");
                        egui::ComboBox::from_id_salt("edit-retrigger")
                            .selected_text(retrigger_label(ed.retrigger))
                            .show_ui(ui, |ui| {
                                for r in [
                                    RetriggerName::Restart,
                                    RetriggerName::Overlap,
                                    RetriggerName::Toggle,
                                ] {
                                    ui.selectable_value(&mut ed.retrigger, r, retrigger_label(r));
                                }
                            });
                        ui.end_row();
                        ui.label("Shortcut");
                        ui.add(
                            egui::TextEdit::singleline(&mut ed.hotkey).hint_text("e.g. Ctrl+Alt+1"),
                        );
                        ui.end_row();
                        ui.label("Colour");
                        ui.add(egui::TextEdit::singleline(&mut ed.color).hint_text("#ff8800"));
                        ui.end_row();
                    });
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    if ui.button("Save").clicked() {
                        save = true;
                    }
                });
            });
        if save {
            let ed = self.editor.take().expect("open");
            let opt = |s: &str| {
                if s.trim().is_empty() {
                    None
                } else {
                    Some(s.trim().to_string())
                }
            };
            self.link.send(Request::UpdateClip {
                clip: ed.id.clone(),
                patch: ClipPatch {
                    name: Some(ed.name.clone()),
                    gain_db: Some(ed.gain_db),
                    route: Some(ed.route),
                    retrigger: Some(ed.retrigger),
                    hotkey: Some(opt(&ed.hotkey)),
                    color: Some(opt(&ed.color)),
                },
            });
        } else if !open {
            self.editor = None;
        }
    }

    fn remove_dialog(&mut self, ctx: &egui::Context) {
        let Some(id) = self.confirm_remove.clone() else {
            return;
        };
        let name = self
            .clips
            .iter()
            .find(|c| c.id == id)
            .map_or(id.clone(), |c| c.name.clone());
        egui::Window::new("Remove clip?")
            .collapsible(false)
            .resizable(false)
            .show(ctx, |ui| {
                ui.label(format!("Remove “{name}” from the soundboard?"));
                ui.horizontal(|ui| {
                    if ui.button("Remove").clicked() {
                        self.link.send(Request::RemoveClip { clip: id.clone() });
                        self.clips.retain(|c| c.id != id);
                        self.confirm_remove = None;
                    }
                    if ui.button("Cancel").clicked() {
                        self.confirm_remove = None;
                    }
                });
            });
    }

    /// Draws the whole window.
    pub fn draw(&mut self, ui: &mut Ui) {
        self.pump();
        let dropped: Vec<PathBuf> = ui.ctx().input(|i| {
            i.raw
                .dropped_files
                .iter()
                .map(|f| f.path().to_path_buf())
                .filter(|p| !p.as_os_str().is_empty())
                .collect()
        });
        if !dropped.is_empty() {
            self.import(dropped);
        }
        egui::Panel::top("header").show(ui, |ui| {
            ui.add_space(4.0);
            self.header(ui);
            ui.add_space(4.0);
        });
        egui::Panel::bottom("footer").show(ui, |ui| {
            ui.add_space(4.0);
            self.output_meter(ui);
            for (t, _) in &self.toasts {
                ui.label(RichText::new(t).color(Color32::from_rgb(230, 190, 60)));
            }
            ui.add_space(4.0);
        });
        egui::CentralPanel::default().show(ui, |ui| {
            egui::ScrollArea::vertical().show(ui, |ui| {
                self.mic_section(ui);
                ui.separator();
                self.pads(ui);
                ui.separator();
                self.clips_section(ui);
                ui.separator();
                self.advanced(ui);
            });
        });
        let ctx = ui.ctx().clone();
        self.editor_window(&ctx);
        self.remove_dialog(&ctx);
        // meters arrive ~30×/s; keep the window fresh while connected
        ctx.request_repaint_after(Duration::from_millis(33));
    }
}

impl eframe::App for MicoApp {
    fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
        self.draw(ui);
    }
}
