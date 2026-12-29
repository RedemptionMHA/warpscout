#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod core;
mod forms;
mod settings;
mod tabs;
mod widgets;

use std::path::PathBuf;

use eframe::egui;

use crate::settings::Settings;
use crate::tabs::find_junk::FindJunkTab;
use crate::tabs::find_sni::FindSniTab;
use crate::tabs::register::RegisterTab;
use crate::tabs::scan::ScanTab;
use crate::tabs::socks::SocksTab;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Tab {
    Scan,
    Register,
    FindJunk,
    FindSni,
    Socks,
    Settings,
    About,
}

struct WarpscoutApp {
    settings: Settings,
    tab: Tab,
    scan: ScanTab,
    register: RegisterTab,
    find_junk: FindJunkTab,
    find_sni: FindSniTab,
    socks: SocksTab,
    core_path: Option<PathBuf>,
    version_msg: String,
    settings_msg: String,
}

impl WarpscoutApp {
    fn new(_cc: &eframe::CreationContext<'_>) -> Self {
        let settings = Settings::load();
        let mut app = Self {
            settings,
            tab: Tab::Scan,
            scan: ScanTab::default(),
            register: RegisterTab::default(),
            find_junk: FindJunkTab::default(),
            find_sni: FindSniTab::default(),
            socks: SocksTab::default(),
            core_path: None,
            version_msg: String::new(),
            settings_msg: String::new(),
        };
        app.refresh_core();
        app
    }

    fn refresh_core(&mut self) {
        match core::resolve_core(&self.settings.core_path) {
            Ok(path) => {
                self.version_msg = match core::run_version(&path) {
                    Ok(v) => format!("warpscout {}", v),
                    Err(e) => e,
                };
                self.core_path = Some(path);
            }
            Err(e) => {
                self.core_path = None;
                self.version_msg = e;
            }
        }
    }

    fn any_running(&self) -> bool {
        self.scan.is_running()
            || self.register.is_running()
            || self.find_junk.is_running()
            || self.find_sni.is_running()
            || self.socks.is_running()
    }

