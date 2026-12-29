use std::env;
use std::fs;
use std::io::{BufRead, BufReader, Read};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::mpsc::{self, Receiver, TryRecvError};
use std::sync::{Arc, Mutex};
use std::thread;

use serde::{Deserialize, Serialize};

const EMBEDDED_CORE: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/warpscout-core"));

/// One line from either child stream, or the final exit notification.
#[derive(Debug, Clone)]
pub enum ProcessEvent {
    Stdout(String),
    Stderr(String),
    Exited(Option<i32>),
}

struct ProcessHandle {
    child: Arc<Mutex<Child>>,
}

impl ProcessHandle {
    fn kill(&self) {
        let Ok(child) = self.child.lock() else {
            return;
        };
        #[cfg(unix)]
        {
            // SIGINT lets find-junk/find-sni keep the best candidate so far and
            // lets socks/register clean up, while still ending a plain scan.
            let pid = child.id() as libc::pid_t;
            unsafe {
                libc::kill(pid, libc::SIGINT);
            }
        }
        #[cfg(not(unix))]
        {
            let mut child = child;
            let _ = child.kill();
        }
    }
}

/// A running `warpscout` child process with line-buffered stdout/stderr.
pub struct ProcessSession {
    handle: ProcessHandle,
    rx: Receiver<ProcessEvent>,
    pub exited: bool,
    pub exit_code: Option<i32>,
}

impl ProcessSession {
    pub fn spawn(core_path: &Path, args: &[String]) -> Result<Self, String> {
        if core_path.as_os_str().is_empty() {
            return Err("warpscout binary is not configured; open Settings".to_string());
        }
        if !core_path.is_file() {
            return Err(format!(
                "warpscout binary not found at {}\nSet the correct path in Settings.",
                core_path.display()
            ));
        }
        if let Some(account) = arg_value(args, "-account") {
            ensure_account_parent(account)?;
        }

        let mut cmd = base_command(core_path, args);
        cmd.stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());

        let mut child = cmd
            .spawn()
            .map_err(|e| format!("failed to start {}: {}", core_path.display(), e))?;

        let stdout = child.stdout.take();
        let stderr = child.stderr.take();
        let child = Arc::new(Mutex::new(child));
        let (tx, rx) = mpsc::channel();

        let out_reader = stdout.map(|s| spawn_reader(s, tx.clone(), true));
        let err_reader = stderr.map(|s| spawn_reader(s, tx.clone(), false));

        let waiter_child = child.clone();
        let waiter_tx = tx;
        thread::spawn(move || {
            // Joining the readers first guarantees every output line reaches the
            // UI before the Exited event does.
            if let Some(h) = out_reader {
                let _ = h.join();
            }
            if let Some(h) = err_reader {
                let _ = h.join();
            }
            let code = {
                let mut guard = match waiter_child.lock() {
                    Ok(g) => g,
                    Err(p) => p.into_inner(),
                };
                match guard.wait() {
                    Ok(status) => status.code(),
                    Err(_) => None,
                }
            };
            let _ = waiter_tx.send(ProcessEvent::Exited(code));
        });

        Ok(Self {
            handle: ProcessHandle { child },
            rx,
            exited: false,
            exit_code: None,
        })
    }

    pub fn drain(&mut self) -> Vec<ProcessEvent> {
        let mut events = Vec::new();
        loop {
            match self.rx.try_recv() {
                Ok(ProcessEvent::Exited(code)) => {
                    self.exited = true;
                    self.exit_code = code;
                    events.push(ProcessEvent::Exited(code));
                }
                Ok(ev) => events.push(ev),
                Err(TryRecvError::Empty) => break,
                Err(TryRecvError::Disconnected) => {
                    self.exited = true;
                    break;
                }
            }
        }
        events
    }

    pub fn stop(&self) {
        self.handle.kill();
    }
}

impl Drop for ProcessSession {
    fn drop(&mut self) {
        if !self.exited {
            self.handle.kill();
        }
    }
}

fn arg_value<'a>(args: &'a [String], flag: &str) -> Option<&'a str> {
    args.windows(2)
        .find(|pair| pair[0] == flag)
        .map(|pair| pair[1].as_str())
}

