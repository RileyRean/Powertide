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
    /// Dynamic Hz. Missing in rule files from before it existed, see `upgrade`.
    #[serde(default)]
    pub hz: Option<Hz>,
    /// How often to look for a new version: "off", or a number and a unit such as "3 days", see `update::interval`.
    #[serde(default = "one_day")]
    pub updates: String,
    pub rules: Vec<Rule>,
}

/// Dynamic Hz: a refresh rate for each situation, in the words of `Actions::refresh`. Rules that name a rate go first.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Hz {
    pub on: bool,
    pub battery: String,
    pub battery_video: String,
    pub battery_game: String,
    pub plugged: String,
    pub game: String,
}

impl Default for Hz {
    /// Saving wins on battery, also for games. Most video has 30 or 60 pictures a second, which 60 Hz shows evenly and 48 Hz does not.
    fn default() -> Self {
        let s = String::from;
        Hz { on: true, battery: s("saver"), battery_video: s("60"), battery_game: s("saver"), plugged: s("normal"), game: s("max") }
    }
}

impl Config {
    /// Rule files from before Dynamic Hz: the rates in the starter rules move there, and rates in a person's own rules stay.
    pub fn upgrade(mut self) -> Self {
        if self.hz.is_none() {
            for r in &mut self.rules {
                let old = [("On battery", "saver"), ("Battery draining on charger", "saver"), ("Game running", "max"), ("Otherwise", "normal")];
                if old.iter().any(|(name, rate)| r.name == *name && r.then.refresh.as_deref() == Some(*rate)) {
                    r.then.refresh = None;
                }
            }
            self.hz = Some(Hz::default());
        }
        self
    }

    /// Whether it matters now if a video is playing.
    pub fn needs_video(&self, on_battery: bool) -> bool {
        on_battery && self.mode == "auto" && self.hz.as_ref().is_some_and(|h| h.on && h.battery_video != h.battery)
    }

    /// Whether any rule depends on the time of day.
    pub fn needs_clock(&self) -> bool { self.rules.iter().any(|r| r.when.iter().any(|c| c.kind == "time_between")) }
}

fn auto() -> String { "auto".into() }
fn one_day() -> String { "1 days".into() }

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
    /// Something keeps the screen on, as a playing video or a call does.
    pub video: bool,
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
pub struct Engine {
    state: HashMap<String, State>,
    screen: HashMap<&'static str, State>,
    /// Skips the waiting times, for a single look at the computer.
    pub at_once: bool,
}

impl State {
    /// Active once `truth` has lasted `after` seconds, and for `hold` seconds after it ended.
    fn follow(&mut self, truth: bool, after: u64, hold: u64, now: u64) -> bool {
        let was = self.active;
        if truth {
            let since = *self.since.get_or_insert(now);
            self.active = was || now.saturating_sub(since) >= after;
            self.last_true = now;
        } else {
            self.since = None;
            self.active = was && now.saturating_sub(self.last_true) < hold;
        }
        self.active
    }
}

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
            if cfg.hz.as_ref().is_none_or(|h| h.on) {
                set(&mut d.refresh, Some(refresh.into()), why);
            }
            set(&mut d.brightness, Some(brightness.into()), why);
        }
        for r in cfg.rules.iter().filter(|r| r.enabled && !r.when.is_empty()) {
            let s = self.state.entry(r.name.clone()).or_default();
            let was = s.active;
            let truth = if r.any { r.when.iter().any(|c| holds(c, f, was)) } else { r.when.iter().all(|c| holds(c, f, was)) };
            if s.follow(truth, if self.at_once { 0 } else { r.after }, r.hold, now) {
                d.active.push(r.name.clone());
                set(&mut d.profile, r.then.profile.clone(), &r.name);
                set(&mut d.refresh, r.then.refresh.clone(), &r.name);
                set(&mut d.brightness, r.then.brightness.map(|b| b.to_string()), &r.name);
            }
        }
        if let Some(hz) = cfg.hz.as_ref().filter(|h| h.on) {
            let (rate, why) = self.dynamic(hz, f, now);
            set(&mut d.refresh, Some(rate), why);
        }
        d
    }

    /// Each switch can blink the screen, so a game or video counts only after a few seconds and for a minute after it ends.
    fn dynamic(&mut self, hz: &Hz, f: &Facts, now: u64) -> (String, &'static str) {
        let at_once = self.at_once;
        let mut lasting = |name, truth, after| self.screen.entry(name).or_default().follow(truth, if at_once { 0 } else { after }, 60, now);
        let (game, video) = (lasting("game", f.game.is_some(), 5), lasting("video", f.video, 5));
        // A charger too weak to keep up counts as battery.
        let weak = lasting("weak", f.on_ac && f.discharging, 20);
        let battery = f.has_battery && (!f.on_ac || weak);
        let (rate, why) = match (battery, game, video) {
            (true, true, _) => (&hz.battery_game, "Dynamic Hz, game on battery"),
            (true, _, true) => (&hz.battery_video, "Dynamic Hz, video on battery"),
            (true, ..) => (&hz.battery, "Dynamic Hz, on battery"),
            (_, true, _) => (&hz.game, "Dynamic Hz, game"),
            _ => (&hz.plugged, "Dynamic Hz, plugged in"),
        };
        (rate.clone(), why)
    }
}

fn rule(name: &str, any: bool, when: &[(&str, &str)], after: u64, hold: u64, profile: &str, brightness: Option<u8>) -> Rule {
    Rule {
        name: name.into(), enabled: true, any, after, hold,
        when: when.iter().map(|(k, v)| Condition { kind: k.to_string(), value: v.to_string() }).collect(),
        then: Actions { profile: Some(profile.into()), refresh: None, brightness },
    }
}

/// Battery rules come first, so saving starts the moment the charger is unplugged, whatever is running.
/// On a machine without a battery they are left out. The screen's rate is left to Dynamic Hz.
pub fn starter(has_battery: bool) -> Config {
    let mut rules = vec![];
    if has_battery {
        rules.push(rule("On battery", false, &[("on_battery", "")], 0, 0, "power-saver", Some(50)));
        rules.push(rule("Battery draining on charger", false, &[("draining_on_ac", "")], 20, 0, "power-saver", Some(50)));
    }
    rules.push(rule("Game running", false, &[("game_running", "")], 12, 120, "performance", None));
    rules.push(rule("Heavy app or installer", true, &[("heavy_app", ""), ("installer_working", "")], 12, 120, "performance", None));
    rules.push(rule("Busy processor", false, &[("cpu_above", "35")], 12, 120, "performance", None));
    rules.push(rule("Otherwise", false, &[("always", "")], 0, 0, "power-saver", None));
    Config { mode: auto(), auto_return: true, history: true, hz: Some(Hz::default()), updates: one_day(), rules }
}
