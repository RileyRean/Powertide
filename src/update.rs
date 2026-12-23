//! Looks for a newer Powertide in its signed source, as RogControl does with its releases. It needs no password: apt checks the
//! signature in a private folder and nothing is installed here. Installing is done by `packaging/update`.
use crate::{device, history};
use serde::{Deserialize, Serialize};
use std::{fs, io, path::PathBuf, process::Command};

pub const CURRENT: &str = env!("CARGO_PKG_VERSION");
const SOURCE: &str = "/usr/share/powertide/powertide.sources";
const HOUR: u64 = 3600;

#[derive(Default, Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Found {
    /// When the source last answered, and when it was last asked, in seconds since 1970.
    pub checked: u64,
    pub tried: u64,
    /// The newest version there, which may be the installed one.
    pub version: String,
    /// What is new in it, one line each.
    pub news: Vec<String>,
    pub problem: String,
}

impl Found {
    pub fn newer(&self) -> Option<&str> { newer(&self.version, CURRENT).then_some(self.version.as_str()) }

    /// Whether an automatic check is due. After a failure the next try waits an hour.
    pub fn due(&self, every: &str, now: u64) -> bool {
        let Some(gap) = interval(every) else { return false };
        // A clock that was set back must not stop the checks.
        let since = |t: u64| if t > now { u64::MAX } else { now - t };
        since(self.checked) >= gap && since(self.tried) >= HOUR
    }
}

/// The seconds in "3 days", in the units RogControl has. "off" and anything unreadable mean: only when asked.
pub fn interval(every: &str) -> Option<u64> {
    let (n, unit) = every.split_once(' ')?;
    let hours = match unit { "hours" => 1, "days" => 24, "weeks" => 7 * 24, "months" => 30 * 24, _ => return None };
    Some(n.parse::<u64>().ok()?.clamp(1, 999) * hours * HOUR)
}

/// Compares plain versions such as 0.10.0. Anything else is never newer.
pub fn newer(a: &str, b: &str) -> bool {
    let parts = |v: &str| v.split('.').map(|n| n.parse::<u32>().ok()).collect::<Option<Vec<u32>>>();
    matches!((parts(a), parts(b)), (Some(a), Some(b)) if a > b)
}

/// The newest version and its news from what `apt-cache show` prints.
pub fn parse_show(text: &str) -> (String, Vec<String>) {
    let mut best = (String::new(), vec![]);
    for entry in text.split("\n\n") {
        let field = |name: &str| entry.lines().find_map(|l| l.strip_prefix(name)).unwrap_or_default().trim();
        let version = field("Version:");
        if newer(version, if best.0.is_empty() { "0" } else { &best.0 }) {
            best = (version.into(), field("News:").split(" | ").filter(|s| !s.is_empty()).map(Into::into).collect());
        }
    }
    best
}

/// Why apt refused, in plain words.
pub fn explain(text: &str) -> &'static str {
    let t = text.to_lowercase();
    if ["not signed", "signature", "no_pubkey", "badsig", "hash sum", "clearsigned", "unexpected size", "openpgp"].iter().any(|w| t.contains(w)) {
        "The update was refused, because its signature or checksum is not right. Nothing was changed."
    } else if t.contains("404") || t.contains("release file") {
        "There is no update source yet."
    } else {
        "The update source could not be reached. Check your internet connection."
    }
}

fn path() -> PathBuf { history::folder().join("update.json") }

pub fn load() -> Found {
    let file = if std::env::var_os("POWERTIDE_ROOT").is_some() { device::root().join("update.json") } else { path() };
    fs::read_to_string(file).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default()
}

/// Why the last install did not work, as `packaging/update` left it, or empty.
pub fn install_problem() -> String { device::read(&device::root().join("var/lib/powertide/update-problem")).unwrap_or_default() }

/// Whether updates are installed without asking. Only an administrator can change it.
pub fn automatic() -> bool {
    device::root().join("etc/systemd/system/timers.target.wants/powertide-update.timer").symlink_metadata().is_ok()
}

/// Whether this package came with an update source. Without one there is nothing to ask.
pub fn ready() -> bool { std::env::var_os("POWERTIDE_ROOT").is_some() || std::path::Path::new(SOURCE).exists() }

pub fn check(now: u64) -> io::Result<Found> {
    let mut found = Found { tried: now, problem: String::new(), ..load() };
    if std::env::var_os("POWERTIDE_ROOT").is_some() {
        return Ok(found);
    }
    history::make_folder()?;
    let dir = history::folder().join("apt");
    for d in ["lists/partial", "cache/archives/partial"] {
        fs::create_dir_all(dir.join(d))?;
    }
    let options = [
        format!("Dir::Etc::SourceList={SOURCE}"), "Dir::Etc::SourceParts=/dev/null".into(),
        format!("Dir::State::Lists={}", dir.join("lists").display()), format!("Dir::Cache={}", dir.join("cache").display()),
        "APT::Update::Error-Mode=any".into(), "Acquire::http::Timeout=20".into(), "Acquire::https::Timeout=20".into(),
    ];
    let apt = |cmd: &str, args: &[&str]| {
        Command::new(cmd).args(options.iter().flat_map(|o| ["-o", o])).args(args).env("LC_ALL", "C").output()
    };
    let answer = apt("apt-get", &["-q", "update"])?;
    if answer.status.success() {
        let shown = apt("apt-cache", &["show", "powertide"])?;
        (found.version, found.news) = parse_show(&String::from_utf8_lossy(&shown.stdout));
        found.checked = now;
    } else {
        found.problem = explain(&String::from_utf8_lossy(&answer.stderr)).into();
    }
    let tmp = path().with_extension("tmp");
    fs::write(&tmp, serde_json::to_string(&found)?)?;
    fs::rename(tmp, path())?;
    Ok(found)
}
