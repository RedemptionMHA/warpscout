pub const PROTOS: &[&str] = &["wg", "awg", "awg31", "masque", "masque-h2"];
pub const GEN_I1_OPTIONS: &[&str] = &["", "quic", "dns", "sip", "stun", "random"];
pub const CONF_TYPES: &[&str] = &["native", "mihomo", "mihomo-json", "xray", "sing-box"];
pub const SWEEP_PORTS: &[&str] = &["", "open", "all"];
pub const BEST_BY: &[&str] = &["ping", "speed"];
pub const INNER_PROTOS: &[&str] = &["wg", "awg", "awg31"];
pub const MASQUE_PROTOS: &[&str] = &["masque", "masque-h2"];

fn push_opt(args: &mut Vec<String>, flag: &str, value: &str) {
    let value = value.trim();
    if !value.is_empty() {
        args.push(flag.to_string());
        args.push(value.to_string());
    }
}

pub fn is_masque(proto: &str) -> bool {
    proto == "masque" || proto == "masque-h2"
}

pub fn is_awg(proto: &str) -> bool {
    proto == "awg" || proto == "awg31"
}

#[derive(Clone)]
pub struct NetForm {
    pub timeout: String,
    pub ipv6: bool,
    pub target: String,
    pub interface: String,
}

impl Default for NetForm {
    fn default() -> Self {
        Self {
            timeout: "2".to_string(),
            ipv6: false,
            target: String::new(),
            interface: String::new(),
        }
    }
}

impl NetForm {
    pub fn push_args(&self, args: &mut Vec<String>, with_family_and_target: bool) {
        push_opt(args, "-timeout", &self.timeout);
        if with_family_and_target {
            if self.ipv6 {
                args.push("-ipv6".to_string());
            }
            push_opt(args, "-target", &self.target);
        }
        push_opt(args, "-interface", &self.interface);
    }
}

#[derive(Clone, Default)]
pub struct AwgForm {
    pub gen_junk: bool,
    pub gen_i1: String,
    pub i1_sni: String,
    pub jc: String,
    pub jmin: String,
    pub jmax: String,
    pub i1: String,
}

impl AwgForm {
    pub fn push_args(&self, args: &mut Vec<String>, allow_gen_junk: bool) {
        if allow_gen_junk && self.gen_junk {
            args.push("-gen-junk".to_string());
        }
        push_opt(args, "-gen-i1", &self.gen_i1);
        push_opt(args, "-i1-sni", &self.i1_sni);
        push_opt(args, "-jc", &self.jc);
        push_opt(args, "-jmin", &self.jmin);
        push_opt(args, "-jmax", &self.jmax);
        push_opt(args, "-i1", &self.i1);
    }
}

#[derive(Clone)]
pub struct Awg31Form {
    pub padding: String,
    pub rekey_after: String,
    pub rekey_timeout: String,
    pub reject_after: String,
    pub keepalive_timeout: String,
    pub max_handshakes: String,
    pub disable_cookies: bool,
    pub random_trailers: bool,
}

impl Default for Awg31Form {
    fn default() -> Self {
        Self {
            padding: "16-128".to_string(),
            rekey_after: String::new(),
            rekey_timeout: String::new(),
            reject_after: String::new(),
            keepalive_timeout: String::new(),
            max_handshakes: String::new(),
            disable_cookies: false,
            random_trailers: true,
        }
    }
}

impl Awg31Form {
    pub fn push_args(&self, args: &mut Vec<String>) {
        push_opt(args, "-padding", &self.padding);
        push_opt(args, "-rekey-after", &self.rekey_after);
        push_opt(args, "-rekey-timeout", &self.rekey_timeout);
        push_opt(args, "-reject-after", &self.reject_after);
        push_opt(args, "-keepalive-timeout", &self.keepalive_timeout);
        push_opt(args, "-max-handshakes", &self.max_handshakes);
        if self.disable_cookies {
            args.push("-disable-cookies".to_string());
        }
        args.push(format!("-random-trailers={}", self.random_trailers));
    }
}

