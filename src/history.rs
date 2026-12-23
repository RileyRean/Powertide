//! A small usage history on this computer only: one short line a minute, kept for 14 days.
use crate::{apps, device, rules};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap};
use std::fs;
use std::io::Write;
use std::os::unix::fs::DirBuilderExt;
use std::path::{Path, PathBuf};

const KEEP_DAYS: u64 = 14;
/// A longer pause between two readings means the computer slept or was off.
const GAP: u64 = 300;

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Sample {
    /// Seconds since 1970, and how long this reading stands for (0 after a pause).
    pub t: u64,
    pub secs: u64,
    pub ac: bool,
    pub pct: Option<u8>,
    /// Measured by the battery, so only known while it is in use.
    pub watts: Option<f64>,
    pub cpu: f64,
    pub bright: Option<u8>,
    /// Processor seconds per app since the last reading.
    #[serde(default)]
    pub apps: BTreeMap<String, f64>,
    pub would: rules::Decision,
}

#[derive(Default, Serialize, Deserialize)]
pub struct Last {
    pub t: u64,
    pub ac: bool,
    total: u64,
    idle: u64,
    /// "pid:start" to processor ticks. The start time keeps reused process numbers apart.
    ticks: HashMap<String, u64>,
}

impl Last {
    /// Enough to notice the charger, without any usage data.
    pub fn bare(t: u64, ac: bool) -> Last { Last { t, ac, ..Default::default() } }
}

pub fn folder() -> PathBuf {
    let base = std::env::var_os("XDG_STATE_HOME").map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(std::env::var_os("HOME").unwrap_or_default()).join(".local/state"));
    base.join("powertide")
}

pub fn read_last() -> Option<Last> {
    serde_json::from_str(&fs::read_to_string(folder().join("last.json")).ok()?).ok()
}

/// Processor use since the last reading, in total (percent) and per app (seconds).
pub fn usage(last: Option<&Last>, now: u64, ac: bool) -> (Last, f64, BTreeMap<String, f64>) {
    // Without earlier numbers a process would count with its whole life so far.
    let last = last.filter(|l| !l.ticks.is_empty());
    let (total, idle) = crate::scan::cpu_counters().unwrap_or_default();
    let mut new = Last { t: now, ac, total, idle, ticks: HashMap::new() };
    let mut per_app = BTreeMap::new();
    for e in fs::read_dir(device::root().join("proc")).into_iter().flatten().flatten() {
        if !e.file_name().to_string_lossy().bytes().all(|b| b.is_ascii_digit()) {
            continue;
        }
        let Some(stat) = device::read(&e.path().join("stat")) else { continue };
        let Some((ticks, start)) = crate::scan::ticks_and_start(&stat) else { continue };
        let key = format!("{}:{start}", e.file_name().to_string_lossy());
        if let Some(last) = last {
            let used = ticks.saturating_sub(last.ticks.get(&key).copied().unwrap_or(0));
            if used > 0 {
                let group = apps::group(&device::read(&e.path().join("cgroup")).unwrap_or_default());
                *per_app.entry(group).or_insert(0.0) += used as f64 / 100.0;
            }
        }
        new.ticks.insert(key, ticks);
    }
    let cpu = match last {
        Some(l) if total > l.total => 100.0 - 100.0 * idle.saturating_sub(l.idle) as f64 / (total - l.total) as f64,
        _ => 0.0,
    };
    (new, cpu.clamp(0.0, 100.0), per_app)
}

/// App names are private, so other accounts on this computer can't open the folder.
pub fn make_folder() -> std::io::Result<()> { fs::DirBuilder::new().recursive(true).mode(0o700).create(folder()) }

pub fn write(sample: Option<&Sample>, last: &Last) -> std::io::Result<()> {
    let dir = folder();
    make_folder()?;
    let tmp = dir.join("last.tmp");
    fs::write(&tmp, serde_json::to_string(last)?)?;
    fs::rename(tmp, dir.join("last.json"))?;
    let Some(sample) = sample else { return Ok(()) };
    let day = sample.t / 86400;
    let file = dir.join(format!("day-{day}.jsonl"));
    if !file.exists() {
        prune(&dir, day.saturating_sub(KEEP_DAYS));
    }
    let mut f = fs::OpenOptions::new().create(true).append(true).open(file)?;
    writeln!(f, "{}", serde_json::to_string(sample)?)
}

fn days(dir: &Path) -> Vec<(u64, PathBuf)> {
    let mut v: Vec<(u64, PathBuf)> = fs::read_dir(dir).into_iter().flatten().flatten().filter_map(|e| {
        let day = e.file_name().to_str()?.strip_prefix("day-")?.strip_suffix(".jsonl")?.parse().ok()?;
        Some((day, e.path()))
    }).collect();
    v.sort();
    v
}

/// Removes only files this program wrote: `day-<number>.jsonl` older than `before`.
fn prune(dir: &Path, before: u64) {
    for (_, path) in days(dir).into_iter().filter(|(d, _)| *d < before) {
        fs::remove_file(path).ok();
    }
}

