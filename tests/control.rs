//! Full control on an invented computer: what is changed, when, and that everything comes back.
use powertide::control::{Controller, Hands, Knobs, State};
use powertide::rules::{Decision, Setting};
use std::io;

#[derive(Default)]
struct Fake { knobs: Knobs, turned: Vec<(String, i64)>, stuck: bool }

impl Hands for Fake {
    fn read(&mut self) -> Knobs { self.knobs.clone() }
    fn turn(&mut self, knob: &str, value: i64) -> bool {
        self.turned.push((knob.into(), value));
        if !self.stuck { self.knobs.insert(knob.into(), value); }
        !self.stuck
    }
    fn value(&self, knob: &str, wish: &str) -> Option<i64> {
        match (knob.split(':').next()?, wish) {
            ("profile", w) => ["power-saver", "balanced", "performance"].iter().position(|p| *p == w).map(|i| i as i64),
            ("rate", "saver") => Some(48000),
            ("rate", _) => Some(60000),
            (_, w) => w.parse::<i64>().ok().map(|p| p * 100),
        }
    }
}

fn laptop() -> Fake {
    Fake { knobs: [("profile", 1), ("rate:eDP-1", 60000), ("brightness:display0", 8000)].map(|(k, v)| (k.to_string(), v)).into(), ..Default::default() }
}
fn want(profile: &str, refresh: &str, brightness: &str) -> Decision {
    let s = |v: &str| (!v.is_empty()).then(|| Setting { value: v.into(), because: "test".into() });
    Decision { profile: s(profile), refresh: s(refresh), brightness: s(brightness), active: vec![] }
}
fn follow(c: &mut Controller, d: &Decision, f: &mut Fake) { assert!(c.follow(d, f, &mut |_| Ok(()))) }

#[test]
fn unplugging_saves_and_switching_off_restores() {
    let (mut c, mut f, start) = (Controller::default(), laptop(), laptop().knobs);
    follow(&mut c, &want("power-saver", "saver", "50"), &mut f);
    assert_eq!(f.knobs.values().copied().collect::<Vec<_>>(), [5000, 0, 48000]);
    assert!(c.restore(&mut f));
    assert_eq!(f.knobs, start);
    assert!(c.state.set.is_empty() && c.state.before.is_empty());
}

#[test]
fn the_same_wish_is_carried_out_once() {
    let (mut c, mut f) = (Controller::default(), laptop());
    for _ in 0..5 { follow(&mut c, &want("power-saver", "saver", "50"), &mut f) }
    assert_eq!(f.turned.len(), 3);
}

#[test]
fn a_change_by_hand_stays_until_the_rules_want_something_else() {
    let (mut c, mut f) = (Controller::default(), laptop());
    follow(&mut c, &want("power-saver", "saver", "50"), &mut f);
    f.knobs.insert("profile".into(), 2);
    f.knobs.insert("brightness:display0".into(), 9000);
    follow(&mut c, &want("power-saver", "saver", "50"), &mut f);
    assert_eq!((f.knobs["profile"], f.knobs["brightness:display0"]), (2, 9000));
    // Switching off must not undo what the person chose themselves.
    assert!(c.restore(&mut f));
    assert_eq!((f.knobs["profile"], f.knobs["brightness:display0"], f.knobs["rate:eDP-1"]), (2, 9000, 60000));
}

#[test]
fn brightness_is_a_limit_and_comes_back() {
    let (mut c, mut f) = (Controller::default(), laptop());
    let b = |f: &Fake| f.knobs["brightness:display0"];
    follow(&mut c, &want("", "", "50"), &mut f);
    assert_eq!(b(&f), 5000);
    follow(&mut c, &want("", "", "30"), &mut f);
    assert_eq!(b(&f), 3000);
    follow(&mut c, &want("", "", "70"), &mut f);
    assert_eq!(b(&f), 7000);
    follow(&mut c, &want("", "normal", ""), &mut f);
    assert_eq!(b(&f), 8000);
    f.knobs.insert("brightness:display0".into(), 2000);
    follow(&mut c, &want("", "", "50"), &mut f);
    assert_eq!(b(&f), 2000, "a darker screen is never made brighter");
}