    fn settings_ui(&mut self, ctx: &egui::Context) {
        egui::CentralPanel::default().show(ctx, |ui| {
            egui::ScrollArea::vertical()
                .id_salt("settings_scroll")
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    ui.heading("Settings");
                    ui.label(if core::embedded_core_available() {
                        "This portable app includes and uses the warpscout core automatically. The override below is for testing an external binary."
                    } else {
                        "No embedded core in this development build. Leave the override empty to auto-detect an external warpscout binary, or set its path here."
                    });
                    ui.add_space(10.0);

                    ui.strong("External core override (testing only)");
                    ui.horizontal(|ui| {
                        ui.add(
                            egui::TextEdit::singleline(&mut self.settings.core_path)
                                .hint_text("leave empty to use the embedded core")
                                .desired_width(520.0),
                        );
                    });
                    ui.horizontal_wrapped(|ui| {
                        if ui.button("Use embedded core").clicked() {
                            self.settings.core_path.clear();
                            self.refresh_core();
                            self.settings_msg = match self.settings.save() {
                                Ok(_) => "Using embedded core.".to_string(),
                                Err(e) => e,
                            };
                        }
                        if ui.button("Auto-detect external").clicked() {
                            match core::detect_core() {
                                Some(p) => {
                                    self.settings.core_path = p.display().to_string();
                                    self.settings_msg =
                                        format!("Detected {}", p.display());
                                    self.refresh_core();
                                    let _ = self.settings.save();
                                }
                                None => {
                                    self.settings_msg = if core::embedded_core_available() {
                                        "No external binary found; embedded core is used."
                                            .to_string()
                                    } else {
                                        "warpscout binary not found next to the app or on PATH"
                                            .to_string()
                                    };
                                }
                            }
                        }
                        if ui.button("Test / version").clicked() {
                            self.refresh_core();
                        }
                        if ui.button("Save settings").clicked() {
                            if let Err(e) = self.settings.save() {
                                self.settings_msg = e;
                            } else {
                                self.refresh_core();
                                self.settings_msg = "Settings saved.".to_string();
                            }
                        }
                    });
                    ui.weak(if core::embedded_core_available() {
                        "Embedded core: included in this executable."
                    } else {
                        "Embedded core: not included in this build (development build)."
                    });

                    ui.add_space(10.0);
                    ui.strong("Account file");
                    ui.horizontal(|ui| {
                        ui.add(
                            egui::TextEdit::singleline(&mut self.settings.account_path)
                                .desired_width(520.0),
                        );
                    });
                    ui.horizontal(|ui| {
                        if ui.button("Default account path").clicked() {
                            self.settings.account_path = settings::default_account_path();
                        }
                    });
                    ui.label(
                        "Passed as -account to every command. Register writes this file; it is needed before scanning.",
                    );

                    ui.add_space(12.0);
                    ui.separator();
                    ui.horizontal(|ui| {
                        ui.label("Effective core:");
                        ui.monospace(
                            self.core_path
                                .as_ref()
                                .map(|p| p.display().to_string())
                                .unwrap_or_else(|| "(not available)".to_string()),
                        );
                    });
                    ui.horizontal(|ui| {
                        ui.label("Status:");
                        ui.monospace(&self.version_msg);
                    });
                    if let Some(path) = settings::settings_file() {
                        ui.weak(format!("Settings file: {}", path.display()));
                    }
                    if !self.settings_msg.is_empty() {
                        ui.add_space(4.0);
                        ui.label(&self.settings_msg);
                    }
                });
        });
    }

    fn about_ui(&self, ctx: &egui::Context) {
        egui::CentralPanel::default().show(ctx, |ui| {
            egui::ScrollArea::vertical()
                .id_salt("about_scroll")
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    ui.heading("About Warpscout GUI");
                    ui.add_space(4.0);
                    ui.label(
                        "A minimal, portable desktop frontend for the Warpscout CLI, built with Rust and egui. The Go core is embedded in the executable, so no installation or separate core file is needed.",
                    );

                    ui.add_space(14.0);
                    ui.strong("Author");
                    ui.label(
                        "Created and maintained by RedemptionMHA. Bug reports, ideas and contributions are welcome on GitHub.",
                    );
                    ui.hyperlink_to(
                        "https://github.com/RedemptionMHA",
                        "https://github.com/RedemptionMHA",
                    );

                    ui.add_space(14.0);
                    ui.strong("Original project and credits");
                    ui.label(
                        "Warpscout GUI is a frontend for the original Warpscout project by vernette. All credit for the core scanning, registration, configuration and networking functionality belongs to the original project and its contributors.",
                    );
                    ui.hyperlink_to(
                        "Original Warpscout project: https://github.com/vernette/warpscout",
                        "https://github.com/vernette/warpscout",
                    );

                    ui.add_space(14.0);
                    ui.strong("License");
                    ui.label("MIT License, following the original Warpscout project.");

                    ui.add_space(14.0);
                    ui.separator();
                    ui.horizontal(|ui| {
                        ui.label("Core status:");
                        ui.monospace(&self.version_msg);
                    });
                });
        });
    }

    fn top_bar(&mut self, ctx: &egui::Context) {
        let any_running = self.any_running();
        egui::TopBottomPanel::top("top_bar").show(ctx, |ui| {
            ui.add_space(4.0);
            ui.horizontal_wrapped(|ui| {
                ui.heading("warpscout");
                ui.separator();
                for (tab, label) in [
                    (Tab::Scan, "Scan"),
                    (Tab::Register, "Register"),
                    (Tab::FindJunk, "Find junk"),
                    (Tab::FindSni, "Find SNI"),
                    (Tab::Socks, "SOCKS"),
                    (Tab::Settings, "Settings"),
                    (Tab::About, "About"),
                ] {
                    if ui.selectable_label(self.tab == tab, label).clicked() {
                        self.tab = tab;
                    }
                }
                if any_running {
                    ui.separator();
                    ui.spinner();
                    ui.label("running");
                }
            });
            ui.add_space(4.0);
        });
    }

    fn status_bar(&self, ctx: &egui::Context) {
        egui::TopBottomPanel::bottom("status_bar").show(ctx, |ui| {
            ui.horizontal(|ui| {
                let core_label = self
                    .core_path
                    .as_ref()
                    .map(|p| p.display().to_string())
                    .unwrap_or_else(|| "(not available)".to_string());
                ui.label(format!("Core: {}", core_label));
                ui.separator();
                ui.label(format!("Account: {}", self.settings.account_path.trim()));
                ui.separator();
                ui.label(&self.version_msg);
            });
        });
    }
}

