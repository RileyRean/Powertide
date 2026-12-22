//! What is already good for the battery and what could be better. It only reads and explains.
use crate::device::{read, root, saver_rate, Device};
use serde::Serialize;

#[derive(Debug, Serialize, PartialEq)]
pub struct Item {
    /// "good", "save" (would save power now) or "tip" (worth knowing).
    pub state: &'static str,
    pub title: String,
    pub detail: String,
    /// Where the person can change it themselves.
    pub how: String,
    pub command: String,
}

fn item(state: &'static str, title: &str, detail: String, how: &str) -> Item {
    Item { state, title: title.into(), detail, how: how.into(), command: String::new() }
}

pub fn run(d: &Device) -> Vec<Item> {
    let r = root();
    let mut v = vec![];
    let on_battery = d.power.has_battery && !d.power.on_ac;

    if !d.profiles.is_empty() {
        v.push(item("good", "Power profiles work", "Your laptop can switch between saving power and running fast.".into(), ""));
    } else if r.join("usr/sbin/tlp").exists() {
        v.push(item("tip", "TLP looks after power", "TLP is installed and sets power options itself. Power profiles are not available next to it.".into(), ""));
    } else {
        let mut i = item("save", "Power profiles are missing",
            "Without this service, your laptop can't switch to Power Save, and KDE's own slider doesn't work either.".into(),
            "If you didn't remove it on purpose, this command installs it. It is Kubuntu's standard package.");
        i.command = "sudo apt install power-profiles-daemon".into();
        v.push(i);
    }

    if let Some(s) = d.screens.iter().find(|s| s.rates.len() > 1) {
        let low = saver_rate(&s.rates);
        let how = "Change it in System Settings > Display & Monitor > Refresh rate.";
        if s.current_hz <= low {
            v.push(item("good", "Screen rate is battery-friendly", format!("Your screen runs at {} Hz.", s.current_hz), ""));
        } else if on_battery {
            v.push(item("save", "Screen could refresh less often", format!("It runs at {} Hz and can also run at {low} Hz.", s.current_hz), how));
        } else {
            v.push(item("tip", "A lower screen rate is available", format!("On battery, {low} Hz instead of {} Hz can save some power.", s.current_hz), how));
        }
    }

    if let Some(b) = d.brightness_now.filter(|_| on_battery) {
        if b > 60 {
            v.push(item("save", "Screen is bright", format!("Brightness is at {b}%. The screen is often one of the biggest users of power."), "Change it with the brightness icon in the system tray."));
        } else {
            v.push(item("good", "Brightness is moderate", format!("It is at {b}%."), ""));
        }
    }

    if on_battery {
        match read(&r.join("sys/devices/system/cpu/cpu0/cpufreq/energy_performance_preference")).as_deref() {
            Some("performance" | "balance_performance") => v.push(item("save", "Processor leans towards speed",
                "On battery it could favour saving instead.".into(), "The Power Save profile changes this, once power profiles work.")),
            Some("power" | "balance_power") => v.push(item("good", "Processor favours saving", "It holds back a little to use less power.".into(), "")),
            _ => {}
        }
        let cards: Vec<_> = std::fs::read_dir(r.join("sys/class/drm")).into_iter().flatten().flatten().map(|e| e.path())
            .filter(|p| p.file_name().and_then(|n| n.to_str()).is_some_and(|n| n.starts_with("card") && !n.contains('-'))).collect();
        let awake = |p: &std::path::PathBuf| read(&p.join("device/vendor")).as_deref() == Some("0x10de")
            && read(&p.join("device/power/runtime_status")).as_deref() == Some("active");
        if cards.len() > 1 && cards.iter().any(awake) {
            v.push(item("save", "Second graphics chip is awake", "The NVIDIA chip is running although you are on battery.".into(), "Close games, or apps that use it."));
        }
    }

    if let Some(limit) = d.charge_limit_now {
        if limit < 100 {
            v.push(item("good", "Charging stops early", format!("The limit is {limit}%, which helps the battery stay healthy for longer."), ""));
        } else {
            v.push(item("tip", "Battery charges to 100%", "If you are mostly plugged in, a limit of about 80% helps the battery stay healthy for longer.".into(),
                "Change it in System Settings > Power Management > Advanced Power Settings."));
        }
    }
    if let Some(h) = d.battery_health {
        let state = if h >= 80 { "good" } else { "tip" };
        let title = if h >= 80 { "Battery is healthy" } else { "Battery has aged" };
        v.push(item(state, title, format!("It holds {h}% of what it held when new."), ""));
    }
    if read(&r.join("sys/power/mem_sleep")).is_some_and(|m| m.contains("[s2idle]") && m.contains("deep")) {
        v.push(item("tip", "Sleep uses the light mode", "Your laptop also has a deeper sleep that may use less power.".into(),
            "Leave it unless the battery drains a lot while asleep. Some laptops wake badly from the deeper mode."));
    }
    let rank = |s: &str| ["save", "tip", "good"].iter().position(|x| *x == s);
    v.sort_by_key(|i| rank(i.state));
    v
}
