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

/// Batteries of the computer itself. Mice, headsets and other peripherals report "Device" scope.
fn batteries() -> Vec<PathBuf> {
    entries(&root().join("sys/class/power_supply")).into_iter()
        .filter(|d| read(&d.join("type")).as_deref() == Some("Battery") && read(&d.join("scope")).as_deref() != Some("Device")
            && number(d, "present") != Some(0.0)).collect()
}

pub fn power() -> Power {
    let mut p = Power::default();
    let (mut mains, mut usb) = (None, None);
    for d in entries(&root().join("sys/class/power_supply")) {
        let kind = read(&d.join("type")).unwrap_or_default();
        if read(&d.join("scope")).as_deref() == Some("Device") || !(kind == "Mains" || kind.starts_with("USB")) {
            continue;
        }
        if let Some(on) = number(&d, "online") {
            let slot = if kind == "Mains" { &mut mains } else { &mut usb };
            *slot = Some(slot.unwrap_or(false) || on > 0.0);
        }
    }
    // Some laptops have two batteries. They count as one, weighted by their size.
    let (mut level, mut size, mut watts) = (0.0, 0.0, 0.0);
    for d in batteries() {
        p.has_battery = true;
        p.discharging |= read(&d.join("status")).as_deref() == Some("Discharging");
        if let Some(percent) = number(&d, "capacity") {
            let wh = capacity(&d).0.unwrap_or(1.0);
            level += percent.clamp(0.0, 100.0) * wh;
            size += wh;
        }
        let micro = number(&d, "power_now").or_else(|| {
            Some(number(&d, "current_now")?.abs() * number(&d, "voltage_now")? / 1e6)
        });
        watts += micro.unwrap_or(0.0).abs() / 1e6;
    }
    p.percent = (size > 0.0).then(|| (level / size).round() as u8);
    p.watts = Some(watts).filter(|w| *w > 0.0);
    // USB-C port entries only count when the machine reports no mains supply of its own.
    p.on_ac = mains.or(usb).unwrap_or(!p.discharging);
    p
}

#[derive(Default, Clone, Debug, Serialize, Deserialize)]
pub struct Screen {
    /// The connector, such as "eDP-1".
    pub name: String,
    /// What a person would call it, such as "Built-in screen" or "DELL U2720Q".
    pub label: String,
    pub internal: bool,
    pub size: String,
    pub current_hz: u32,
    /// Every rate it can run at its current resolution.
    pub rates: Vec<u32>,
    /// The rate "saver" stands for on this screen.
    pub saver_hz: u32,
}

/// Built-in panels use these connector types on every brand.
fn is_internal(connector: &str) -> bool {
    ["eDP", "LVDS", "DSI"].iter().any(|t| connector.starts_with(t))
}

/// The monitor's own name from its EDID block (descriptor type 0xFC).
pub fn edid_name(edid: &[u8]) -> Option<String> {
    (54..=108).step_by(18).filter_map(|i| edid.get(i..i + 18)).find(|d| d[..4] == [0, 0, 0, 0xFC])
        .map(|d| String::from_utf8_lossy(&d[5..]).trim().to_string()).filter(|n| !n.is_empty())
}

fn screen_label(connector: &str) -> String {
    if is_internal(connector) {
        return "Built-in screen".into();
    }
    entries(&root().join("sys/class/drm")).into_iter()
        .find(|d| d.file_name().and_then(|n| n.to_str()).and_then(|n| n.split_once('-')).is_some_and(|(_, c)| c == connector))
        .and_then(|d| edid_name(&fs::read(d.join("edid")).ok()?))
        .unwrap_or_else(|| format!("Monitor on {connector}"))
}

/// The rate to use on battery: 60 Hz on fast screens, otherwise the lowest rate that still looks smooth.
pub fn saver_rate(rates: &[u32]) -> u32 {
    let max = rates.iter().copied().max().unwrap_or(0);
    if max > 60 && rates.contains(&60) {
        return 60;
    }
    rates.iter().copied().filter(|r| *r >= 48).min().unwrap_or(max)
}