/// The core does not create the account file's parent directory itself, so do
/// it before launching any command that takes `-account`.
pub fn ensure_account_parent(account_path: &str) -> Result<(), String> {
    let path = Path::new(account_path);
    let Some(parent) = path.parent() else {
        return Ok(());
    };
    if parent.as_os_str().is_empty() || parent.is_dir() {
        return Ok(());
    }
    fs::create_dir_all(parent).map_err(|e| {
        format!(
            "failed to create account directory {}: {}",
            parent.display(),
            e
        )
    })
}

fn base_command(core_path: &Path, args: &[String]) -> Command {
    let mut cmd = Command::new(core_path);
    cmd.args(args);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        // CREATE_NO_WINDOW: avoid flashing a console window when spawning the
        // console-subsystem core from the GUI app.
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
    cmd
}

fn spawn_reader<R: Read + Send + 'static>(
    reader: R,
    tx: mpsc::Sender<ProcessEvent>,
    is_stdout: bool,
) -> thread::JoinHandle<()> {
    thread::spawn(move || {
        let mut reader = BufReader::new(reader);
        let mut buf = Vec::new();
        loop {
            buf.clear();
            match reader.read_until(b'\n', &mut buf) {
                Ok(0) => break,
                Ok(_) => {
                    while matches!(buf.last(), Some(b'\n' | b'\r')) {
                        buf.pop();
                    }
                    let line = String::from_utf8_lossy(&buf).into_owned();
                    let ev = if is_stdout {
                        ProcessEvent::Stdout(line)
                    } else {
                        ProcessEvent::Stderr(line)
                    };
                    if tx.send(ev).is_err() {
                        break;
                    }
                }
                Err(_) => break,
            }
        }
    })
}

pub fn embedded_core_available() -> bool {
    env!("WARPSCOUT_EMBEDDED_CORE") == "1"
}

fn extract_embedded_to(dir: &Path, file_name: &str) -> Result<PathBuf, String> {
    fs::create_dir_all(dir).map_err(|e| format!("failed to create {}: {}", dir.display(), e))?;
    let path = dir.join(file_name);
    if !path.is_file() {
        let tmp = dir.join(format!("{}.tmp-{}", file_name, std::process::id()));
        fs::write(&tmp, EMBEDDED_CORE)
            .map_err(|e| format!("failed to write {}: {}", tmp.display(), e))?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mut perms = fs::metadata(&tmp)
                .map_err(|e| format!("failed to stat {}: {}", tmp.display(), e))?
                .permissions();
            perms.set_mode(0o755);
            fs::set_permissions(&tmp, perms)
                .map_err(|e| format!("failed to chmod {}: {}", tmp.display(), e))?;
        }
        if let Err(err) = fs::rename(&tmp, &path) {
            let _ = fs::remove_file(&tmp);
            if !path.is_file() {
                return Err(format!("failed to install embedded core: {}", err));
            }
        }
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let perms = fs::Permissions::from_mode(0o755);
        let _ = fs::set_permissions(&path, perms);
    }
    Ok(path)
}

/// Extract the included core to a per-version cache path and return it.
pub fn extract_embedded_core() -> Result<PathBuf, String> {
    if !embedded_core_available() {
        return Err("no embedded core in this build".to_string());
    }
    let hash = env!("WARPSCOUT_CORE_HASH");
    let file_name = if cfg!(windows) {
        format!("warpscout-{}.exe", hash)
    } else {
        format!("warpscout-{}", hash)
    };

    let mut dirs = Vec::new();
    if let Some(proj) = directories::ProjectDirs::from("", "", "warpscout-gui") {
        dirs.push(proj.cache_dir().join("core"));
    }
    dirs.push(env::temp_dir().join("warpscout-gui-core"));

    let mut last_err = None;
    for dir in dirs {
        match extract_embedded_to(&dir, &file_name) {
            Ok(path) => return Ok(path),
            Err(err) => last_err = Some(err),
        }
    }
    Err(last_err.unwrap_or_else(|| "could not extract embedded core".to_string()))
}