pub fn clear() {
    prune(&folder(), u64::MAX);
}

pub fn load(since: u64) -> Vec<Sample> {
    days(&folder()).into_iter().filter(|(d, _)| *d >= since / 86400)
        .filter_map(|(_, p)| fs::read_to_string(p).ok())
        .flat_map(|t| t.lines().filter_map(|l| serde_json::from_str::<Sample>(l).ok()).collect::<Vec<_>>())
        .filter(|s| s.t >= since).collect()
}

pub fn interval(last: Option<&Last>, now: u64) -> u64 {
    last.map(|l| now.saturating_sub(l.t)).filter(|s| *s <= GAP).unwrap_or(0)
}

#[derive(Default, Debug, Serialize)]
pub struct Side {
    pub hours: f64,
    pub watts: Option<f64>,
    pub cpu: Option<f64>,
    pub bright: Option<f64>,
    pub apps: Vec<Share>,
}

#[derive(Default, Debug, Serialize)]
pub struct Share { pub name: String, pub icon: String, pub percent: f64 }

#[derive(Default, Debug, Serialize)]
pub struct Slot { pub t: u64, pub pct: Option<u8>, pub ac: bool }

#[derive(Default, Debug, Serialize)]
pub struct Event { pub t: u64, pub ac: bool, pub plug: bool, pub would: rules::Decision }

#[derive(Default, Debug, Serialize)]
pub struct Report {
    pub battery: Side,
    pub plugged: Side,
    /// The last 24 hours in half-hour steps, oldest first.
    pub day: Vec<Slot>,
    pub events: Vec<Event>,
    /// How long a full charge lasts at the average measured use.
    pub full_hours: Option<f64>,
}

/// Time-weighted average of the readings that have the value.
fn average(samples: &[&Sample], value: impl Fn(&Sample) -> Option<f64>) -> Option<f64> {
    let (sum, secs) = samples.iter().filter_map(|s| Some((value(s)? * s.secs as f64, s.secs as f64)))
        .fold((0.0, 0.0), |a, b| (a.0 + b.0, a.1 + b.1));
    (secs > 0.0).then(|| sum / secs)
}

fn side(samples: &[&Sample], known: &[apps::App]) -> Side {
    let mut per_app: BTreeMap<&str, f64> = BTreeMap::new();
    for s in samples {
        for (id, secs) in &s.apps {
            *per_app.entry(id).or_insert(0.0) += secs;
        }
    }
    let total: f64 = per_app.values().sum();
    let mut shares: Vec<Share> = per_app.into_iter().map(|(id, secs)| {
        let percent = 100.0 * secs / total.max(0.001);
        match (id, known.iter().find(|a| a.id.eq_ignore_ascii_case(id))) {
            (_, Some(a)) => Share { name: a.name.clone(), icon: a.icon.clone(), percent },
            ("desktop", _) => Share { name: "Plasma desktop".into(), icon: "plasma".into(), percent },
            ("system", _) => Share { name: "System and background".into(), icon: "system-run".into(), percent },
            (id, _) => Share { name: id.into(), icon: "application-x-executable".into(), percent },
        }
    }).collect();
    shares.sort_by(|a, b| b.percent.total_cmp(&a.percent));
    shares.truncate(5);
    Side {
        hours: samples.iter().map(|s| s.secs).sum::<u64>() as f64 / 3600.0,
        watts: average(samples, |s| s.watts),
        cpu: average(samples, |s| Some(s.cpu)),
        bright: average(samples, |s| s.bright.map(f64::from)),
        apps: shares,
    }
}

pub fn report(samples: &[Sample], now: u64, full_wh: Option<f64>, known: &[apps::App]) -> Report {
    let on = |ac: bool| samples.iter().filter(|s| s.ac == ac).collect::<Vec<_>>();
    let mut r = Report { battery: side(&on(false), known), plugged: side(&on(true), known), ..Default::default() };
    // Ten minutes of battery use is the least that says something about a full charge.
    if let (Some(wh), Some(w), true) = (full_wh, r.battery.watts, r.battery.hours >= 1.0 / 6.0) {
        r.full_hours = Some(wh / w);
    }
    const STEP: u64 = 1800;
    let first = now / STEP * STEP - 47 * STEP;
    for i in 0..48 {
        let t = first + i * STEP;
        let last = samples.iter().rev().find(|s| s.t >= t && s.t < t + STEP);
        r.day.push(Slot { t, pct: last.and_then(|s| s.pct), ac: last.is_some_and(|s| s.ac) });
    }
    let mut before: Option<&Sample> = None;
    for s in samples.iter().filter(|s| s.t + 86400 >= now) {
        if let Some(b) = before {
            let plug = b.ac != s.ac;
            if plug || !b.would.same_settings(&s.would) {
                r.events.push(Event { t: s.t, ac: s.ac, plug, would: s.would.clone() });
            }
        }
        before = Some(s);
    }
    r.events.reverse();
    r.events.truncate(6);
    r
}