/// The backlight to use. Some laptops list several; firmware ones are the most reliable, then platform, then raw.
fn backlight() -> Option<PathBuf> {
    let rank = |d: &PathBuf| ["firmware", "platform", "raw"].iter().position(|t| read(&d.join("type")).as_deref() == Some(*t)).unwrap_or(3);
    entries(&root().join("sys/class/backlight")).into_iter()
        .filter(|d| number(d, "max_brightness").is_some_and(|m| m > 0.0)).min_by_key(rank)
}

/// Current brightness in percent, of the built-in screen or else of the first monitor KDE can dim.
pub fn brightness_now() -> Option<u8> {
    match backlight() {
        Some(d) => Some((100.0 * number(&d, "brightness")? / number(&d, "max_brightness")?).round() as u8),
        None => dimmable().first().map(|d| d.percent),
    }
}

/// A screen whose brightness KDE can set, which includes many external monitors.
#[derive(Default, Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Dimmable { pub label: String, pub percent: u8 }

/// Parses `busctl get-property ... Label Brightness MaxBrightness`: one typed value a line.
pub fn parse_dimmable(text: &str) -> Option<Dimmable> {
    let mut lines = text.lines();
    let label = lines.next()?.strip_prefix("s \"")?.strip_suffix('"')?.to_string();
    let mut value = || lines.next()?.strip_prefix("i ")?.parse::<f64>().ok();
    let (now, max) = (value()?, value()?);
    (max > 0.0).then(|| Dimmable { label, percent: (100.0 * now / max).round() as u8 })
}

fn dimmable() -> Vec<Dimmable> {
    const NAME: &str = "org.kde.ScreenBrightness";
    if std::env::var_os("POWERTIDE_ROOT").is_some() {
        return read(&root().join("screenbrightness.txt")).unwrap_or_default().split("\n\n").filter_map(parse_dimmable).collect();
    }
    let Some(names) = output("busctl", &["--user", "get-property", NAME, "/org/kde/ScreenBrightness", NAME, "DisplaysDBusNames"]) else { return vec![] };
    names.split('"').skip(1).step_by(2).filter(|n| n.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')).filter_map(|n| {
        let path = format!("/org/kde/ScreenBrightness/{n}");
        parse_dimmable(&output("busctl", &["--user", "get-property", NAME, &path, "org.kde.ScreenBrightness.Display", "Label", "Brightness", "MaxBrightness"])?)
    }).collect()
}

/// Watt-hours in a full charge of all batteries together, now and when new.
fn total_capacity() -> (Option<f64>, Option<f64>) {
    let all: Vec<_> = batteries().iter().map(|b| capacity(b)).collect();
    let sum = |v: Vec<Option<f64>>| v.into_iter().collect::<Option<Vec<f64>>>().filter(|v| !v.is_empty()).map(|v| v.iter().sum());
    (sum(all.iter().map(|c| c.0).collect()), sum(all.iter().map(|c| c.1).collect()))
}

