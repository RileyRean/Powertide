//! Read-only assessment of the machine. Nothing in this file writes anything.
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

/// POWERTIDE_ROOT points at a fake file tree, for tests and example screenshots.
pub fn root() -> PathBuf {
    std::env::var_os("POWERTIDE_ROOT").map(PathBuf::from).unwrap_or_else(|| PathBuf::from("/"))
}

pub fn read(p: &Path) -> Option<String> {
    fs::read_to_string(p).ok().map(|s| s.trim().to_string())
}

fn entries(p: &Path) -> Vec<PathBuf> {
    let mut v: Vec<PathBuf> = fs::read_dir(p).map(|d| d.flatten().map(|e| e.path()).collect()).unwrap_or_default();
    v.sort();
    v
}

fn number(dir: &Path, name: &str) -> Option<f64> {
    read(&dir.join(name)).and_then(|s| s.parse().ok())
}

#[derive(Default, Clone, Debug, Serialize, Deserialize)]
pub struct Power {
    pub has_battery: bool,
    pub on_ac: bool,
    pub percent: Option<u8>,
    pub discharging: bool,
    pub watts: Option<f64>,
}

pub fn power() -> Power {
    let mut p = Power::default();
    let (mut mains, mut usb) = (None, None);
    for d in entries(&root().join("sys/class/power_supply")) {
        let kind = read(&d.join("type")).unwrap_or_default();
        // Mice, headsets and other peripherals report "Device" scope; they are not the laptop battery.
        if read(&d.join("scope")).as_deref() == Some("Device") {
            continue;
        }
        if kind == "Battery" {
            p.has_battery = true;
            p.percent = number(&d, "capacity").map(|v| v.clamp(0.0, 100.0) as u8);
            p.discharging = read(&d.join("status")).as_deref() == Some("Discharging");
            let micro = number(&d, "power_now").or_else(|| {
                Some(number(&d, "current_now")?.abs() * number(&d, "voltage_now")? / 1e6)
            });
            p.watts = micro.map(|w| w.abs() / 1e6).filter(|w| *w > 0.0);
        } else if kind == "Mains" || kind.starts_with("USB") {
            if let Some(on) = number(&d, "online") {
                let slot = if kind == "Mains" { &mut mains } else { &mut usb };
                *slot = Some(slot.unwrap_or(false) || on > 0.0);
            }
        }
    }
    // USB-C port entries only count when the machine reports no mains supply of its own.
    p.on_ac = mains.or(usb).unwrap_or(!p.discharging);
    p
}

#[derive(Default, Clone, Debug, Serialize, Deserialize)]
pub struct Screen {
    pub name: String,
    pub current_hz: u32,
    pub rates: Vec<u32>,
}

/// The rate to use on battery: 60 Hz on fast screens, otherwise the lowest rate that still looks smooth.
pub fn saver_rate(rates: &[u32]) -> u32 {
    let max = rates.iter().copied().max().unwrap_or(0);
    if max > 60 && rates.contains(&60) {
        return 60;
    }
    rates.iter().copied().filter(|r| *r >= 48).min().unwrap_or(max)
}

/// Current brightness of the built-in screen in percent.
pub fn brightness_now() -> Option<u8> {
    entries(&root().join("sys/class/backlight")).iter()
        .find_map(|d| Some((100.0 * number(d, "brightness")? / number(d, "max_brightness").filter(|m| *m > 0.0)?).round() as u8))
}

fn battery_folder() -> Option<PathBuf> {
    entries(&root().join("sys/class/power_supply")).into_iter()
        .find(|d| read(&d.join("type")).as_deref() == Some("Battery") && read(&d.join("scope")).as_deref() != Some("Device"))
}

pub fn full_wh() -> Option<f64> {
    battery_folder().and_then(|b| capacity(&b).0)
}

