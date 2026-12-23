//! Full control: puts what the rules decide into effect, and puts the earlier settings back afterwards.
//!
//! Only three things are ever changed, each through the KDE or system service that owns it: the power profile, a
//! screen's refresh rate and a screen's brightness. Each is a "knob" with a name such as "profile", "rate:eDP-1" or
//! "brightness:display0". A knob is only touched when what the rules want changes, so a setting that the person
//! changes by hand stays until then.
use crate::{device, history, rules::Decision};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::{fs, io, path::PathBuf, process::Command};

pub type Knobs = BTreeMap<String, i64>;
pub const PROFILE: &str = "profile";
const PROFILES: [&str; 3] = ["power-saver", "balanced", "performance"];

/// The part that touches the computer. Tests use an invented one.
pub trait Hands {
    /// Every knob this device has right now and its value: a profile's place in `PROFILES`, a rate in millihertz, or a brightness.
    fn read(&mut self) -> Knobs;
    fn turn(&mut self, knob: &str, value: i64) -> bool;
    /// The knob's value for what a rule asks: a profile name, a rate or a brightness limit in percent.
    fn value(&self, knob: &str, wish: &str) -> Option<i64>;
}

#[derive(Default, Clone, Debug, Serialize, Deserialize)]
pub struct State {
    pub on: bool,
    /// Process id of the running service, to tell whether it is alive.
    #[serde(default)]
    pub pid: u32,
    /// The person's own setting of each knob that Powertide changed.
    #[serde(default)]
    pub before: Knobs,
    /// What Powertide set each knob to.
    #[serde(default)]
    pub set: Knobs,
    /// Knobs that did not follow.
    #[serde(default)]
    pub failed: Vec<String>,
    /// What the rules last wanted of each knob. Kept over a restart, so a change by hand survives it.
    #[serde(default)]
    pub goals: BTreeMap<String, Goal>,
    /// Which start of the computer the goals belong to.
    #[serde(default)]
    pub boot: String,
    /// The hardware (see `device::signature`) when a screen was missing and its setting could not be put back.
    #[serde(default)]
    pub waiting: String,
    /// What the running service decided last. It remembers what a single look can't, such as a video that just ended.
    #[serde(default)]
    pub decision: Option<Decision>,
}

#[derive(Clone, Copy, PartialEq, Debug, Serialize, Deserialize)]
pub enum Goal { Exactly(i64), AtMost(i64), Free }

#[derive(Default)]
pub struct Controller { pub state: State }

/// Brightness may be reported a step off from what was asked.
pub fn same(knob: &str, a: i64, b: i64) -> bool {
    a == b || (knob.starts_with("brightness:") && (a - b).abs() * 50 <= a.max(b))
}

impl Controller {
    pub fn new(state: State) -> Self { Controller { state } }

    /// Forgets what was wanted before the computer started, because settings may have been reset since. The person's own
    /// settings stay noted.
    pub fn started_in(&mut self, boot: &str) {
        if self.state.boot != boot {
            self.state.goals.clear();
            self.state.boot = boot.into();
        }
    }

    /// Lets the next `follow` try again what did not work.
    pub fn retry(&mut self) {
        for knob in &self.state.failed {
            self.state.goals.remove(knob);
        }
    }