pub fn full_wh() -> Option<f64> {
    total_capacity().0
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
        let name = o["name"].as_str().unwrap_or("screen").to_string();
        let size = format!("{} × {}", cur["size"]["width"], cur["size"]["height"]);
        out.push(Screen {
            label: screen_label(&name), internal: is_internal(&name), size, current_hz: hz(cur), saver_hz: saver_rate(&rates), name, rates,
        });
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

/// One thing the device can or can't do, in plain words.
#[derive(Default, Clone, Debug, Serialize, Deserialize)]
pub struct Finding {
    pub icon: String,
    pub title: String,
    /// "yes" (rules can use it), "info" (found, not used by rules) or "no".
    pub state: String,
    pub detail: String,
}

#[derive(Default, Clone, Debug, Serialize, Deserialize)]
pub struct Processor {
    pub name: String,
    pub driver: String,
    /// Short speed boosts: None when the processor has no switch for them.
    pub boost: Option<bool>,
    /// What it favours now, such as "performance".
    pub preference: String,
    /// The energy preferences the processor accepts, such as "balance_power".
    pub preferences: Vec<String>,
}

#[derive(Default, Clone, Debug, Serialize, Deserialize)]
pub struct Device {
    pub model: String,
    pub vendor: String,
    /// "laptop", "desktop" or "virtual machine".
    pub kind: String,
    pub power: Power,
    pub batteries: usize,
    pub profiles: Vec<String>,
    /// Why there are no profiles: "missing", "stopped", "tlp" or "" when they work.
    pub profile_problem: String,
    pub screens: Vec<Screen>,
    pub brightness: bool,
    pub dimmable: Vec<Dimmable>,
    pub charge_limit: bool,
    pub charge_limit_now: Option<u8>,
    pub brightness_now: Option<u8>,
    pub battery_health: Option<u8>,
    /// Watt-hours in a full charge.
    pub full_wh: Option<f64>,
    pub processor: Processor,
    pub graphics: Vec<String>,
    pub keyboard_light: bool,
    pub findings: Vec<Finding>,
    /// See `signature`.
    pub signature: String,
}

/// Changes when something is plugged in or removed that could change the answers of `assess`: a monitor, a charger
/// or battery, a backlight, a graphics chip or the power profile service. Cheap enough to read every few seconds.
pub fn signature() -> String {
    let r = root();
    let names = |dir: &str| entries(&r.join(dir)).iter().filter_map(|p| Some(p.file_name()?.to_str()?.to_string())).collect::<Vec<_>>();
    let monitors: Vec<String> = entries(&r.join("sys/class/drm")).iter()
        .filter(|d| read(&d.join("status")).as_deref() == Some("connected"))
        .filter_map(|d| Some(format!("{}{}", d.file_name()?.to_str()?, read(&d.join("enabled")).unwrap_or_default()))).collect();
    let cards: Vec<String> = names("sys/class/drm").into_iter().filter(|n| n.starts_with("card") && !n.contains('-')).collect();
    [monitors, cards, names("sys/class/power_supply"), names("sys/class/backlight"), vec![profile_service().into()]]
        .map(|v| v.join(",")).join(";")
}

/// Which program offers power profiles on this system, judged by the files it installs.
fn profile_service() -> &'static str {
    let r = root();
    if ["org.freedesktop.UPower.PowerProfiles.service", "net.hadess.PowerProfiles.service"].iter()
        .any(|f| r.join("usr/share/dbus-1/system-services").join(f).exists()) {
        "installed"
    } else if r.join("usr/sbin/tlp").exists() {
        "tlp"
    } else {
        "missing"
    }
}

fn processor() -> Processor {
    let r = root();
    let cpu = r.join("sys/devices/system/cpu");
    let first = cpu.join("cpu0/cpufreq");
    Processor {
        name: read(&r.join("proc/cpuinfo")).and_then(|t| {
            let line = t.lines().find(|l| l.starts_with("model name"))?.split_once(':')?.1.trim().to_string();
            Some(line.replace("(R)", "").replace("(TM)", "").split(" @").next()?.trim().to_string())
        }).unwrap_or_default(),
        driver: read(&first.join("scaling_driver")).unwrap_or_default(),
        boost: number(&cpu.join("cpufreq"), "boost").map(|v| v > 0.0).or_else(|| number(&cpu.join("intel_pstate"), "no_turbo").map(|v| v == 0.0)),
        preference: read(&first.join("energy_performance_preference")).unwrap_or_default(),
        preferences: read(&first.join("energy_performance_available_preferences")).unwrap_or_default().split_whitespace().map(Into::into).collect(),
    }
}

