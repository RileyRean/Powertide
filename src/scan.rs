//! What is running now. Reads /proc only.
use crate::device::{read, root};
use std::collections::HashMap;
use std::fs;
use std::time::Instant;

const HEAVY: &[&str] = &["blender", "handbrake", "ghb", "HandBrakeCLI", "ffmpeg", "kdenlive_render", "melt", "resolve", "obs",
    "cinebench", "y-cruncher", "prime95", "stress-ng", "cc1plus", "rustc"];
const INSTALLERS: &[&str] = &["apt", "apt-get", "dpkg", "unattended-upgrade", "unattended-upgrades", "packagekitd", "snap", "snapd", "flatpak", "pkcon"];

#[derive(Default)]
pub struct Scanner {
    ticks: HashMap<u32, (u64, Instant)>,
    cpu: Option<(u64, u64)>,
    smoothed: Option<f64>,
}

#[derive(Default)]
pub struct Running {
    pub processes: Vec<String>,
    pub apps: Vec<String>,
    pub game: Option<String>,
    pub heavy: Option<String>,
    pub installer: Option<String>,
}

/// The program name of one command line. Windows games under Proton keep their .exe path with backslashes.
/// A script counts under its own name, not as "python3" or "bash".
pub fn program(cmdline: &str) -> String {
    let base = |s: &str| s.rsplit(['/', '\\']).next().unwrap_or("").to_string();
    let mut args = cmdline.split('\0');
    let first = base(args.next().unwrap_or(""));
    if first.starts_with("python3") || ["sh", "bash", "perl"].contains(&first.as_str()) {
        if let Some(script) = args.next().filter(|a| a.starts_with('/')) {
            return base(script);
        }
    }
    first
}

/// A game is a program started from a Steam library. Proton, Wine helpers and Steam itself do not count.
pub fn is_game(cmdline: &str) -> bool {
    let first = cmdline.split('\0').next().unwrap_or("").replace('\\', "/").to_lowercase();
    let Some(i) = first.find("/steamapps/common/") else { return false };
    let rest = &first[i + "/steamapps/common/".len()..];
    !["proton", "steamlinuxruntime", "steamworks"].iter().any(|t| rest.starts_with(t))
}

impl Scanner {
    pub fn scan(&mut self) -> Running {
        let mut r = Running::default();
        let mut seen = HashMap::new();
        for e in fs::read_dir(root().join("proc")).into_iter().flatten().flatten() {
            let Some(pid) = e.file_name().to_str().and_then(|s| s.parse::<u32>().ok()) else { continue };
            let cmd = fs::read(e.path().join("cmdline")).map(|b| String::from_utf8_lossy(&b).into_owned()).unwrap_or_default();
            let name = program(&cmd);
            if name.is_empty() {
                continue;
            }
            if is_game(&cmd) {
                r.game.get_or_insert(name.clone());
            }
            if HEAVY.iter().any(|h| h.eq_ignore_ascii_case(&name)) {
                r.heavy.get_or_insert(name.clone());
            }
            if INSTALLERS.contains(&name.as_str()) {
                // Installer services stay loaded after they finish: count one only while it uses 5% of a core.
                if let Some(t) = read(&e.path().join("stat")).and_then(|s| cpu_ticks(&s)) {
                    let now = Instant::now();
                    if let Some((old, at)) = self.ticks.get(&pid) {
                        let secs = now.duration_since(*at).as_secs_f64();
                        if secs > 0.5 && t.saturating_sub(*old) as f64 / 100.0 / secs >= 0.05 {
                            r.installer.get_or_insert(name.clone());
                        }
                    }
                    seen.insert(pid, (t, now));
                }
            }
            r.processes.push(name);
            if let Some(id) = read(&e.path().join("cgroup")).and_then(|c| crate::apps::app_id(&c)) {
                if !r.apps.contains(&id) {
                    r.apps.push(id);
                }
            }
        }
        self.ticks = seen;
        r
    }

    /// Whole-machine CPU load in percent, smoothed over about half a minute.
    pub fn cpu_load(&mut self) -> f64 {
        let Some((total, idle)) = cpu_counters() else { return 0.0 };
        if let Some((t0, i0)) = self.cpu.replace((total, idle)) {
            let dt = total.saturating_sub(t0);
            if dt > 0 {
                let load = 100.0 * (dt - idle.saturating_sub(i0).min(dt)) as f64 / dt as f64;
                self.smoothed = Some(self.smoothed.map_or(load, |s| s * 0.7 + load * 0.3));
            }
        }
        self.smoothed.unwrap_or(0.0)
    }
}

/// Total and idle processor time since start-up.
pub fn cpu_counters() -> Option<(u64, u64)> {
    let text = read(&root().join("proc/stat"))?;
    let v: Vec<u64> = text.lines().next()?.split_whitespace().skip(1).take(8).filter_map(|x| x.parse().ok()).collect();
    (v.len() >= 5).then(|| (v.iter().sum(), v[3] + v[4]))
}

/// Processor ticks used and the start time of a process.
pub fn ticks_and_start(stat: &str) -> Option<(u64, u64)> {
    let start = stat[stat.rfind(')')? + 1..].split_whitespace().nth(19)?.parse().ok()?;
    Some((cpu_ticks(stat)?, start))
}

/// utime + stime from /proc/<pid>/stat. The name field may contain spaces, so count from the last ')'.
pub fn cpu_ticks(stat: &str) -> Option<u64> {
    let mut f = stat[stat.rfind(')')? + 1..].split_whitespace().skip(11);
    Some(f.next()?.parse::<u64>().ok()? + f.next()?.parse::<u64>().ok()?)
}
