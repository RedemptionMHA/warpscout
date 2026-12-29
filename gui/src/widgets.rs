use eframe::egui;

use crate::forms::{
    Awg31Form, AwgForm, ConfigForm, NetForm, BEST_BY, CONF_TYPES, GEN_I1_OPTIONS, INNER_PROTOS,
    SWEEP_PORTS,
};

pub fn combo_raw(ui: &mut egui::Ui, id: &str, value: &mut String, options: &[&str]) {
    let shown = if value.is_empty() {
        "(default)".to_string()
    } else {
        value.clone()
    };
    egui::ComboBox::from_id_salt(id)
        .selected_text(shown)
        .width(170.0)
        .show_ui(ui, |ui| {
            for opt in options {
                let label = if opt.is_empty() { "(default)" } else { opt };
                ui.selectable_value(value, (*opt).to_string(), label);
            }
        });
}

pub fn combo_row(ui: &mut egui::Ui, id: &str, label: &str, value: &mut String, options: &[&str]) {
    ui.horizontal(|ui| {
        ui.add_sized([120.0, 18.0], egui::Label::new(label));
        combo_raw(ui, id, value, options);
    });
}

pub fn text_row(ui: &mut egui::Ui, label: &str, value: &mut String, hint: &str) {
    ui.horizontal(|ui| {
        ui.add_sized([120.0, 18.0], egui::Label::new(label));
        ui.add(
            egui::TextEdit::singleline(value)
                .hint_text(hint)
                .desired_width(200.0),
        );
    });
}

pub fn checkbox_row(ui: &mut egui::Ui, label: &str, value: &mut bool) {
    ui.horizontal(|ui| {
        ui.add_sized([120.0, 18.0], egui::Label::new(""));
        ui.checkbox(value, label);
    });
}

pub fn net_fields(ui: &mut egui::Ui, net: &mut NetForm, with_family_and_target: bool) {
    text_row(ui, "Timeout (s)", &mut net.timeout, "2");
    if with_family_and_target {
        checkbox_row(ui, "IPv6 endpoints", &mut net.ipv6);
        text_row(
            ui,
            "Target",
            &mut net.target,
            "IP, CIDR or comma-separated list",
        );
    }
    text_row(ui, "Interface", &mut net.interface, "Linux only, optional");
}

pub fn awg_fields(ui: &mut egui::Ui, awg: &mut AwgForm, allow_gen_junk: bool) {
    if allow_gen_junk {
        checkbox_row(ui, "Randomize junk params", &mut awg.gen_junk);
    }
    combo_row(
        ui,
        "gen_i1_combo",
        "Generated I1",
        &mut awg.gen_i1,
        GEN_I1_OPTIONS,
    );
    text_row(ui, "I1 SNI", &mut awg.i1_sni, "hostname for generated I1");
    text_row(ui, "Jc", &mut awg.jc, "default 6");
    text_row(ui, "Jmin", &mut awg.jmin, "default 10");
    text_row(ui, "Jmax", &mut awg.jmax, "default 50");
    text_row(
        ui,
        "Custom I1",
        &mut awg.i1,
        "packet or \"none\" (default iCloud)",
    );
}

pub fn awg31_fields(ui: &mut egui::Ui, awg31: &mut Awg31Form) {
    text_row(ui, "Padding", &mut awg31.padding, "16-128");
    text_row(ui, "Rekey after", &mut awg31.rekey_after, "N or MIN-MAX");
    text_row(
        ui,
        "Rekey timeout",
        &mut awg31.rekey_timeout,
        "N or MIN-MAX",
    );
    text_row(ui, "Reject after", &mut awg31.reject_after, "N or MIN-MAX");
    text_row(
        ui,
        "Keepalive timeout",
        &mut awg31.keepalive_timeout,
        "N or MIN-MAX",
    );
    text_row(
        ui,
        "Max handshakes",
        &mut awg31.max_handshakes,
        "N or MIN-MAX",
    );
    checkbox_row(ui, "Disable cookies", &mut awg31.disable_cookies);
    checkbox_row(ui, "Random trailers", &mut awg31.random_trailers);
}

pub fn config_fields(ui: &mut egui::Ui, cfg: &mut ConfigForm) {
    combo_row(
        ui,
        "conf_type_combo",
        "Config format",
        &mut cfg.conf_type,
        CONF_TYPES,
    );
    let native = cfg.conf_type == "native";
    ui.horizontal(|ui| {
        ui.add_sized([120.0, 18.0], egui::Label::new(""));
        ui.add_enabled(
            native,
            egui::Checkbox::new(&mut cfg.table_off, "Table = off"),
        );
    });
    text_row(ui, "MTU", &mut cfg.mtu, "default: omit");
    let sing_box = cfg.conf_type == "sing-box";
    ui.horizontal(|ui| {
        ui.add_sized([120.0, 18.0], egui::Label::new("DNS"));
        ui.add_enabled(
            !cfg.no_dns && !sing_box,
            egui::TextEdit::singleline(&mut cfg.dns)
                .hint_text("1.1.1.1,1.0.0.1")
                .desired_width(200.0),
        );
    });
    ui.horizontal(|ui| {
        ui.add_sized([120.0, 18.0], egui::Label::new(""));
        ui.add_enabled(
            !sing_box,
            egui::Checkbox::new(&mut cfg.no_dns, "No DNS line"),
        );
    });
}