fn graphics() -> Vec<String> {
    entries(&root().join("sys/class/drm")).iter().filter_map(|d| {
        let name = d.file_name()?.to_str()?;
        if !name.starts_with("card") || name.contains('-') {
            return None;
        }
        Some(match read(&d.join("device/vendor")).as_deref()? {
            "0x10de" => "NVIDIA",
            "0x1002" => "AMD",
            "0x8086" => "Intel",
            _ => "Other",
        }.to_string())
    }).collect()
}

fn kind(has_battery: bool) -> &'static str {
    let dmi = root().join("sys/class/dmi/id");
    let maker = format!("{} {}", read(&dmi.join("sys_vendor")).unwrap_or_default(), read(&dmi.join("product_name")).unwrap_or_default());
    if ["QEMU", "VMware", "VirtualBox", "innotek", "Virtual Machine", "KVM"].iter().any(|v| maker.contains(v)) {
        return "virtual machine";
    }
    // SMBIOS chassis types for portable computers. A battery settles it where the type is wrong.
    let portable = matches!(number(&dmi, "chassis_type").map(|v| v as u32), Some(8..=11 | 14 | 30..=32));
    if portable || has_battery { "laptop" } else { "desktop" }
}

/// "a", "a and b", "a, b and c"
fn list(parts: &[String]) -> String {
    match parts {
        [] => String::new(),
        [one] => one.clone(),
        [first @ .., last] => format!("{} and {last}", first.join(", ")),
    }
}

pub fn assess() -> Device {
    let dmi = root().join("sys/class/dmi/id");
    let text = |f: &str| read(&dmi.join(f)).filter(|t| !t.is_empty());
    let power = power();
    let batteries = batteries();
    let (full, new) = total_capacity();
    let limit = batteries.iter().find(|b| b.join("charge_control_end_threshold").exists());
    let profiles = profiles();
    let dimmable = dimmable();
    let mut dev = Device {
        model: text("product_name").unwrap_or_else(|| "Unknown model".into()),
        vendor: text("sys_vendor").unwrap_or_default(),
        kind: kind(power.has_battery).into(),
        profile_problem: match (profiles.is_empty(), profile_service()) {
            (false, _) => "",
            (_, "installed") => "stopped",
            (_, other) => other,
        }.into(),
        profiles,
        screens: screens(),
        brightness: backlight().is_some() || !dimmable.is_empty(),
        brightness_now: brightness_now(),
        dimmable,
        batteries: batteries.len(),
        charge_limit: limit.is_some(),
        charge_limit_now: limit.and_then(|b| number(b, "charge_control_end_threshold")).map(|v| v as u8),
        battery_health: match (full, new) { (Some(f), Some(n)) => Some((100.0 * f / n).min(100.0).round() as u8), _ => None },
        full_wh: full,
        processor: processor(),
        graphics: graphics(),
        keyboard_light: entries(&root().join("sys/class/leds")).iter().any(|d| d.to_string_lossy().contains("kbd_backlight")),
        power,
        findings: vec![],
        signature: signature(),
    };
    dev.findings = findings(&dev);
    dev
}