impl eframe::App for WarpscoutApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.scan.poll(ctx);
        self.register.poll(ctx);
        self.find_junk.poll(ctx);
        self.find_sni.poll(ctx);
        self.socks.poll(ctx);

        let core_path = self.core_path.clone().unwrap_or_default();
        let account = self.settings.account_path.trim().to_string();

        self.top_bar(ctx);
        self.status_bar(ctx);

        match self.tab {
            Tab::Scan => {
                let mut use_socks: Option<String> = None;

                egui::SidePanel::left("scan_controls")
                    .resizable(true)
                    .default_width(400.0)
                    .min_width(300.0)
                    .show(ctx, |ui| {
                        egui::ScrollArea::vertical()
                            .id_salt("scan_controls_scroll")
                            .auto_shrink([false, false])
                            .show(ui, |ui| {
                                self.scan.controls_ui(ui, &core_path, &account);
                            });
                    });

                egui::CentralPanel::default().show(ctx, |ui| {
                    self.scan
                        .results_ui(ui, &core_path, &account, &mut use_socks);
                });

                if let Some(ep) = use_socks {
                    self.socks.form.endpoint = ep;
                    self.socks.form.proto = self.scan.form.proto.clone();
                    self.socks.form.timeout = self.scan.form.net.timeout.clone();
                    self.socks.form.interface = self.scan.form.net.interface.clone();
                    self.socks.form.awg = self.scan.form.awg.clone();
                    self.socks.form.awg31 = self.scan.form.awg31.clone();
                    self.socks.form.masque_sni = self.scan.form.masque_sni.clone();
                    self.socks.form.masque_attempts = self.scan.form.masque_attempts.clone();
                    self.socks.form.through = self.scan.form.through.clone();
                    self.socks.form.inner_proto = self.scan.form.inner_proto.clone();
                    self.tab = Tab::Socks;
                }
            }
            Tab::Register => {
                egui::CentralPanel::default().show(ctx, |ui| {
                    self.register.ui(ui, &core_path, &account);
                });
            }
            Tab::FindJunk => {
                egui::CentralPanel::default().show(ctx, |ui| {
                    self.find_junk.ui(ui, &core_path, &account);
                });
            }
            Tab::FindSni => {
                egui::CentralPanel::default().show(ctx, |ui| {
                    self.find_sni.ui(ui, &core_path, &account);
                });
            }
            Tab::Socks => {
                egui::CentralPanel::default().show(ctx, |ui| {
                    self.socks.ui(ui, &core_path, &account);
                });
            }
            Tab::Settings => self.settings_ui(ctx),
            Tab::About => self.about_ui(ctx),
        }
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        let _ = self.settings.save();
    }
}

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1180.0, 780.0])
            .with_min_inner_size([840.0, 560.0]),
        ..Default::default()
    };
    eframe::run_native(
        "Warpscout",
        options,
        Box::new(|cc| Ok(Box::new(WarpscoutApp::new(cc)))),
    )
}