pub fn all_scan_controls(ui: &mut egui::Ui, form: &mut crate::forms::ScanForm) {
    ui.heading("Scan");
    ui.add_space(4.0);

    egui::CollapsingHeader::new("Core options")
        .default_open(true)
        .show(ui, |ui| {
            combo_row(
                ui,
                "scan_proto",
                "Protocol",
                &mut form.proto,
                crate::forms::PROTOS,
            );
            checkbox_row(ui, "In-tunnel ping/loss", &mut form.tun_ping);
            text_row(ui, "Ping target", &mut form.ping_target, "default 1.1.1.1");
            text_row(
                ui,
                "Ping count",
                &mut form.tun_ping_count,
                "min 5, default 10",
            );
            checkbox_row(ui, "Speed test", &mut form.speed);
            combo_row(ui, "scan_best_by", "Best by", &mut form.best_by, BEST_BY);
        });

    egui::CollapsingHeader::new("Endpoint & network")
        .default_open(true)
        .show(ui, |ui| {
            net_fields(ui, &mut form.net, true);
            text_row(ui, "Sample/subnet", &mut form.sample, "5");
            checkbox_row(ui, "Full scan (all 256)", &mut form.full);
            text_row(ui, "Tunnel jobs", &mut form.tunnel_jobs, "10");
            text_row(ui, "Pinned port", &mut form.port, "optional");
            combo_row(
                ui,
                "scan_sweep",
                "Sweep ports",
                &mut form.sweep_ports,
                SWEEP_PORTS,
            );
        });

    let masque = crate::forms::is_masque(&form.proto);
    if masque {
        ui.add_space(2.0);
        ui.label(egui::RichText::new("MASQUE").strong());
        text_row(
            ui,
            "SNI",
            &mut form.masque_sni,
            "default consumer-masque.cloudflareclient.com",
        );
        text_row(ui, "Attempts", &mut form.masque_attempts, "default 3");
        ui.weak("Node/country filters do not apply to MASQUE.");
    } else {
        egui::CollapsingHeader::new("Filters")
            .default_open(false)
            .show(ui, |ui| {
                text_row(ui, "Node", &mut form.node, "e.g. HEL,ARN");
                text_row(ui, "Country", &mut form.country, "e.g. DE,NL");
                text_row(ui, "Exclude node", &mut form.exclude_node, "e.g. DME");
                text_row(ui, "Exclude country", &mut form.exclude_country, "e.g. RU");
            });
    }

    if crate::forms::is_awg(&form.proto) {
        egui::CollapsingHeader::new("AmneziaWG")
            .default_open(false)
            .show(ui, |ui| {
                awg_fields(ui, &mut form.awg, true);
            });
    }

    let uses_awg31 =
        form.proto == "awg31" || (!form.through.trim().is_empty() && form.inner_proto == "awg31");
    if uses_awg31 {
        egui::CollapsingHeader::new("AmneziaWG 3.1")
            .default_open(false)
            .show(ui, |ui| {
                awg31_fields(ui, &mut form.awg31);
            });
    }

    egui::CollapsingHeader::new("WARP-in-WARP")
        .default_open(false)
        .show(ui, |ui| {
            text_row(ui, "Through", &mut form.through, "outer endpoint IP[:port]");
            combo_row(
                ui,
                "scan_inner_proto",
                "Inner proto",
                &mut form.inner_proto,
                INNER_PROTOS,
            );
            ui.weak("Nests two WireGuard-family tunnels.");
        });

    egui::CollapsingHeader::new("Output & config")
        .default_open(false)
        .show(ui, |ui| {
            config_fields(ui, &mut form.config);
            text_row(
                ui,
                "Write best config",
                &mut form.write_conf_path,
                "optional file path after scan",
            );
            text_row(
                ui,
                "Report file",
                &mut form.report_path,
                "optional, -o FILE",
            );
        });
}

pub fn log_view(ui: &mut egui::Ui, id: &str, log: &str, height: f32) {
    egui::ScrollArea::vertical()
        .id_salt(id)
        .max_height(height)
        .auto_shrink([false, false])
        .show(ui, |ui| {
            if log.trim().is_empty() {
                ui.weak("No output yet.");
            } else {
                ui.add(egui::Label::new(
                    egui::RichText::new(log).monospace().size(12.0),
                ));
            }
        });
}

pub fn copy_button(ui: &mut egui::Ui, label: &str, text: &str) -> bool {
    let clicked = ui
        .add_enabled(!text.is_empty(), egui::Button::new(label))
        .clicked();
    if clicked {
        ui.ctx().copy_text(text.to_string());
    }
    clicked
}

pub fn last_scan_command(log: &str) -> Option<String> {
    log.lines()
        .rev()
        .map(str::trim)
        .find(|line| line.contains("warpscout") && line.contains(" scan "))
        .map(str::to_string)
}
