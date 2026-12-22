//! Ordered rules. Each setting is decided separately: the highest active rule that sets it wins.
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Condition {
    /// on_battery, on_ac, battery_below, draining_on_ac, app_running, game_running,
    /// heavy_app, installer_working, cpu_above, time_between, always
    pub kind: String,
    /// Percent for battery_below and cpu_above, "app:<id>" or a program name for app_running, "22:00-07:00" for time_between.
    #[serde(default)]
    pub value: String,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Actions {
    #[serde(default)]
    pub profile: Option<String>,
    /// "60", "max", "saver" (see `device::saver_rate`) or "normal" (the rate the screen had when nothing changed it).
    #[serde(default)]
    pub refresh: Option<String>,
    /// Upper limit in percent.
    #[serde(default)]
    pub brightness: Option<u8>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Rule {
    pub name: String,
    #[serde(default = "yes")]
    pub enabled: bool,
    #[serde(default)]
    pub any: bool,
    pub when: Vec<Condition>,
    /// Seconds the condition must hold before the rule starts.
    #[serde(default)]
    pub after: u64,
    /// Seconds the rule stays active after the condition ends.
    #[serde(default)]
    pub hold: u64,
    pub then: Actions,
}

fn yes() -> bool { true }

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Config {
    /// auto, silent, balanced or turbo
    #[serde(default = "auto")]
    pub mode: String,
    /// Go back to Auto when the charger is plugged in or removed.
    #[serde(default = "yes")]
    pub auto_return: bool,
    /// Keep the usage history.
    #[serde(default = "yes")]
    pub history: bool,
    pub rules: Vec<Rule>,
}

fn auto() -> String { "auto".into() }

#[derive(Default, Clone, Debug)]
pub struct Facts {
    pub has_battery: bool,
    pub on_ac: bool,
    pub percent: Option<u8>,
    pub discharging: bool,
    pub processes: Vec<String>,
    /// Ids of running apps, see `apps::app_id`.
    pub apps: Vec<String>,
    pub game: Option<String>,
    pub heavy: Option<String>,
    pub installer: Option<String>,
    pub cpu: f64,
    pub minute_of_day: u32,
}

fn clock(s: &str) -> Option<u32> {
    let (h, m) = s.trim().split_once(':')?;
    let (h, m): (u32, u32) = (h.parse().ok()?, m.parse().ok()?);
    (h < 24 && m < 60).then_some(h * 60 + m)
}

/// `active` lowers the CPU threshold by 10 points so a rule does not flap around its limit.
pub fn holds(c: &Condition, f: &Facts, active: bool) -> bool {
    match c.kind.as_str() {
        "always" => true,
        "on_battery" => f.has_battery && !f.on_ac,
        "on_ac" => f.on_ac,
        "battery_below" => f.has_battery && matches!((f.percent, c.value.parse::<u8>()), (Some(p), Ok(v)) if p < v),
        "draining_on_ac" => f.on_ac && f.discharging,
        "app_running" if c.value.starts_with("app:") => f.apps.iter().any(|a| a.eq_ignore_ascii_case(&c.value[4..])),
        "app_running" => !c.value.is_empty() && f.processes.iter().any(|p| p.eq_ignore_ascii_case(c.value.trim())),
        "game_running" => f.game.is_some(),
        "heavy_app" => f.heavy.is_some(),
        "installer_working" => f.installer.is_some(),
        "cpu_above" => c.value.parse::<f64>().map(|v| f.cpu > if active { v - 10.0 } else { v }).unwrap_or(false),
        "time_between" => match c.value.split_once('-').and_then(|(a, b)| Some((clock(a)?, clock(b)?))) {
            Some((a, b)) if a <= b => f.minute_of_day >= a && f.minute_of_day < b,
            Some((a, b)) => f.minute_of_day >= a || f.minute_of_day < b,
            None => false,
        },
        _ => false,
    }
}

#[derive(Default)]
struct State { since: Option<u64>, last_true: u64, active: bool }

#[derive(Default)]
pub struct Engine { state: HashMap<String, State> }

#[derive(Default, Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Setting { pub value: String, pub because: String }

#[derive(Default, Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Decision {
    pub profile: Option<Setting>,
    pub refresh: Option<Setting>,
    pub brightness: Option<Setting>,
    pub active: Vec<String>,
}

impl Decision {
    /// True when both would set the same things, whatever the reason.
    pub fn same_settings(&self, other: &Decision) -> bool {
        let v = |s: &Option<Setting>| s.as_ref().map(|s| s.value.clone());
        v(&self.profile) == v(&other.profile) && v(&self.refresh) == v(&other.refresh) && v(&self.brightness) == v(&other.brightness)
    }
}

fn set(slot: &mut Option<Setting>, value: Option<String>, because: &str) {
    if slot.is_none() {
        if let Some(value) = value {
            *slot = Some(Setting { value, because: because.into() });
        }
    }
}

impl Engine {
    /// `now` is in seconds from any fixed start.
    pub fn decide(&mut self, cfg: &Config, f: &Facts, now: u64) -> Decision {
        let mut d = Decision::default();
        // A mode picked by hand decides everything, so it does something even on devices without power profiles.
        let manual = match cfg.mode.as_str() {
            "silent" => Some(("power-saver", "saver", "50", "Silent mode")),
            "balanced" => Some(("balanced", "normal", "100", "Balanced mode")),
            "turbo" => Some(("performance", "max", "100", "Turbo mode")),
            _ => None,
        };
        if let Some((profile, refresh, brightness, why)) = manual {
            set(&mut d.profile, Some(profile.into()), why);
            set(&mut d.refresh, Some(refresh.into()), why);
            set(&mut d.brightness, Some(brightness.into()), why);
        }
        for r in cfg.rules.iter().filter(|r| r.enabled && !r.when.is_empty()) {
            let s = self.state.entry(r.name.clone()).or_default();
            let was = s.active;
            let truth = if r.any { r.when.iter().any(|c| holds(c, f, was)) } else { r.when.iter().all(|c| holds(c, f, was)) };
            if truth {
                let since = *s.since.get_or_insert(now);
                s.active = was || now.saturating_sub(since) >= r.after;
                s.last_true = now;
            } else {
                s.since = None;
                s.active = was && now.saturating_sub(s.last_true) < r.hold;
            }
            if s.active {
                d.active.push(r.name.clone());
                set(&mut d.profile, r.then.profile.clone(), &r.name);
                set(&mut d.refresh, r.then.refresh.clone(), &r.name);
                set(&mut d.brightness, r.then.brightness.map(|b| b.to_string()), &r.name);
            }
        }
        d
    }
}

fn rule(name: &str, any: bool, when: &[(&str, &str)], after: u64, hold: u64, profile: &str, refresh: Option<&str>, brightness: Option<u8>) -> Rule {
    Rule {
        name: name.into(), enabled: true, any, after, hold,
        when: when.iter().map(|(k, v)| Condition { kind: k.to_string(), value: v.to_string() }).collect(),
        then: Actions { profile: Some(profile.into()), refresh: refresh.map(Into::into), brightness },
    }
}

/// Battery rules come first, so saving starts the moment the charger is unplugged, whatever is running.
/// On a machine without a battery they are left out.
pub fn starter(has_battery: bool) -> Config {
    let mut rules = vec![];
    if has_battery {
        rules.push(rule("On battery", false, &[("on_battery", "")], 0, 0, "power-saver", Some("saver"), Some(50)));
        rules.push(rule("Battery draining on charger", false, &[("draining_on_ac", "")], 20, 0, "power-saver", Some("saver"), Some(50)));
    }
    rules.push(rule("Game running", false, &[("game_running", "")], 12, 120, "performance", Some("max"), None));
    rules.push(rule("Heavy app or installer", true, &[("heavy_app", ""), ("installer_working", "")], 12, 120, "performance", None, None));
    rules.push(rule("Busy processor", false, &[("cpu_above", "35")], 12, 120, "performance", None, None));
    rules.push(rule("Otherwise", false, &[("always", "")], 0, 0, "power-saver", Some("normal"), None));
    Config { mode: auto(), auto_return: true, history: true, rules }
}