#[derive(Clone)]
pub struct ConfigForm {
    pub conf_type: String,
    pub table_off: bool,
    pub mtu: String,
    pub dns: String,
    pub no_dns: bool,
}

impl Default for ConfigForm {
    fn default() -> Self {
        Self {
            conf_type: "native".to_string(),
            table_off: false,
            mtu: String::new(),
            dns: String::new(),
            no_dns: false,
        }
    }
}

impl ConfigForm {
    pub fn push_args(&self, args: &mut Vec<String>, conf_path: &str) {
        if conf_path.is_empty() {
            return;
        }
        args.push("-conf".to_string());
        args.push(conf_path.to_string());
        if self.conf_type != "native" {
            args.push("-conf-type".to_string());
            args.push(self.conf_type.clone());
        }
        if self.conf_type == "native" && self.table_off {
            args.push("-table-off".to_string());
        }
        push_opt(args, "-mtu", &self.mtu);
        if self.conf_type != "sing-box" {
            if self.no_dns {
                args.push("-no-dns".to_string());
            } else {
                push_opt(args, "-dns", &self.dns);
            }
        }
    }
}

#[derive(Clone)]
pub struct ScanForm {
    pub proto: String,
    pub net: NetForm,
    pub tun_ping: bool,
    pub ping_target: String,
    pub tun_ping_count: String,
    pub speed: bool,
    pub best_by: String,
    pub sample: String,
    pub full: bool,
    pub tunnel_jobs: String,
    pub port: String,
    pub sweep_ports: String,
    pub node: String,
    pub country: String,
    pub exclude_node: String,
    pub exclude_country: String,
    pub masque_sni: String,
    pub masque_attempts: String,
    pub awg: AwgForm,
    pub awg31: Awg31Form,
    pub through: String,
    pub inner_proto: String,
    pub config: ConfigForm,
    pub write_conf_path: String,
    pub report_path: String,
}

impl Default for ScanForm {
    fn default() -> Self {
        Self {
            proto: "awg".to_string(),
            net: NetForm::default(),
            tun_ping: false,
            ping_target: String::new(),
            tun_ping_count: String::new(),
            speed: false,
            best_by: "ping".to_string(),
            sample: "5".to_string(),
            full: false,
            tunnel_jobs: "10".to_string(),
            port: String::new(),
            sweep_ports: String::new(),
            node: String::new(),
            country: String::new(),
            exclude_node: String::new(),
            exclude_country: String::new(),
            masque_sni: String::new(),
            masque_attempts: String::new(),
            awg: AwgForm::default(),
            awg31: Awg31Form::default(),
            through: String::new(),
            inner_proto: "wg".to_string(),
            config: ConfigForm::default(),
            write_conf_path: String::new(),
            report_path: String::new(),
        }
    }
}

impl ScanForm {
    pub fn scan_args(&self, account: &str) -> Vec<String> {
        self.build_args(account, None)
    }

    /// Args to re-check one selected endpoint and print its config on stdout.
    pub fn config_args(&self, account: &str, ip: &str, port: u16) -> Vec<String> {
        self.build_args(account, Some((ip, port)))
    }