/// Resolve the core binary: explicit override, then embedded core, then
/// auto-detected external binary.
pub fn resolve_core(override_path: &str) -> Result<PathBuf, String> {
    let override_path = override_path.trim();
    if !override_path.is_empty() {
        let path = PathBuf::from(override_path);
        if path.is_file() {
            return Ok(path);
        }
    }
    if embedded_core_available() {
        if let Ok(path) = extract_embedded_core() {
            return Ok(path);
        }
    }
    if let Some(found) = detect_core() {
        return Ok(found);
    }
    if !override_path.is_empty() {
        return Err(format!(
            "core binary not found at {} and no embedded core is available",
            override_path
        ));
    }
    Err("no embedded core and no warpscout binary found; set the path in Settings".to_string())
}

/// Look for the core binary next to the GUI, in the repo root during
/// development, on PATH, or via WARPSCOUT_BIN.
pub fn detect_core() -> Option<PathBuf> {
    let exe_name = if cfg!(windows) {
        "warpscout.exe"
    } else {
        "warpscout"
    };

    if let Some(p) = env::var_os("WARPSCOUT_BIN") {
        let p = PathBuf::from(p);
        if p.is_file() {
            return Some(p);
        }
    }

    if let Ok(exe) = env::current_exe() {
        if let Some(dir) = exe.parent() {
            let candidate = dir.join(exe_name);
            if candidate.is_file() {
                return Some(candidate);
            }
            // cargo run from gui/target/debug: check the repository root and
            // the gui directory a few levels up.
            for ancestor in dir.ancestors().skip(1).take(5) {
                let candidate = ancestor.join(exe_name);
                if candidate.is_file() {
                    return Some(candidate);
                }
                let candidate = ancestor.join("warpscout").join(exe_name);
                if candidate.is_file() {
                    return Some(candidate);
                }
            }
        }
    }

    let path = env::var_os("PATH")?;
    for dir in env::split_paths(&path) {
        let candidate = dir.join(exe_name);
        if candidate.is_file() {
            return Some(candidate);
        }
    }
    None
}

pub fn run_version(core_path: &Path) -> Result<String, String> {
    if !core_path.is_file() {
        return Err(format!("not found: {}", core_path.display()));
    }
    let output = base_command(core_path, &["version".to_string()])
        .output()
        .map_err(|e| format!("failed to run {}: {}", core_path.display(), e))?;
    if !output.status.success() {
        return Err(format!(
            "version failed: {}",
            String::from_utf8_lossy(&output.stderr).trim()
        ));
    }
    Ok(String::from_utf8_lossy(&output.stdout).trim().to_string())
}

// ---------------------------------------------------------------------------
// -stream-json / -json schema (warpscout-v1)
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Endpoint {
    pub endpoint: String,
    pub ip: String,
    pub port: u16,
    pub seen_as: Option<String>,
    pub node: Option<String>,
    pub node_city: Option<String>,
    pub node_country: Option<String>,
    pub ping_ms: Option<f64>,
    pub tun_ping_ms: Option<f64>,
    pub loss_pct: Option<f64>,
    pub speed_mbps: Option<f64>,
    #[serde(default)]
    pub measured: bool,
    #[serde(default)]
    pub torn: bool,
}

impl Endpoint {
    pub fn node_label(&self) -> String {
        self.node.clone().unwrap_or_else(|| "-".to_string())
    }

    pub fn seen_as_label(&self) -> String {
        self.seen_as.clone().unwrap_or_else(|| "-".to_string())
    }

    pub fn location_label(&self) -> String {
        match (&self.node_city, &self.node_country) {
            (Some(city), Some(country)) => format!("{}, {}", city, country),
            (Some(city), None) => city.clone(),
            (None, Some(country)) => country.clone(),
            (None, None) => "-".to_string(),
        }
    }

    pub fn ping_label(&self) -> String {
        fmt_ms(self.ping_ms)
    }

    pub fn tun_ping_label(&self) -> String {
        fmt_ms(self.tun_ping_ms)
    }

    pub fn loss_label(&self) -> String {
        match self.loss_pct {
            Some(v) => format!("{:.1}%", v),
            None => "-".to_string(),
        }
    }

    pub fn speed_label(&self) -> String {
        match self.speed_mbps {
            Some(v) if v > 0.0 => format!("{:.1} Mbps", v),
            _ => "-".to_string(),
        }
    }
}

