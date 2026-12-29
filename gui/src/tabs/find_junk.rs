use std::path::Path;
use std::time::Duration;

use eframe::egui;

use crate::core::{ProcessEvent, ProcessSession};
use crate::forms::FindJunkForm;
use crate::widgets;

#[derive(Default)]
pub struct FindJunkTab {
    pub form: FindJunkForm,
    pub session: Option<ProcessSession>,
    pub log: String,
    pub exit_code: Option<i32>,
    pub error: Option<String>,
    pub last_command: String,
}

impl FindJunkTab {
    pub fn is_running(&self) -> bool {
        self.session.is_some()
    }

    fn start(&mut self, core_path: &Path, account: &str) {
        let args = self.form.args(account);
        self.last_command = args.join(" ");
        match ProcessSession::spawn(core_path, &args) {
            Ok(sess) => {
                self.session = Some(sess);
                self.log.clear();
                self.exit_code = None;
                self.error = None;
            }
            Err(e) => self.error = Some(e),
        }
    }

    pub fn poll(&mut self, ctx: &egui::Context) {
        let Some(mut sess) = self.session.take() else {
            return;
        };
        for ev in sess.drain() {
            match ev {
                ProcessEvent::Stdout(line) | ProcessEvent::Stderr(line) => {
                    self.log.push_str(&line);
                    self.log.push('\n');
                }
                ProcessEvent::Exited(code) => {
                    self.exit_code = code;
                }
            }
        }
        if sess.exited {
            self.exit_code = sess.exit_code;
            if sess.exit_code != Some(0) && self.error.is_none() {
                let last = self
                    .log
                    .lines()
                    .rev()
                    .find(|l| !l.trim().is_empty())
                    .unwrap_or("")
                    .trim()
                    .to_string();
                if !last.is_empty() {
                    self.error = Some(last);
                }
            }
        } else {
            self.session = Some(sess);
            ctx.request_repaint_after(Duration::from_millis(100));
        }
    }

    pub fn ui(&mut self, ui: &mut egui::Ui, core_path: &Path, account: &str) {
        egui::ScrollArea::vertical()
            .id_salt("find_junk_scroll")
            .auto_shrink([false, false])
            .show(ui, |ui| {
                ui.heading("Find junk");
                ui.label(
                    "Searches random AmneziaWG junk parameters until the threshold share of endpoints works. The ready-to-run scan command is printed below.",
                );
                ui.add_space(6.0);

                egui::CollapsingHeader::new("Search")
                    .default_open(true)
                    .show(ui, |ui| {
                        widgets::combo_row(
                            ui,
                            "fj_gen_i1",
                            "Generated I1",
                            &mut self.form.gen_i1,
                            crate::forms::GEN_I1_OPTIONS,
                        );
                        widgets::text_row(
                            ui,
                            "I1 SNI",
                            &mut self.form.i1_sni,
                            "hostname for generated I1",
                        );
                        widgets::text_row(
                            ui,
                            "Custom I1",
                            &mut self.form.i1,
                            "packet or \"none\"",
                        );
                        widgets::text_row(ui, "Sample/subnet", &mut self.form.sample, "3");
                        widgets::text_row(ui, "Threshold %", &mut self.form.threshold, "95");
                        widgets::text_row(ui, "Tunnel jobs", &mut self.form.tunnel_jobs, "10");
                    });

                egui::CollapsingHeader::new("Network")
                    .default_open(false)
                    .show(ui, |ui| {
                        widgets::net_fields(ui, &mut self.form.net, true);
                    });

                ui.add_space(4.0);
                ui.horizontal(|ui| {
                    if self.session.is_some() {
                        if ui.button("Stop search").clicked() {
                            if let Some(s) = &self.session {
                                s.stop();
                            }
                        }
                        ui.spinner();
                        ui.label("Searching...");
                    } else if ui.button("Start search").clicked() {
                        self.start(core_path, account);
                    }
                });

                if let Some(err) = &self.error {
                    ui.colored_label(egui::Color32::from_rgb(220, 90, 90), err);
                }

                let found = widgets::last_scan_command(&self.log);
                if let Some(cmd) = &found {
                    ui.add_space(4.0);
                    egui::Frame::group(ui.style()).show(ui, |ui| {
                        ui.label(egui::RichText::new("Ready-to-run command").strong());
                        ui.add(
                            egui::Label::new(egui::RichText::new(cmd).monospace()),
                        );
                        widgets::copy_button(ui, "Copy command", cmd);
                    });
                }

                ui.separator();
                ui.horizontal(|ui| {
                    ui.strong("Output");
                    widgets::copy_button(ui, "Copy log", &self.log);
                });
                widgets::log_view(ui, "find_junk_log", &self.log, 320.0);

                if !self.last_command.is_empty() {
                    egui::CollapsingHeader::new("Command")
                        .default_open(false)
                        .show(ui, |ui| {
                            ui.add(
                                egui::Label::new(
                                    egui::RichText::new(&self.last_command)
                                        .monospace()
                                        .size(11.0),
                                ),
                            );
                        });
                }
            });
    }
}