    fn build_args(&self, account: &str, config_target: Option<(&str, u16)>) -> Vec<String> {
        let mut args = vec!["scan".to_string()];
        args.push("-account".to_string());
        args.push(account.to_string());
        args.push("-proto".to_string());
        args.push(self.proto.clone());

        let masque = is_masque(&self.proto);
        let awg = is_awg(&self.proto);
        let uses_awg31 = self.proto == "awg31"
            || (!self.through.trim().is_empty() && self.inner_proto == "awg31");

        if let Some((ip, port)) = config_target {
            // Re-verify just the selected endpoint and emit its config to stdout.
            push_opt(&mut args, "-timeout", &self.net.timeout);
            push_opt(&mut args, "-interface", &self.net.interface);
            args.push("-target".to_string());
            args.push(ip.to_string());
            args.push("-port".to_string());
            args.push(port.to_string());
            args.push("-tunnel-jobs".to_string());
            args.push("1".to_string());

            if !self.through.trim().is_empty() {
                args.push("-through".to_string());
                args.push(self.through.trim().to_string());
                args.push("-inner-proto".to_string());
                args.push(if self.inner_proto.trim().is_empty() {
                    "wg".to_string()
                } else {
                    self.inner_proto.trim().to_string()
                });
            }
            if awg {
                self.awg.push_args(&mut args, true);
            }
            if uses_awg31 {
                self.awg31.push_args(&mut args);
            }
            if masque {
                push_opt(&mut args, "-masque-sni", &self.masque_sni);
                push_opt(&mut args, "-masque-attempts", &self.masque_attempts);
            }
            self.config.push_args(&mut args, "-");
            args.push("-no-report".to_string());
            args.push("-plain".to_string());
            return args;
        }

        self.net.push_args(&mut args, true);

        if self.tun_ping {
            args.push("-tun-ping".to_string());
        }
        push_opt(&mut args, "-tun-ping-count", &self.tun_ping_count);
        if self.tun_ping || !self.tun_ping_count.trim().is_empty() {
            push_opt(&mut args, "-ping-target", &self.ping_target);
        }
        if self.speed {
            args.push("-speed".to_string());
        }
        if !self.best_by.trim().is_empty() {
            args.push("-best-by".to_string());
            args.push(self.best_by.trim().to_string());
        }
        if self.full {
            args.push("-full".to_string());
        } else {
            push_opt(&mut args, "-sample", &self.sample);
        }
        push_opt(&mut args, "-tunnel-jobs", &self.tunnel_jobs);
        push_opt(&mut args, "-port", &self.port);
        if !masque {
            push_opt(&mut args, "-sweep-ports", &self.sweep_ports);
            push_opt(&mut args, "-node", &self.node);
            push_opt(&mut args, "-country", &self.country);
            push_opt(&mut args, "-exclude-node", &self.exclude_node);
            push_opt(&mut args, "-exclude-country", &self.exclude_country);
        }
        if masque {
            push_opt(&mut args, "-masque-sni", &self.masque_sni);
            push_opt(&mut args, "-masque-attempts", &self.masque_attempts);
        }
        if awg {
            self.awg.push_args(&mut args, true);
        }
        if uses_awg31 {
            self.awg31.push_args(&mut args);
        }
        if !self.through.trim().is_empty() {
            args.push("-through".to_string());
            args.push(self.through.trim().to_string());
            args.push("-inner-proto".to_string());
            args.push(if self.inner_proto.trim().is_empty() {
                "wg".to_string()
            } else {
                self.inner_proto.trim().to_string()
            });
        }
        if !self.write_conf_path.trim().is_empty() {
            self.config
                .push_args(&mut args, self.write_conf_path.trim());
        }
        if !self.report_path.trim().is_empty() {
            args.push("-output".to_string());
            args.push(self.report_path.trim().to_string());
        }
        args.push("-stream-json".to_string());
        args
    }
}

#[derive(Clone)]
pub struct RegisterForm {
    pub net: NetForm,
    pub proxy: String,
    pub relay: String,
    pub fresh: bool,
    pub awg: AwgForm,
}

impl Default for RegisterForm {
    fn default() -> Self {
        Self {
            net: NetForm::default(),
            proxy: String::new(),
            relay: "https://edge-client-api.vercel.app".to_string(),
            fresh: false,
            awg: AwgForm::default(),
        }
    }
}

impl RegisterForm {
    pub fn args(&self, account: &str) -> Vec<String> {
        let mut args = vec!["register".to_string()];
        args.push("-account".to_string());
        args.push(account.to_string());
        self.net.push_args(&mut args, true);
        push_opt(&mut args, "-proxy", &self.proxy);
        push_opt(&mut args, "-relay", &self.relay);
        if self.fresh {
            args.push("-fresh".to_string());
        }
        self.awg.push_args(&mut args, true);
        args.push("-plain".to_string());
        args
    }
}

#[derive(Clone)]
pub struct FindJunkForm {
    pub net: NetForm,
    pub gen_i1: String,
    pub i1_sni: String,
    pub i1: String,
    pub sample: String,
    pub threshold: String,
    pub tunnel_jobs: String,
}