    /// Carries out a decision. `save` stores the state and runs before every change, so a crash can't lose the old settings.
    /// False when the state could not be stored; then nothing more is changed.
    pub fn follow(&mut self, d: &Decision, hands: &mut dyn Hands, save: &mut dyn FnMut(&State) -> io::Result<()>) -> bool {
        let now = hands.read();
        self.state.goals.retain(|k, _| now.contains_key(k)); // a screen that comes back is set again
        for (knob, &current) in &now {
            let wish = match knob.split(':').next() {
                Some("rate") => d.refresh.as_ref().filter(|s| s.value != "normal"),
                Some("brightness") => d.brightness.as_ref().filter(|s| s.value != "100"),
                _ => d.profile.as_ref(),
            };
            let goal = match wish.map(|s| hands.value(knob, &s.value)) {
                None => Goal::Free,
                Some(None) => continue, // not possible on this device
                Some(Some(v)) if knob.starts_with("brightness:") => Goal::AtMost(v),
                Some(Some(v)) => Goal::Exactly(v),
            };
            if self.state.goals.get(knob) == Some(&goal) {
                continue;
            }
            let earlier = self.state.clone();
            self.state.goals.insert(knob.clone(), goal);
            let ours = self.state.set.get(knob).is_some_and(|v| same(knob, *v, current));
            // The setting to return to: the remembered one, unless the person has changed it since.
            let own = if ours { self.state.before.get(knob).copied().unwrap_or(current) } else { current };
            let target = match goal { Goal::Exactly(v) => v, Goal::AtMost(v) => own.min(v), Goal::Free => own };
            self.state.failed.retain(|k| k != knob);
            if target != own {
                self.state.before.insert(knob.clone(), own);
                self.state.set.insert(knob.clone(), target);
            }
            if save(&self.state).is_err() {
                self.state = earlier;
                return false; // without a note of the old settings nothing is changed
            }
            if target != current && !hands.turn(knob, target) {
                // The knob is still where it was, so what was noted about it before still holds.
                let goals = std::mem::take(&mut self.state.goals);
                self.state = State { goals, ..earlier };
                self.state.failed.retain(|k| k != knob);
                self.state.failed.push(knob.clone());
            } else if target == own {
                self.state.before.remove(knob);
                self.state.set.remove(knob);
            }
            save(&self.state).ok();
        }
        true
    }

    /// Puts back every setting that is still the way Powertide left it. False when one could not be, such as on a screen
    /// that is not connected now. Its note is kept for a later try.
    pub fn restore(&mut self, hands: &mut dyn Hands) -> bool {
        let now = hands.read();
        let mut left = Knobs::new();
        for (knob, before) in std::mem::take(&mut self.state.before) {
            let done = match now.get(&knob) {
                None => false,
                Some(v) if self.state.set.get(&knob).is_some_and(|s| same(&knob, *v, *s)) => hands.turn(&knob, before),
                Some(_) => true, // changed by hand since, so it is the person's own already
            };
            if !done {
                left.insert(knob, before);
            }
        }
        self.state.set.retain(|k, _| left.contains_key(k));
        self.state.failed.clear();
        self.state.before = left;
        self.state.goals.clear();
        self.state.before.is_empty()
    }
}

fn path() -> PathBuf { history::folder().join("control.json") }

/// An unreadable note counts as "off", the safe side.
pub fn load() -> State {
    fs::read_to_string(path()).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default()
}

pub fn save(s: &State) -> io::Result<()> {
    let (p, tmp) = (path(), path().with_extension("tmp"));
    history::make_folder()?;
    fs::write(&tmp, serde_json::to_string(s)?)?;
    fs::rename(tmp, p)
}

/// Whether the service that belongs to this state is alive.
pub fn running(s: &State) -> bool {
    s.pid != 0 && fs::read_link(format!("/proc/{}/exe", s.pid)).is_ok_and(|p| p.to_string_lossy().contains("/powertide"))
}

/// This computer, through its own services.
#[derive(Default)]
pub struct Computer { profiles: Vec<String>, screens: Vec<device::Screen>, displays: Vec<device::Display>, modes: Vec<device::Mode> }

impl Computer {
    fn look(&mut self) {
        self.profiles = device::profiles();
        (self.screens, self.modes) = device::screens_and_modes();
        self.displays = device::displays();
    }
}

fn started(cmd: &str, args: &[&str]) -> bool {
    Command::new(cmd).args(args).output().is_ok_and(|o| o.status.success())
}

