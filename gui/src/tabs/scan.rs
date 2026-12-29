use std::path::Path;
use std::time::Duration;

use eframe::egui;

use crate::core::{self, Endpoint, ProcessEvent, ProcessSession, ScanEvent, ScanResult};
use crate::forms::{is_masque, ScanForm};
use crate::widgets;

#[derive(Default)]
pub struct ScanTab {
    pub form: ScanForm,
    pub session: Option<ProcessSession>,
    pub config_session: Option<ProcessSession>,

    pub working: Vec<Endpoint>,
    pub torn_count: usize,
    pub total_probed: u32,
    pub best: Option<String>,
    pub selected: Option<String>,
    pub progress: Option<(String, u32, u32)>,
    pub log: String,
    pub error: Option<String>,
    pub got_done: bool,
    pub last_command: String,

    pub config_target: Option<String>,
    pub config_stdout: String,
    pub config_log: String,
    pub config_text: Option<String>,
    pub config_error: Option<String>,
    pub config_last_command: String,
    pub save_path: String,
    pub save_message: Option<String>,
}

impl ScanTab {
    pub fn is_running(&self) -> bool {
        self.session.is_some() || self.config_session.is_some()
    }

    fn target_endpoint(&self) -> Option<Endpoint> {
        if let Some(sel) = &self.selected {
            if let Some(ep) = self.working.iter().find(|e| &e.endpoint == sel) {
                return Some(ep.clone());
            }
        }
        if let Some(best) = &self.best {
            if let Some(ep) = self.working.iter().find(|e| &e.endpoint == best) {
                return Some(ep.clone());
            }
        }
        None
    }

    fn start_scan(&mut self, core_path: &Path, account: &str) {
        let args = self.form.scan_args(account);
        self.last_command = args.join(" ");
        match ProcessSession::spawn(core_path, &args) {
            Ok(sess) => {
                self.session = Some(sess);
                self.working.clear();
                self.torn_count = 0;
                self.total_probed = 0;
                self.best = None;
                self.selected = None;
                self.progress = None;
                self.log.clear();
                self.error = None;
                self.got_done = false;
            }
            Err(e) => {
                self.error = Some(e);
                self.got_done = false;
            }
        }
    }

    fn start_config(&mut self, core_path: &Path, account: &str) {
        let Some(ep) = self.target_endpoint() else {
            self.config_error = Some("No working endpoint selected yet.".to_string());
            return;
        };
        let args = self.form.config_args(account, &ep.ip, ep.port);
        self.config_last_command = args.join(" ");
        match ProcessSession::spawn(core_path, &args) {
            Ok(sess) => {
                self.config_session = Some(sess);
                self.config_target = Some(ep.endpoint.clone());
                self.config_stdout.clear();
                self.config_log.clear();
                self.config_text = None;
                self.config_error = None;
                self.save_message = None;
            }
            Err(e) => self.config_error = Some(e),
        }
    }

    fn apply_result(&mut self, result: ScanResult) {
        self.working = result.working;
        self.torn_count = result.torn.len();
        self.total_probed = result.total;
        self.best = result.best;
        self.got_done = true;
        self.error = None;
        if self
            .selected
            .as_ref()
            .is_none_or(|s| !self.working.iter().any(|e| &e.endpoint == s))
        {
            self.selected = self.best.clone();
        }
    }