impl Default for FindJunkForm {
    fn default() -> Self {
        Self {
            net: NetForm::default(),
            gen_i1: "random".to_string(),
            i1_sni: String::new(),
            i1: String::new(),
            sample: "3".to_string(),
            threshold: "95".to_string(),
            tunnel_jobs: "10".to_string(),
        }
    }
}

impl FindJunkForm {
    pub fn args(&self, account: &str) -> Vec<String> {
        let mut args = vec!["find-junk".to_string()];
        args.push("-account".to_string());
        args.push(account.to_string());
        self.net.push_args(&mut args, true);
        push_opt(&mut args, "-gen-i1", &self.gen_i1);
        push_opt(&mut args, "-i1-sni", &self.i1_sni);
        push_opt(&mut args, "-i1", &self.i1);
        push_opt(&mut args, "-sample", &self.sample);
        push_opt(&mut args, "-threshold", &self.threshold);
        push_opt(&mut args, "-tunnel-jobs", &self.tunnel_jobs);
        args.push("-plain".to_string());
        args
    }
}

#[derive(Clone)]
pub struct FindSniForm {
    pub proto: String,
    pub net: NetForm,
    pub threshold: String,
    pub tunnel_jobs: String,
    pub masque_attempts: String,
}

impl Default for FindSniForm {
    fn default() -> Self {
        Self {
            proto: "masque".to_string(),
            net: NetForm::default(),
            threshold: "70".to_string(),
            tunnel_jobs: String::new(),
            masque_attempts: String::new(),
        }
    }
}

impl FindSniForm {
    pub fn args(&self, account: &str) -> Vec<String> {
        let mut args = vec!["find-sni".to_string()];
        args.push("-account".to_string());
        args.push(account.to_string());
        args.push("-proto".to_string());
        args.push(self.proto.clone());
        self.net.push_args(&mut args, true);
        push_opt(&mut args, "-threshold", &self.threshold);
        push_opt(&mut args, "-tunnel-jobs", &self.tunnel_jobs);
        push_opt(&mut args, "-masque-attempts", &self.masque_attempts);
        args.push("-plain".to_string());
        args
    }
}

#[derive(Clone)]
pub struct SocksForm {
    pub endpoint: String,
    pub proto: String,
    pub listen: String,
    pub port: String,
    pub timeout: String,
    pub interface: String,
    pub awg: AwgForm,
    pub awg31: Awg31Form,
    pub masque_sni: String,
    pub masque_attempts: String,
    pub through: String,
    pub inner_proto: String,
}

impl Default for SocksForm {
    fn default() -> Self {
        Self {
            endpoint: String::new(),
            proto: "awg".to_string(),
            listen: "127.0.0.1".to_string(),
            port: "1080".to_string(),
            timeout: "2".to_string(),
            interface: String::new(),
            awg: AwgForm::default(),
            awg31: Awg31Form::default(),
            masque_sni: String::new(),
            masque_attempts: String::new(),
            through: String::new(),
            inner_proto: "wg".to_string(),
        }
    }
}