impl Hands for Computer {
    fn read(&mut self) -> Knobs {
        self.look();
        let mut k = Knobs::new();
        if let Some(i) = device::profile_now().and_then(|p| PROFILES.iter().position(|n| *n == p)) {
            k.insert(PROFILE.into(), i as i64);
        }
        for s in self.screens.iter().filter(|s| s.rates.len() > 1) {
            if let Some(m) = self.modes.iter().find(|m| m.screen == s.name && m.current) {
                k.insert(format!("rate:{}", s.name), m.millihertz);
            }
        }
        k.extend(self.displays.iter().map(|d| (format!("brightness:{}", d.id), d.now)));
        k
    }

    fn value(&self, knob: &str, wish: &str) -> Option<i64> {
        match knob.split_once(':') {
            None => {
                let i = PROFILES.iter().position(|p| *p == wish)?;
                // Not every device has all three. The next calmer one is used, or else the first there is.
                let have = |i: &usize| self.profiles.iter().any(|p| p == PROFILES[*i]);
                (0..=i).rev().find(have).or_else(|| (0..3).find(have)).map(|i| i as i64)
            }
            Some(("rate", name)) => {
                let hz = self.screens.iter().find(|s| s.name == name)?.rate_for(wish)?;
                // Two rates can share a rounded number, such as 59.94 and 60. The one in use is kept.
                self.modes.iter().filter(|m| m.screen == name && m.hz() == hz).max_by_key(|m| (m.current, m.millihertz)).map(|m| m.millihertz)
            }
            Some((_, id)) => {
                let d = self.displays.iter().find(|d| d.id == id)?;
                // Never 0, which turns some screens off.
                Some((d.max * wish.parse::<i64>().ok()?.clamp(5, 100) / 100).max(1))
            }
        }
    }

    fn turn(&mut self, knob: &str, value: i64) -> bool {
        match knob.split_once(':') {
            None => {
                let Some(name) = usize::try_from(value).ok().and_then(|i| PROFILES.get(i)) else { return false };
                device::PROFILE_SERVICES.iter().any(|(bus, path)| started("busctl", &["--system", "set-property", bus, path, bus, "ActiveProfile", "s", name]))
                    && device::profile_now().as_deref() == Some(*name)
            }
            Some(("rate", name)) => {
                // Only a mode that the screen itself lists, at the size it shows now.
                let Some(m) = self.modes.iter().find(|m| m.screen == name && m.millihertz == value) else { return false };
                let safe = |t: &str| !t.is_empty() && t.bytes().all(|b| b.is_ascii_alphanumeric() || b"-_".contains(&b));
                if !safe(&m.screen) || !safe(&m.id) {
                    return false;
                }
                let old = self.modes.iter().find(|o| o.screen == name && o.current).map(|o| o.id.clone());
                let mode = |id: &str| started("kscreen-doctor", &[&format!("output.{name}.mode.{id}")]);
                mode(&m.id);
                let there = device::screens_and_modes().1.iter().any(|n| n.screen == name && n.current && n.millihertz == value);
                if !there {
                    old.map(|id| mode(&id));
                }
                there
            }
            Some((_, id)) => {
                let (to, path) = (value.to_string(), format!("/org/kde/ScreenBrightness/{id}"));
                // The 1 asks KDE not to show its brightness popup.
                started("busctl", &["--user", "call", "org.kde.ScreenBrightness", &path, "org.kde.ScreenBrightness.Display", "SetBrightness", "iu", &to, "1"])
            }
        }
    }
}

/// Settings that Powertide made and that something else has changed since.
pub fn changed(s: &State) -> Vec<String> {
    if s.set.is_empty() {
        return vec![];
    }
    let now = Computer::default().read();
    s.set.iter().filter(|(k, v)| now.get(*k).is_some_and(|n| !same(k, *n, **v))).map(|(k, _)| k.clone()).collect()
}

/// Starts or stops the background service, also for the next logins.
pub fn service(on: bool) -> bool {
    if on {
        // After several crashes systemd refuses to start it for a while. Someone asking for it is a fresh start.
        started("systemctl", &["--user", "reset-failed", "powertide.service"]);
    }
    started("systemctl", &["--user", if on { "enable" } else { "disable" }, "--now", "powertide.service"])
}
