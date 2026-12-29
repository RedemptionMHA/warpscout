use std::path::Path;
use std::time::Duration;

use eframe::egui;

use crate::core::{ProcessEvent, ProcessSession};
use crate::forms::{is_awg, is_masque, SocksForm};
use crate::widgets;

#[derive(Default)]
pub struct SocksTab {
    pub form: SocksForm,
    pub session: Option<ProcessSession>,
    pub log: String,
    pub exit_code: Option<i32>,
    pub error: Option<String>,
    pub last_command: String,
}

impl SocksTab {
    pub fn is_running(&self) -> bool {
        self.session.is_some()
    }

    fn start(&mut self, core_path: &Path, account: &str) {
        if self.form.endpoint.trim().is_empty() {
            self.error =
                Some("Endpoint is required (ip:port, as printed by scan -best).".to_string());
            return;
        }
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

    pub fn proxy_url(&self) -> String {
        let host = self.form.listen.trim();
        let port = self.form.port.trim();
        format!("socks5h://{}:{}", host, port)
    }

    pub fn ui(&mut self, ui: &mut egui::Ui, core_path: &Path, account: &str) {
        egui::ScrollArea::vertical()
            .id_salt("socks_scroll")
            .auto_shrink([false, false])
            .show(ui, |ui| {
                ui.heading("SOCKS5 proxy");
                ui.label(
                    "Brings up one tunnel and serves it as a local SOCKS5 proxy for testing. No reconnect or failover.",
                );
                ui.add_space(6.0);

                egui::CollapsingHeader::new("Proxy")
                    .default_open(true)
                    .show(ui, |ui| {
                        widgets::text_row(
                            ui,
                            "Endpoint",
                            &mut self.form.endpoint,
                            "ip:port, e.g. 188.114.99.218:2408",
                        );
                        widgets::combo_row(
                            ui,
                            "socks_proto",
                            "Protocol",
                            &mut self.form.proto,
                            crate::forms::PROTOS,
                        );
                        widgets::text_row(ui, "Listen", &mut self.form.listen, "127.0.0.1");
                        widgets::text_row(ui, "Port", &mut self.form.port, "1080");
                        widgets::text_row(ui, "Timeout (s)", &mut self.form.timeout, "2");
                        widgets::text_row(
                            ui,
                            "Interface",
                            &mut self.form.interface,
                            "Linux only, optional",
                        );
                    });

                let masque = is_masque(&self.form.proto);
                if masque {
                    ui.add_space(2.0);
                    ui.label(egui::RichText::new("MASQUE").strong());
                    widgets::text_row(
                        ui,
                        "SNI",
                        &mut self.form.masque_sni,
                        "default consumer-masque.cloudflareclient.com",
                    );
                    widgets::text_row(
                        ui,
                        "Attempts",
                        &mut self.form.masque_attempts,
                        "default 3",
                    );
                }

                if is_awg(&self.form.proto) {
                    egui::CollapsingHeader::new("AmneziaWG")
                        .default_open(false)
                        .show(ui, |ui| {
                            widgets::awg_fields(ui, &mut self.form.awg, true);
                        });
                }

                let uses_awg31 = self.form.proto == "awg31"
                    || (!self.form.through.trim().is_empty()
                        && self.form.inner_proto == "awg31");
                if uses_awg31 {
                    egui::CollapsingHeader::new("AmneziaWG 3.1")
                        .default_open(false)
                        .show(ui, |ui| {
                            widgets::awg31_fields(ui, &mut self.form.awg31);
                        });
                }

                egui::CollapsingHeader::new("WARP-in-WARP")
                    .default_open(false)
                    .show(ui, |ui| {
                        widgets::text_row(
                            ui,
                            "Through",
                            &mut self.form.through,
                            "outer endpoint IP[:port]",
                        );
                        widgets::combo_row(
                            ui,
                            "socks_inner_proto",
                            "Inner proto",
                            &mut self.form.inner_proto,
                            crate::forms::INNER_PROTOS,
                        );
                    });

                ui.add_space(4.0);
                ui.horizontal(|ui| {
                    if self.session.is_some() {
                        if ui.button("Stop proxy").clicked() {
                            if let Some(s) = &self.session {
                                s.stop();
                            }
                        }
                        ui.spinner();
                        ui.label("Running...");
                    } else if ui.button("Start proxy").clicked() {
                        self.start(core_path, account);
                    }
                    let proxy = self.proxy_url();
                    ui.label("Proxy:");
                    ui.monospace(&proxy);
                    widgets::copy_button(ui, "Copy URL", &proxy);
                });

                if let Some(err) = &self.error {
                    ui.colored_label(egui::Color32::from_rgb(220, 90, 90), err);
                }
                if self.session.is_some() {
                    ui.label(
                        egui::RichText::new(
                            "Use socks5h:// (not socks5://) so hostnames are resolved inside the tunnel.",
                        )
                        .weak(),
                    );
                }

                ui.separator();
                ui.horizontal(|ui| {
                    ui.strong("Output");
                    widgets::copy_button(ui, "Copy log", &self.log);
                });
                widgets::log_view(ui, "socks_log", &self.log, 320.0);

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