impl SocksForm {
    pub fn args(&self, account: &str) -> Vec<String> {
        let mut args = vec!["socks".to_string()];
        args.push("-account".to_string());
        args.push(account.to_string());
        args.push("-endpoint".to_string());
        args.push(self.endpoint.trim().to_string());
        args.push("-proto".to_string());
        args.push(self.proto.clone());
        push_opt(&mut args, "-listen", &self.listen);
        push_opt(&mut args, "-port", &self.port);
        push_opt(&mut args, "-timeout", &self.timeout);
        push_opt(&mut args, "-interface", &self.interface);

        let masque = is_masque(&self.proto);
        let awg = is_awg(&self.proto);
        let uses_awg31 = self.proto == "awg31"
            || (!self.through.trim().is_empty() && self.inner_proto == "awg31");
        if awg {
            self.awg.push_args(&mut args, true);
        }
        if uses_awg31 {
            self.awg31.push_args(&mut args);
        }
        if masque {
            push_opt(&mut args, "-masque-sni", &self.masque_sni);
            push_opt(&mut args, "-masque-attempts", &self.masque_attempts);
        }
        if !self.through.trim().is_empty() {
            args.push("-through".to_string());
            args.push(self.through.trim().to_string());
            args.push("-inner-proto".to_string());
            args.push(if self.inner_proto.trim().is_empty() {
                "wg".to_string()
            } else {
                self.inner_proto.trim().to_string()
            });
        }
        args
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn has_arg(args: &[String], flag: &str, value: &str) -> bool {
        args.windows(2)
            .any(|pair| pair[0] == flag && pair[1] == value)
    }

    #[test]
    fn scan_defaults_use_stream_json_and_account() {
        let args = ScanForm::default().scan_args("/tmp/account.json");
        assert_eq!(args[0], "scan");
        assert!(has_arg(&args, "-account", "/tmp/account.json"));
        assert!(has_arg(&args, "-proto", "awg"));
        assert!(has_arg(&args, "-sample", "5"));
        assert!(has_arg(&args, "-tunnel-jobs", "10"));
        assert_eq!(args.last().map(String::as_str), Some("-stream-json"));
        // Filters and MASQUE/awg31 flags are omitted when unused.
        assert!(!args.iter().any(|a| a == "-node"));
        assert!(!args.iter().any(|a| a == "-padding"));
    }

    #[test]
    fn scan_masque_omits_filters_and_adds_sni() {
        let form = ScanForm {
            proto: "masque-h2".to_string(),
            node: "HEL".to_string(),
            masque_sni: "www.apple.com".to_string(),
            ..Default::default()
        };
        let args = form.scan_args("acc.json");
        assert!(has_arg(&args, "-proto", "masque-h2"));
        assert!(has_arg(&args, "-masque-sni", "www.apple.com"));
        assert!(!args.iter().any(|a| a == "-node"));
    }

    #[test]
    fn scan_awg31_adds_version_flags() {
        let mut form = ScanForm {
            proto: "awg31".to_string(),
            ..Default::default()
        };
        form.awg.gen_i1 = "quic".to_string();
        form.awg31.random_trailers = false;
        let args = form.scan_args("acc.json");
        assert!(has_arg(&args, "-gen-i1", "quic"));
        assert!(has_arg(&args, "-padding", "16-128"));
        assert!(args.iter().any(|a| a == "-random-trailers=false"));
    }

    #[test]
    fn config_args_target_one_endpoint_and_print_config() {
        let mut form = ScanForm::default();
        form.config.conf_type = "mihomo".to_string();
        form.config.table_off = true; // must not be passed for mihomo
        form.config.dns = "9.9.9.9".to_string();
        form.report_path = "/tmp/report.txt".to_string();
        let args = form.config_args("acc.json", "188.114.98.58", 2408);
        assert!(has_arg(&args, "-target", "188.114.98.58"));
        assert!(has_arg(&args, "-port", "2408"));
        assert!(has_arg(&args, "-conf", "-"));
        assert!(has_arg(&args, "-conf-type", "mihomo"));
        assert!(has_arg(&args, "-dns", "9.9.9.9"));
        assert!(!args.iter().any(|a| a == "-table-off"));
        assert!(!args.iter().any(|a| a == "-stream-json"));
        assert!(!args.iter().any(|a| a == "-output"));
        assert!(args.iter().any(|a| a == "-plain"));
    }

    #[test]
    fn socks_includes_nesting_and_awg_args() {
        let mut form = SocksForm {
            endpoint: "188.114.98.58:2408".to_string(),
            through: "8.47.69.130:2408".to_string(),
            ..Default::default()
        };
        form.awg.gen_i1 = "dns".to_string();
        let args = form.args("acc.json");
        assert_eq!(args[0], "socks");
        assert!(has_arg(&args, "-endpoint", "188.114.98.58:2408"));
        assert!(has_arg(&args, "-through", "8.47.69.130:2408"));
        assert!(has_arg(&args, "-inner-proto", "wg"));
        assert!(has_arg(&args, "-gen-i1", "dns"));
    }
}