    pub fn poll(&mut self, ctx: &egui::Context) {
        if let Some(mut sess) = self.session.take() {
            let events = sess.drain();
            for ev in events {
                match ev {
                    ProcessEvent::Stdout(line) => {
                        if let Some(scan_ev) = core::parse_scan_event(&line) {
                            match scan_ev {
                                ScanEvent::Progress { phase, done, total } => {
                                    self.progress = Some((phase, done, total));
                                }
                                ScanEvent::Endpoint { endpoint } => {
                                    if !endpoint.torn {
                                        if let Some(existing) = self
                                            .working
                                            .iter_mut()
                                            .find(|e| e.endpoint == endpoint.endpoint)
                                        {
                                            *existing = endpoint;
                                        } else {
                                            self.working.push(endpoint);
                                        }
                                    }
                                }
                                ScanEvent::Error { error } => {
                                    self.error = Some(error);
                                }
                                ScanEvent::Done { result } => {
                                    self.apply_result(result);
                                }
                            }
                        }
                    }
                    ProcessEvent::Stderr(line) => {
                        if !line.trim().is_empty() {
                            self.log.push_str(&line);
                            self.log.push('\n');
                        }
                    }
                    ProcessEvent::Exited(_) => {}
                }
            }
            if sess.exited {
                if sess.exit_code != Some(0) && !self.got_done && self.error.is_none() {
                    let last = self
                        .log
                        .lines()
                        .rev()
                        .find(|l| !l.trim().is_empty())
                        .unwrap_or("")
                        .trim()
                        .to_string();
                    self.error = Some(if last.is_empty() {
                        format!("warpscout exited with status {:?}", sess.exit_code)
                    } else {
                        last
                    });
                }
            } else {
                self.session = Some(sess);
                ctx.request_repaint_after(Duration::from_millis(100));
            }
        }

        if let Some(mut sess) = self.config_session.take() {
            let events = sess.drain();
            for ev in events {
                match ev {
                    ProcessEvent::Stdout(line) => {
                        self.config_stdout.push_str(&line);
                        self.config_stdout.push('\n');
                    }
                    ProcessEvent::Stderr(line) => {
                        self.config_log.push_str(&line);
                        self.config_log.push('\n');
                    }
                    ProcessEvent::Exited(_) => {}
                }
            }
            if sess.exited {
                if sess.exit_code == Some(0) && !self.config_stdout.trim().is_empty() {
                    self.config_text = Some(self.config_stdout.clone());
                    self.config_error = None;
                    if self.save_path.trim().is_empty() {
                        self.save_path =
                            default_config_filename(&self.form.config.conf_type, &self.form.proto);
                    }
                } else {
                    let last = self
                        .config_log
                        .lines()
                        .rev()
                        .find(|l| !l.trim().is_empty())
                        .unwrap_or("")
                        .trim()
                        .to_string();
                    self.config_error = Some(if last.is_empty() {
                        format!("config generation failed (exit {:?})", sess.exit_code)
                    } else {
                        last
                    });
                }
            } else {
                self.config_session = Some(sess);
                ctx.request_repaint_after(Duration::from_millis(100));
            }
        }
    }

    pub fn controls_ui(&mut self, ui: &mut egui::Ui, core_path: &Path, account: &str) {
        widgets::all_scan_controls(ui, &mut self.form);

        ui.separator();
        ui.horizontal(|ui| {
            if self.session.is_some() {
                if ui.button("Stop scan").clicked() {
                    if let Some(s) = &self.session {
                        s.stop();
                    }
                }
                ui.spinner();
                ui.label("Scanning...");
            } else if ui.button("Start scan").clicked() {
                self.start_scan(core_path, account);
            }
        });
        if let Some(err) = &self.error {
            ui.add_space(4.0);
            ui.colored_label(egui::Color32::from_rgb(220, 90, 90), err);
        }
        if !self.last_command.is_empty() {
            ui.add_space(4.0);
            egui::CollapsingHeader::new("Command")
                .default_open(false)
                .show(ui, |ui| {
                    ui.add(egui::Label::new(
                        egui::RichText::new(&self.last_command)
                            .monospace()
                            .size(11.0),
                    ));
                });
        }
    }