/// Energy of a full charge in watt-hours, now and when new.
fn capacity(dir: &Path) -> (Option<f64>, Option<f64>) {
    let volts = number(dir, "voltage_min_design").or_else(|| number(dir, "voltage_now")).map(|v| v / 1e6);
    let wh = |energy: &str, charge: &str| number(dir, energy).map(|e| e / 1e6)
        .or_else(|| Some(number(dir, charge)? / 1e6 * volts?)).filter(|w| *w > 0.0);
    (wh("energy_full", "charge_full"), wh("energy_full_design", "charge_full_design"))
}

/// Parses `kscreen-doctor -j`. Only rates at the current resolution are offered.
pub fn parse_screens(json: &str) -> Vec<Screen> {
    let Ok(v) = serde_json::from_str::<serde_json::Value>(json) else { return vec![] };
    let mut out = vec![];
    for o in v["outputs"].as_array().into_iter().flatten() {
        if o["connected"].as_bool() == Some(false) || o["enabled"].as_bool() == Some(false) {
            continue;
        }
        let modes: Vec<&serde_json::Value> = o["modes"].as_array().into_iter().flatten().collect();
        let id = |x: &serde_json::Value| x.as_str().map(str::to_string).unwrap_or_else(|| x.to_string());
        let Some(cur) = modes.iter().find(|m| id(&m["id"]) == id(&o["currentModeId"])) else { continue };
        let hz = |m: &serde_json::Value| m["refreshRate"].as_f64().unwrap_or(0.0).round() as u32;
        let mut rates: Vec<u32> = modes.iter().filter(|m| m["size"] == cur["size"]).map(|m| hz(m)).filter(|h| *h > 0).collect();
        rates.sort_unstable();
        rates.dedup();
        out.push(Screen { name: o["name"].as_str().unwrap_or("screen").to_string(), current_hz: hz(cur), rates });
    }
    out
}

fn output(cmd: &str, args: &[&str]) -> Option<String> {
    let o = Command::new(cmd).args(args).env("LC_ALL", "C").output().ok()?;
    o.status.success().then(|| String::from_utf8_lossy(&o.stdout).into_owned())
}

fn screens() -> Vec<Screen> {
    let fake = root().join("kscreen.json");
    let json = if std::env::var_os("POWERTIDE_ROOT").is_some() { read(&fake) } else { output("kscreen-doctor", &["-j"]) };
    json.map(|j| parse_screens(&j)).unwrap_or_default()
}

const NAMES: [&str; 3] = ["power-saver", "balanced", "performance"];

/// Parses `busctl get-property ... Profiles`: each entry carries `"Profile" s "<name>"`.
pub fn parse_profiles(text: &str) -> Vec<String> {
    NAMES.iter().filter(|p| text.contains(&format!("\"Profile\" s \"{p}\""))).map(|p| p.to_string()).collect()
}

/// Asks the power profile service over D-Bus. Both power-profiles-daemon and tuned-ppd answer there,
/// and the `powerprofilesctl` tool is not installed on every Kubuntu.
fn profiles() -> Vec<String> {
    if std::env::var_os("POWERTIDE_ROOT").is_some() {
        return parse_profiles(&read(&root().join("powerprofiles.txt")).unwrap_or_default());
    }
    for (name, path) in [
        ("org.freedesktop.UPower.PowerProfiles", "/org/freedesktop/UPower/PowerProfiles"),
        ("net.hadess.PowerProfiles", "/net/hadess/PowerProfiles"),
    ] {
        if let Some(text) = output("busctl", &["--system", "get-property", name, path, name, "Profiles"]) {
            return parse_profiles(&text);
        }
    }
    vec![]
}

