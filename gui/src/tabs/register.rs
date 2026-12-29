use std::path::Path;
use std::time::Duration;

use eframe::egui;

use crate::core::{ProcessEvent, ProcessSession};
use crate::forms::RegisterForm;
use crate::widgets;

#[derive(Default)]
pub struct RegisterTab {
    pub form: RegisterForm,
    pub session: Option<ProcessSession>,
    pub log: String,
    pub exit_code: Option<i32>,
    pub error: Option<String>,
    pub last_command: String,
}

impl RegisterTab {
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
            .id_salt("register_scroll")
            .auto_shrink([false, false])
            .show(ui, |ui| {
                ui.heading("Register WARP account");
                ui.label(
                    "Creates or rotates the account file used by scan, find-junk, find-sni and socks.",
                );
                ui.add_space(6.0);

                egui::CollapsingHeader::new("Registration")
                    .default_open(true)
                    .show(ui, |ui| {
                        widgets::net_fields(ui, &mut self.form.net, true);
                        widgets::text_row(ui, "Proxy", &mut self.form.proxy, "http(s) or socks5 URL");
                        widgets::text_row(
                            ui,
                            "Relay",
                            &mut self.form.relay,
                            "URL or \"none\"",
                        );
                        widgets::checkbox_row(ui, "Force fresh account", &mut self.form.fresh);
                    });

                egui::CollapsingHeader::new("AmneziaWG fallback")
                    .default_open(false)
                    .show(ui, |ui| {
                        widgets::awg_fields(ui, &mut self.form.awg, true);
                    });

                ui.add_space(4.0);
                ui.horizontal(|ui| {
                    if self.session.is_some() {
                        if ui.button("Stop").clicked() {
                            if let Some(s) = &self.session {
                                s.stop();
                            }
                        }
                        ui.spinner();
                        ui.label("Registering...");
                    } else if ui.button("Register").clicked() {
                        self.start(core_path, account);
                    }
                    ui.weak(format!("Account: {}", account));
                });

                if let Some(err) = &self.error {
                    ui.colored_label(egui::Color32::from_rgb(220, 90, 90), err);
                }
                if self.exit_code == Some(0) && self.session.is_none() && !self.log.trim().is_empty() {
                    ui.colored_label(egui::Color32::from_rgb(90, 190, 110), "Done.");
                }

                ui.separator();
                ui.horizontal(|ui| {
                    ui.strong("Output");
                    widgets::copy_button(ui, "Copy log", &self.log);
                });
                widgets::log_view(ui, "register_log", &self.log, 300.0);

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