    pub fn results_ui(
        &mut self,
        ui: &mut egui::Ui,
        core_path: &Path,
        account: &str,
        use_socks: &mut Option<String>,
    ) {
        egui::ScrollArea::vertical()
            .id_salt("scan_results_scroll")
            .auto_shrink([false, false])
            .show(ui, |ui| {
                ui.heading("Results");

                if let Some((phase, done, total)) = &self.progress {
                    let label = match phase.as_str() {
                        "ports" => "Probing ports",
                        "tunnels" => "Verifying tunnels",
                        "speed" => "Measuring speed",
                        other => other,
                    };
                    ui.label(format!("{}: {} / {}", label, done, total));
                    let frac = if *total > 0 {
                        *done as f32 / *total as f32
                    } else {
                        0.0
                    };
                    ui.add(
                        egui::ProgressBar::new(frac)
                            .show_percentage()
                            .desired_width(ui.available_width().min(640.0)),
                    );
                }

                if self.got_done {
                    ui.label(format!(
                        "{} working / {} probed · {} torn down",
                        self.working.len(),
                        self.total_probed,
                        self.torn_count
                    ));
                    if let Some(best) = &self.best {
                        ui.horizontal(|ui| {
                            ui.label("Best:");
                            ui.monospace(best);
                        });
                    }
                }

                ui.add_space(4.0);
                let target = self.target_endpoint();
                ui.horizontal_wrapped(|ui| {
                    if let Some(best) = self.best.clone() {
                        widgets::copy_button(ui, "Copy best", &best);
                    }
                    if let Some(sel) = self.selected.clone() {
                        widgets::copy_button(ui, "Copy selected", &sel);
                    }
                    if let Some(ep) = &target {
                        ui.label("Target:");
                        ui.monospace(&ep.endpoint);
                        if ui.button("Use in SOCKS").clicked() {
                            *use_socks = Some(ep.endpoint.clone());
                        }
                    }
                    let can_generate = target.is_some() && self.config_session.is_none();
                    if ui
                        .add_enabled(can_generate, egui::Button::new("Generate config"))
                        .clicked()
                    {
                        self.start_config(core_path, account);
                    }
                    if self.config_session.is_some() {
                        ui.spinner();
                        ui.label("Generating config...");
                    }
                });

                if let Some(err) = &self.error {
                    ui.add_space(4.0);
                    ui.colored_label(egui::Color32::from_rgb(220, 90, 90), err);
                }

                ui.separator();

                if self.working.is_empty() {
                    ui.weak(if self.session.is_some() {
                        "No working endpoints yet..."
                    } else {
                        "No working endpoints."
                    });
                } else {
                    let mut clicked: Option<String> = None;
                    egui::ScrollArea::both()
                        .id_salt("scan_table_scroll")
                        .max_height(320.0)
                        .auto_shrink([false, false])
                        .show(ui, |ui| {
                            egui::Grid::new("scan_results_grid")
                                .striped(true)
                                .num_columns(9)
                                .spacing([14.0, 4.0])
                                .show(ui, |ui| {
                                    for header in [
                                        "Endpoint",
                                        "Node",
                                        "Seen as",
                                        "Location",
                                        "Ping",
                                        "Tunnel ping",
                                        "Loss",
                                        "Speed",
                                        "",
                                    ] {
                                        ui.strong(header);
                                    }
                                    ui.end_row();

                                    for ep in &self.working {
                                        let selected =
                                            self.selected.as_deref() == Some(ep.endpoint.as_str());
                                        if ui.selectable_label(selected, &ep.endpoint).clicked() {
                                            clicked = Some(ep.endpoint.clone());
                                        }
                                        ui.label(ep.node_label());
                                        ui.label(ep.seen_as_label());
                                        ui.label(ep.location_label());
                                        ui.label(ep.ping_label());
                                        ui.label(ep.tun_ping_label());
                                        ui.label(ep.loss_label());
                                        ui.label(ep.speed_label());
                                        if ui.small_button("Select").clicked() {
                                            clicked = Some(ep.endpoint.clone());
                                        }
                                        ui.end_row();
                                    }
                                });
                        });
                    if let Some(ep) = clicked {
                        self.selected = Some(ep);
                    }
                }

                ui.separator();
                ui.strong("Config");

                if let Some(err) = &self.config_error {
                    ui.colored_label(egui::Color32::from_rgb(220, 90, 90), err);
                }

                if self.config_text.is_some() {
                    let mut text = self.config_text.take().unwrap_or_default();
                    if let Some(target) = &self.config_target {
                        ui.label(format!("For {}", target));
                    }
                    ui.add(
                        egui::TextEdit::multiline(&mut text)
                            .code_editor()
                            .desired_rows(14)
                            .desired_width(f32::INFINITY),
                    );
                    ui.horizontal_wrapped(|ui| {
                        widgets::copy_button(ui, "Copy config", &text);
                        ui.label("Save to:");
                        ui.add(
                            egui::TextEdit::singleline(&mut self.save_path).desired_width(260.0),
                        );
                        if ui.button("Save").clicked() {
                            let path = self.save_path.trim();
                            if path.is_empty() {
                                self.save_message = Some("Enter a file path".to_string());
                            } else {
                                match std::fs::write(path, &text) {
                                    Ok(_) => {
                                        self.save_message = Some(format!("Saved to {}", path));
                                    }
                                    Err(e) => {
                                        self.save_message = Some(format!("Save failed: {}", e));
                                    }
                                }
                            }
                        }
                    });
                    if let Some(msg) = &self.save_message {
                        ui.weak(msg);
                    }
                    self.config_text = Some(text);
                }

                if !self.config_last_command.is_empty() || !self.config_log.trim().is_empty() {
                    egui::CollapsingHeader::new("Config generation output")
                        .default_open(false)
                        .show(ui, |ui| {
                            if !self.config_last_command.is_empty() {
                                ui.add(egui::Label::new(
                                    egui::RichText::new(&self.config_last_command)
                                        .monospace()
                                        .size(11.0),
                                ));
                            }
                            widgets::log_view(ui, "config_log", &self.config_log, 140.0);
                        });
                }

                if !self.log.trim().is_empty() {
                    egui::CollapsingHeader::new("Scan log")
                        .default_open(false)
                        .show(ui, |ui| {
                            widgets::log_view(ui, "scan_log", &self.log, 180.0);
                        });
                }
            });
    }
}

fn default_config_filename(conf_type: &str, proto: &str) -> String {
    match conf_type {
        "mihomo" => "warp.yaml".to_string(),
        "mihomo-json" | "xray" | "sing-box" => "warp.json".to_string(),
        _ if is_masque(proto) => "config.json".to_string(),
        _ => "warp.conf".to_string(),
    }
}