/// Every finding is shown, also when the answer is no, because the reason is what a person needs then.
fn findings(d: &Device) -> Vec<Finding> {
    let mut v = vec![];
    let mut add = |icon: &str, title: &str, state: &str, detail: String| {
        v.push(Finding { icon: icon.into(), title: title.into(), state: state.into(), detail });
    };
    for s in &d.screens {
        let all: Vec<String> = s.rates.iter().map(u32::to_string).collect();
        if s.rates.len() > 1 {
            add("video-display", &s.label, "yes", format!("{}. Runs at {} Hz now and can run at {} Hz.", s.size, s.current_hz, list(&all)));
        } else {
            add("video-display", &s.label, "no", format!("{}. It has one refresh rate, {} Hz, so there is nothing to switch.", s.size, s.current_hz));
        }
    }
    if d.screens.is_empty() {
        add("video-display", "Screens", "no", "KDE didn't report any screen, so refresh rates can't be read.".into());
    }
    let others: Vec<String> = d.dimmable.iter().map(|s| format!("{} at {}%", s.label, s.percent)).collect();
    match d.brightness_now {
        Some(_) if others.len() > 1 => add("brightness-high", "Screen brightness", "yes", format!("Can be set on {}.", list(&others))),
        Some(b) => add("brightness-high", "Screen brightness", "yes", format!("Can be set. It is at {b}% now.")),
        None => add("brightness-high", "Screen brightness", "no", "No screen lets KDE change its brightness.".into()),
    }
    let names: Vec<String> = d.profiles.iter().map(|p| match p.as_str() {
        "power-saver" => "Power Save", "balanced" => "Balanced", _ => "Performance",
    }.to_string()).collect();
    match d.profile_problem.as_str() {
        "" if d.profiles.iter().any(|p| p == "performance") => add("speedometer", "Power profiles", "yes", format!("{}.", list(&names))),
        "" => add("speedometer", "Power profiles", "yes", format!("{}. There is no Performance profile here, so rules that ask for it use the next one down.", list(&names))),
        "tlp" => add("speedometer", "Power profiles", "no", "TLP manages power here, without profiles.".into()),
        "stopped" => add("speedometer", "Power profiles", "no", "The service is installed but doesn't answer. It may not be running.".into()),
        _ => add("speedometer", "Power profiles", "no", "The service for them, power-profiles-daemon, is not installed.".into()),
    }
    if d.power.has_battery {
        let count = if d.batteries > 1 { format!("{} batteries, counted as one", d.batteries) } else { "Found".into() };
        let watts = if d.power.watts.is_some() { "It reports how much power is used." }
            else if d.power.on_ac { "Power use can be read once you unplug." } else { "It doesn't report how much power is used." };
        add("battery-full", "Battery", "yes", format!("{count}, at {}%. {watts}", d.power.percent.unwrap_or(0)));
        match d.charge_limit_now {
            Some(l) => add("battery-full-charging", "Charge limit", "info", format!("Supported, set to {l}%. KDE's Power Management page changes it.")),
            None => add("battery-full-charging", "Charge limit", "no", "This model doesn't let Linux limit charging.".into()),
        }
    } else {
        add("battery-missing", "Battery", "no", "None found, so battery rules never apply.".into());
    }
    let p = &d.processor;
    let mut text = format!("{}.", if p.name.is_empty() { "Not identified" } else { &p.name });
    match p.boost {
        Some(true) => text += " Short speed boosts are on.",
        Some(false) => text += " Short speed boosts are turned off.",
        None => {}
    }
    match p.preference.as_str() {
        "performance" | "balance_performance" => text += " It favours speed now.",
        "power" | "balance_power" => text += " It favours saving now.",
        _ => {}
    }
    add("cpu", "Processor", "info", text);
    let firmware = read(&root().join("sys/firmware/acpi/platform_profile_choices")).unwrap_or_default();
    if !firmware.is_empty() {
        let modes: Vec<String> = firmware.split_whitespace().map(|m| m.replace('-', " ")).collect();
        add("temperature-normal", "Fan and cooling modes", "info", format!("The maker built in {}. Power profiles choose between them.", list(&modes)));
    }
    if !d.graphics.is_empty() {
        let two = if d.graphics.len() > 1 { " The second chip should sleep when nothing needs it. Checkup watches that on battery." } else { "" };
        add("preferences-desktop-display-color", "Graphics", "info", format!("{}.{two}", list(&d.graphics)));
    }
    if d.keyboard_light {
        add("input-keyboard-brightness", "Keyboard light", "info", "Found. Rules don't use it yet.".into());
    }
    v
}