fn fmt_ms(value: Option<f64>) -> String {
    match value {
        Some(v) if v > 0.0 => {
            if v < 1.0 {
                format!("{:.2} ms", v)
            } else {
                format!("{:.0} ms", v)
            }
        }
        _ => "-".to_string(),
    }
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct ScanResult {
    #[serde(default)]
    pub proto: String,
    #[serde(default)]
    pub total: u32,
    #[serde(default)]
    pub working_count: u32,
    #[serde(default)]
    pub best: Option<String>,
    #[serde(default)]
    pub picks: Vec<Endpoint>,
    #[serde(default)]
    pub working: Vec<Endpoint>,
    #[serde(default)]
    pub torn: Vec<Endpoint>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(tag = "event", rename_all = "lowercase")]
pub enum ScanEvent {
    Progress {
        phase: String,
        done: u32,
        total: u32,
    },
    Endpoint {
        endpoint: Endpoint,
    },
    Error {
        error: String,
    },
    Done {
        result: ScanResult,
    },
}

pub fn parse_scan_event(line: &str) -> Option<ScanEvent> {
    let trimmed = line.trim();
    if !trimmed.starts_with('{') {
        return None;
    }
    serde_json::from_str(trimmed).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_progress_and_endpoint_events() {
        let progress = r#"{"event":"progress","phase":"tunnels","done":3,"total":10}"#;
        match parse_scan_event(progress) {
            Some(ScanEvent::Progress { phase, done, total }) => {
                assert_eq!(phase, "tunnels");
                assert_eq!(done, 3);
                assert_eq!(total, 10);
            }
            _ => panic!("progress event did not parse"),
        }

        let endpoint = r#"{"event":"endpoint","endpoint":{"endpoint":"188.114.98.58:2408","ip":"188.114.98.58","port":2408,"seen_as":"DE","node":"FRA","node_city":"Frankfurt","node_country":"DE","ping_ms":12.5,"tun_ping_ms":25.0,"loss_pct":0.0,"speed_mbps":null,"measured":true,"torn":false}}"#;
        match parse_scan_event(endpoint) {
            Some(ScanEvent::Endpoint { endpoint }) => {
                assert_eq!(endpoint.endpoint, "188.114.98.58:2408");
                assert_eq!(endpoint.port, 2408);
                assert_eq!(endpoint.node_label(), "FRA");
                assert_eq!(endpoint.location_label(), "Frankfurt, DE");
                assert_eq!(endpoint.speed_label(), "-");
            }
            _ => panic!("endpoint event did not parse"),
        }
    }

    #[test]
    fn account_parent_directory_is_created() {
        let base =
            env::temp_dir().join(format!("warpscout-gui-account-test-{}", std::process::id()));
        let _ = fs::remove_dir_all(&base);
        let account = base.join("nested").join("warpscout-account.json");
        let account_str = account.to_string_lossy().to_string();
        let args = vec![
            "register".to_string(),
            "-account".to_string(),
            account_str.clone(),
        ];
        assert_eq!(arg_value(&args, "-account"), Some(account_str.as_str()));
        ensure_account_parent(arg_value(&args, "-account").unwrap())
            .expect("create account parent directory");
        assert!(account.parent().unwrap().is_dir());
        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn embedded_core_extracts_and_reports_version() {
        if !embedded_core_available() {
            return;
        }
        let path = extract_embedded_core().expect("extract embedded core");
        assert!(path.is_file());
        let version = run_version(&path).expect("run embedded core version");
        assert!(!version.trim().is_empty());
    }

    #[test]
    fn parses_done_result() {
        let done = r#"{"event":"done","result":{"$schema":"https://example.invalid/schema.json","version":1,"proto":"awg","total":20,"working_count":1,"best":"188.114.98.58:2408","picks":[],"working":[{"endpoint":"188.114.98.58:2408","ip":"188.114.98.58","port":2408,"seen_as":null,"node":null,"node_city":null,"node_country":null,"ping_ms":null,"tun_ping_ms":null,"loss_pct":null,"speed_mbps":null,"measured":false,"torn":false}],"torn":[]}}"#;
        match parse_scan_event(done) {
            Some(ScanEvent::Done { result }) => {
                assert_eq!(result.proto, "awg");
                assert_eq!(result.total, 20);
                assert_eq!(result.working.len(), 1);
                assert_eq!(result.best.as_deref(), Some("188.114.98.58:2408"));
            }
            _ => panic!("done event did not parse"),
        }
    }
}
