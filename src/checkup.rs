//! What is already good for the battery and what could be better. It only reads and explains.
use crate::device::{read, root, Device};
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
    /// Something the settings page can do after asking for a password: "auto-cpufreq-off", "auto-cpufreq-on" or "".
    pub action: String,
}

fn item(state: &'static str, title: &str, detail: String, how: &str) -> Item {
    Item { state, title: title.into(), detail, how: how.into(), command: String::new(), action: String::new() }
}

pub fn run(d: &Device) -> Vec<Item> {
    let r = root();
    let mut v = vec![];
    let on_battery = d.power.has_battery && !d.power.on_ac;

    if !d.profiles.is_empty() {
        v.push(item("good", "Power profiles work", "This device can switch between saving power and running fast.".into(), ""));
    } else if d.profile_problem == "tlp" {
        v.push(item("tip", "TLP looks after power", "TLP is installed and sets power options itself. Power profiles are not available next to it.".into(), ""));
    } else if d.profile_problem == "stopped" {
        v.push(item("save", "Power profiles don't answer", "The service is installed, but it isn't working right now.".into(), "Restarting the computer usually starts it."));
    } else if d.kind != "virtual machine" {
        let mut i = item("save", "Power profiles are missing",
            "Without this service, this device can't switch to Power Save, and KDE's own slider doesn't work either.".into(),
            "If you didn't remove it on purpose, this command installs it. It is Kubuntu's standard package.");
        i.command = "sudo apt install power-profiles-daemon".into();
        v.push(i);
    }

    if d.auto_cpufreq {
        v.push(item("tip", "auto-cpufreq also steers the processor",
            "It sets the processor by itself and can override the power profile you choose.".into(),
            "Turning it off lets power profiles decide, allows short speed boosts again and asks for your password. You can turn it back on here."));
        v.last_mut().unwrap().action = "auto-cpufreq-off".into();
    } else if r.join("var/lib/powertide/auto-cpufreq-off").exists() {
        v.push(item("good", "auto-cpufreq is off", "You turned it off here, so it no longer overrides power profiles.".into(), ""));
        v.last_mut().unwrap().action = "auto-cpufreq-on".into();
    }

    for s in d.screens.iter().filter(|s| s.rates.len() > 1) {
        let (name, low) = (&s.label, s.saver_hz);
        let how = "Dynamic Hz on the Screen page does this by itself while full control is on.";
        if s.current_hz <= low {
            v.push(item("good", &format!("{name}: battery-friendly rate"), format!("It runs at {} Hz.", s.current_hz), ""));
        } else if on_battery {
            v.push(item("save", &format!("{name}: could refresh less often"), format!("It runs at {} Hz and can also run at {low} Hz.", s.current_hz), how));
        } else if d.power.has_battery {
            v.push(item("tip", &format!("{name}: a lower rate is available"), format!("On battery, {low} Hz instead of {} Hz can save some power.", s.current_hz), how));
        }
    }

    if let Some(b) = d.brightness_now.filter(|_| on_battery) {
        if b > 60 {
            v.push(item("save", "Screen is bright", format!("Brightness is at {b}%. The screen is often one of the biggest users of power."), "Change it with the brightness icon in the system tray."));
        } else {
            v.push(item("good", "Brightness is moderate", format!("It is at {b}%."), ""));
        }
    }

    let speed = ["performance", "balance_performance"].contains(&d.processor.preference.as_str());
    let saving = ["power", "balance_power"].contains(&d.processor.preference.as_str());
    if speed && d.profiles.is_empty() && d.power.has_battery {
        v.push(item(if on_battery { "save" } else { "tip" }, "Processor favours speed all the time",
            "Power profiles normally change this on battery, but they don't work here.".into(), "Fixing power profiles, above, solves this too."));
    } else if speed && on_battery {
        v.push(item("save", "Processor favours speed", "On battery it could favour saving instead.".into(), "Choose Power Save in the Power and Battery popup."));
    } else if saving && on_battery {
        v.push(item("good", "Processor favours saving", "It holds back a little to use less power.".into(), ""));
    }
    if on_battery {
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
