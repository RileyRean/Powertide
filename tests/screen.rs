//! Dynamic Hz.
use powertide::rules::{starter, Config, Engine, Facts};

fn rate(e: &mut Engine, c: &Config, f: &Facts, now: u64) -> Option<String> { e.decide(c, f, now).refresh.map(|s| s.value) }

#[test]
fn each_situation_has_its_rate() {
    let c = starter(true);
    let battery = Facts { has_battery: true, ..Default::default() };
    let plugged = Facts { on_ac: true, ..battery.clone() };
    let game = Some("game".to_string());
    for (f, want) in [
        (battery.clone(), "saver"),
        (Facts { video: true, ..battery.clone() }, "60"),
        (Facts { game: game.clone(), video: true, ..battery.clone() }, "saver"), // saving wins on battery
        (Facts { discharging: true, ..plugged.clone() }, "saver"),                // a charger that is too weak
        (plugged.clone(), "normal"),
        (Facts { video: true, ..plugged.clone() }, "normal"),
        (Facts { game: game.clone(), ..plugged.clone() }, "max"),
        (Facts { on_ac: true, ..Default::default() }, "normal"),
    ] {
        let mut e = Engine::default();
        e.at_once = true;
        assert_eq!(rate(&mut e, &c, &f, 0).as_deref(), Some(want), "{f:?}");
    }
}

#[test]
fn a_short_video_or_a_pause_does_not_blink_the_screen() {
    let (c, mut e) = (starter(true), Engine::default());
    let still = Facts { has_battery: true, ..Default::default() };
    let video = Facts { video: true, ..still.clone() };
    let mut at = |f: &Facts, t| rate(&mut e, &c, f, t).unwrap();
    assert_eq!(at(&video, 0), "saver");
    assert_eq!(at(&video, 6), "60");
    assert_eq!(at(&still, 40), "60");
    assert_eq!(at(&video, 50), "60");
    assert_eq!(at(&still, 120), "saver");
    // Saving starts at once on battery.
    assert_eq!(at(&Facts { on_ac: true, ..still.clone() }, 200), "normal");
    assert_eq!(at(&still, 201), "saver");
}

#[test]
fn off_leaves_the_screen_alone_except_for_rules_that_name_a_rate() {
    let mut c = starter(true);
    c.hz.as_mut().unwrap().on = false;
    let f = Facts { has_battery: true, ..Default::default() };
    for mode in ["auto", "silent", "turbo"] {
        c.mode = mode.into();
        assert_eq!(rate(&mut Engine::default(), &c, &f, 0), None);
    }
    c.mode = "auto".into();
    c.rules[0].then.refresh = Some("48".into());
    assert_eq!(rate(&mut Engine::default(), &c, &f, 0).as_deref(), Some("48"));
    c.hz.as_mut().unwrap().on = true;
    assert_eq!(rate(&mut Engine::default(), &c, &f, 0).as_deref(), Some("48"));
}

#[test]
fn older_rule_files_move_to_dynamic_hz() {
    let old = r#"{"mode":"auto","rules":[
      {"name":"On battery","when":[{"kind":"on_battery"}],"then":{"profile":"power-saver","refresh":"saver","brightness":50}},
      {"name":"Mine","when":[{"kind":"on_ac"}],"then":{"refresh":"60"}},
      {"name":"Otherwise","when":[{"kind":"always"}],"then":{"refresh":"max"}}]}"#;
    let c = serde_json::from_str::<Config>(old).unwrap().upgrade();
    let rates: Vec<_> = c.rules.iter().map(|r| r.then.refresh.as_deref()).collect();
    assert_eq!(rates, [None, Some("60"), Some("max")]); // changed or own rules keep theirs
    assert!(c.hz.as_ref().unwrap().on);
    let off = Config { hz: Some(powertide::rules::Hz { on: false, ..Default::default() }), ..c };
    assert!(!off.upgrade().hz.unwrap().on);
}

#[test]
fn video_is_only_looked_for_when_it_matters() {
    let mut c = starter(true);
    assert!(c.needs_video(true) && !c.needs_video(false));
    c.hz.as_mut().unwrap().battery_video = "saver".into();
    assert!(!c.needs_video(true));
}