#[derive(Default, Clone, Debug, Serialize, Deserialize)]
pub struct Device {
    pub model: String,
    pub vendor: String,
    pub power: Power,
    pub profiles: Vec<String>,
    pub screens: Vec<Screen>,
    pub brightness: bool,
    pub cpu_boost: bool,
    pub charge_limit: bool,
    pub charge_limit_now: Option<u8>,
    pub brightness_now: Option<u8>,
    pub battery_health: Option<u8>,
    /// Watt-hours in a full charge.
    pub full_wh: Option<f64>,
    /// The rate "saver" stands for on the first screen that has a choice.
    pub saver_hz: Option<u32>,
    pub graphics: Vec<String>,
    /// Plain-language lines for the "This device" page: [what, "yes"/"no", detail].
    pub findings: Vec<[String; 3]>,
}

pub fn assess() -> Device {
    let r = root();
    let dmi = r.join("sys/class/dmi/id");
    let power = power();
    let supplies = entries(&r.join("sys/class/power_supply"));
    let cpufreq = r.join("sys/devices/system/cpu");
    let mut graphics = vec![];
    for d in entries(&r.join("sys/class/drm")) {
        let name = d.file_name().unwrap_or_default().to_string_lossy().into_owned();
        if name.starts_with("card") && !name.contains('-') {
            let v = match read(&d.join("device/vendor")).as_deref() {
                Some("0x10de") => "NVIDIA",
                Some("0x1002") => "AMD",
                Some("0x8086") => "Intel",
                _ => continue,
            };
            graphics.push(v.to_string());
        }
    }
    let battery = battery_folder();
    let battery = battery.as_deref();
    let (full, new) = battery.map(capacity).unwrap_or_default();
    let mut dev = Device {
        model: read(&dmi.join("product_name")).unwrap_or_else(|| "unknown".into()),
        vendor: read(&dmi.join("sys_vendor")).unwrap_or_else(|| "unknown".into()),
        profiles: profiles(),
        screens: screens(),
        brightness: !entries(&r.join("sys/class/backlight")).is_empty(),
        cpu_boost: cpufreq.join("cpufreq/boost").exists() || cpufreq.join("intel_pstate/no_turbo").exists(),
        charge_limit: supplies.iter().any(|d| d.join("charge_control_end_threshold").exists()),
        charge_limit_now: battery.and_then(|b| number(b, "charge_control_end_threshold")).map(|v| v as u8),
        brightness_now: brightness_now(),
        battery_health: match (full, new) { (Some(f), Some(n)) => Some((100.0 * f / n).min(100.0).round() as u8), _ => None },
        full_wh: full,
        saver_hz: None,
        graphics,
        power,
        findings: vec![],
    };
    dev.saver_hz = dev.screens.iter().find(|s| s.rates.len() > 1).map(|s| saver_rate(&s.rates));
    let mut add = |what: &str, ok: bool, yes: String, no: &str| {
        dev.findings.push([what.into(), if ok { "yes" } else { "no" }.into(), if ok { yes } else { no.into() }]);
    };
    add("Battery", dev.power.has_battery, format!("found, {}% full", dev.power.percent.unwrap_or(0)), "none found, so battery rules never apply");
    add("Battery drain in watts", dev.power.watts.is_some(), "reported".into(), "not reported right now");
    add("Power profiles", !dev.profiles.is_empty(), dev.profiles.join(", "), "needs the power-profiles-daemon package");
    let changeable: Vec<String> = dev.screens.iter().filter(|s| s.rates.len() > 1)
        .map(|s| format!("{}: {} Hz", s.name, s.rates.iter().map(u32::to_string).collect::<Vec<_>>().join(", "))).collect();
    add("Refresh rate", !changeable.is_empty(), changeable.join("; "), "no screen with more than one rate found");
    add("Screen brightness", dev.brightness, "can be controlled".into(), "no built-in backlight found");
    add("CPU boost switch", dev.cpu_boost, "present (used in a later version)".into(), "not found");
    add("Charge limit", dev.charge_limit, "supported (used in a later version)".into(), "not offered by this driver");
    add("Graphics", !dev.graphics.is_empty(), dev.graphics.join(" + "), "not identified");
    dev
}
