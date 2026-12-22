use powertide::{device, rules::*, scan};

fn laptop(on_ac: bool) -> Facts {
    Facts { has_battery: true, on_ac, percent: Some(80), discharging: !on_ac, ..Default::default() }
}

#[test]
fn battery_saves_at_once() {
    let d = Engine::default().decide(&starter(true), &laptop(false), 0);
    assert_eq!(d.profile.unwrap().value, "power-saver");
    assert_eq!(d.refresh.unwrap().value, "saver");
    assert_eq!(d.brightness.unwrap().value, "50");
}

#[test]
fn battery_saving_beats_a_game() {
    let (mut e, cfg) = (Engine::default(), starter(true));
    let f = Facts { game: Some("Hades.exe".into()), ..laptop(false) };
    for now in [0, 12, 100] {
        let d = e.decide(&cfg, &f, now);
        assert_eq!(d.profile.unwrap().value, "power-saver");
        assert_eq!(d.refresh.unwrap().value, "saver");
    }
}

#[test]
fn game_on_charger_starts_after_delay_and_holds() {
    let (mut e, cfg) = (Engine::default(), starter(true));
    let f = Facts { game: Some("Hades.exe".into()), ..laptop(true) };
    assert_eq!(e.decide(&cfg, &f, 0).profile.unwrap().value, "power-saver");
    let d = e.decide(&cfg, &f, 12);
    assert_eq!(d.profile.unwrap().value, "performance");
    assert_eq!(d.refresh.unwrap().value, "max");
    let f = laptop(true);
    assert_eq!(e.decide(&cfg, &f, 100).profile.unwrap().value, "performance");
    assert_eq!(e.decide(&cfg, &f, 200).profile.unwrap().value, "power-saver");
}

#[test]
fn scripts_count_under_their_own_name() {
    assert_eq!(scan::program("/usr/bin/python3\0/usr/bin/unattended-upgrade\0"), "unattended-upgrade");
    assert_eq!(scan::program("/usr/bin/python3\0-c\0"), "python3");
}

#[test]
fn a_mode_sets_everything_and_beats_rules() {
    let mut cfg = starter(true);
    for (mode, want) in [("silent", ["power-saver", "saver", "50"]), ("balanced", ["balanced", "normal", "100"]), ("turbo", ["performance", "max", "100"])] {
        cfg.mode = mode.into();
        let d = Engine::default().decide(&cfg, &laptop(false), 0);
        assert_eq!([d.profile, d.refresh, d.brightness].map(|s| s.unwrap().value), want);
    }
}

#[test]
fn an_app_rule_matches_the_app_or_the_program() {
    let c = |v: &str| Condition { kind: "app_running".into(), value: v.into() };
    let f = Facts { apps: vec!["org.kde.kate".into()], processes: vec!["blender".into()], ..Default::default() };
    assert!(holds(&c("app:org.kde.kate"), &f, false));
    assert!(!holds(&c("app:org.kde.kwrite"), &f, false));
    assert!(holds(&c("blender"), &f, false));
}

#[test]
fn rules_from_older_versions_still_load() {
    let c: Config = serde_json::from_str(r#"{"mode":"auto","rules":[{"name":"a","when":[{"kind":"always"}],"then":{"refresh":"60"}}]}"#).unwrap();
    assert!(c.auto_return && c.history && c.rules[0].enabled);
}

#[test]
fn desktop_gets_no_battery_rules() {
    assert!(starter(false).rules.iter().all(|r| !r.name.contains("attery")));
}

#[test]
fn cpu_threshold_does_not_flap() {
    let c = Condition { kind: "cpu_above".into(), value: "35".into() };
    let f = Facts { cpu: 30.0, ..Default::default() };
    assert!(!holds(&c, &f, false));
    assert!(holds(&c, &f, true));
}

#[test]
fn time_range_crosses_midnight() {
    let c = Condition { kind: "time_between".into(), value: "22:00-07:00".into() };
    assert!(holds(&c, &Facts { minute_of_day: 23 * 60, ..Default::default() }, false));
    assert!(!holds(&c, &Facts { minute_of_day: 12 * 60, ..Default::default() }, false));
}

#[test]
fn games_are_told_apart_from_proton() {
    assert!(scan::is_game("Z:\\home\\r\\.steam\\steamapps\\common\\Hades\\Hades.exe\0"));
    assert!(scan::is_game("/home/r/.steam/steamapps/common/Portal 2/portal2_linux\0"));
    assert!(!scan::is_game("/home/r/.steam/steamapps/common/Proton 9.0/files/bin/wineserver\0"));
    assert!(!scan::is_game("/usr/bin/kate\0"));
    assert_eq!(scan::cpu_ticks("1 (a b) S 1 1 1 0 -1 0 0 0 0 0 7 5 0 0"), Some(12));
}

#[test]
fn only_rates_at_the_current_resolution() {
    let s = device::parse_screens(r#"{"outputs":[{"name":"eDP-1","connected":true,"enabled":true,"currentModeId":"1","modes":[
      {"id":"1","refreshRate":165.0,"size":{"width":2560,"height":1600}},
      {"id":"2","refreshRate":60.0,"size":{"width":2560,"height":1600}},
      {"id":"3","refreshRate":30.0,"size":{"width":1280,"height":800}}]}]}"#);
    assert_eq!(s[0].rates, vec![60, 165]);
    assert_eq!(s[0].current_hz, 165);
}