#[test]
fn old_settings_survive_a_restart_of_the_program() {
    let (mut c, mut f, start) = (Controller::default(), laptop(), laptop().knobs);
    let mut disk = String::new();
    c.follow(&want("power-saver", "saver", "50"), &mut f, &mut |s| { disk = serde_json::to_string(s)?; Ok(()) });
    let mut c = Controller::new(serde_json::from_str::<State>(&disk).unwrap());
    follow(&mut c, &want("performance", "max", "100"), &mut f);
    assert_eq!((f.knobs["profile"], f.knobs["brightness:display0"]), (2, 8000));
    c.restore(&mut f);
    assert_eq!(f.knobs, start);
}

#[test]
fn nothing_changes_when_the_old_settings_cannot_be_noted() {
    let (mut c, mut f) = (Controller::default(), laptop());
    c.follow(&want("power-saver", "saver", "50"), &mut f, &mut |_| Err(io::Error::other("disk full")));
    assert!(f.turned.is_empty());
}

#[test]
fn a_setting_that_does_not_follow_is_reported_and_left_alone() {
    let (mut c, mut f) = (Controller::default(), Fake { stuck: true, ..laptop() });
    for _ in 0..4 { follow(&mut c, &want("power-saver", "", ""), &mut f) }
    assert_eq!((f.turned.len(), c.state.failed.clone()), (1, vec!["profile".to_string()]));
    f.turned.clear();
    c.restore(&mut f);
    assert!(f.turned.is_empty(), "nothing was changed, so nothing is put back");
}

#[test]
fn a_screen_that_comes_back_is_set_again() {
    let (mut c, mut f) = (Controller::default(), laptop());
    let d = want("", "saver", "");
    follow(&mut c, &d, &mut f);
    f.knobs.remove("rate:eDP-1");
    follow(&mut c, &d, &mut f);
    f.knobs.insert("rate:eDP-1".into(), 60000);
    follow(&mut c, &d, &mut f);
    assert_eq!(f.knobs["rate:eDP-1"], 48000);
}

#[test]
fn the_own_setting_is_kept_when_a_later_change_fails() {
    for next in [want("performance", "", ""), want("", "", "")] {
        let (mut c, mut f) = (Controller::default(), laptop());
        follow(&mut c, &want("power-saver", "", ""), &mut f);
        f.stuck = true;
        follow(&mut c, &next, &mut f);
        f.stuck = false;
        assert!(c.restore(&mut f));
        assert_eq!(f.knobs["profile"], 1);
    }
}

#[test]
fn a_missing_screen_is_put_back_later() {
    let (mut c, mut f) = (Controller::default(), laptop());
    follow(&mut c, &want("", "saver", ""), &mut f);
    let rate = f.knobs.remove("rate:eDP-1").unwrap();
    assert!(!c.restore(&mut f), "it can't say that all is back");
    f.knobs.insert("rate:eDP-1".into(), rate);
    assert!(c.restore(&mut f));
    assert_eq!(f.knobs["rate:eDP-1"], 60000);
}

#[test]
fn a_change_by_hand_survives_a_restart_of_the_service() {
    let (mut c, mut f) = (Controller::default(), laptop());
    follow(&mut c, &want("power-saver", "", ""), &mut f);
    f.knobs.insert("profile".into(), 2);
    let mut c = Controller::new(serde_json::from_str(&serde_json::to_string(&c.state).unwrap()).unwrap());
    follow(&mut c, &want("power-saver", "", ""), &mut f);
    assert_eq!(f.knobs["profile"], 2);
}

#[test]
fn after_a_reboot_the_rules_are_applied_again() {
    let (mut c, mut f) = (Controller::default(), laptop());
    c.started_in("one");
    follow(&mut c, &want("power-saver", "", ""), &mut f);
    f.knobs.insert("profile".into(), 1); // the profile service started with its own default
    c.started_in("one");
    follow(&mut c, &want("power-saver", "", ""), &mut f);
    assert_eq!(f.knobs["profile"], 1);
    c.started_in("two");
    follow(&mut c, &want("power-saver", "", ""), &mut f);
    assert_eq!(f.knobs["profile"], 0);
}

#[test]
fn a_failed_change_can_be_tried_again() {
    let (mut c, mut f) = (Controller::default(), Fake { stuck: true, ..laptop() });
    follow(&mut c, &want("power-saver", "", ""), &mut f);
    f.stuck = false;
    c.retry();
    follow(&mut c, &want("power-saver", "", ""), &mut f);
    assert_eq!((f.knobs["profile"], c.state.failed.len()), (0, 0));
}
