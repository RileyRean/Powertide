//! Cases taken from what a real Dell laptop on Kubuntu 26.04 reports.
use powertide::device::{edid_name, parse_active, parse_dimmable, parse_profiles, parse_screens, saver_rate, Dimmable};

#[test]
fn profiles_come_from_the_dbus_answer() {
    let text = r#"aa{sv} 2 2 "Profile" s "power-saver" "Driver" s "tuned" 2 "Profile" s "balanced" "Driver" s "tuned""#;
    assert_eq!(parse_profiles(text), ["power-saver", "balanced"]);
    assert!(parse_profiles("").is_empty());
}

#[test]
fn active_profile_comes_from_the_dbus_answer() {
    assert_eq!(parse_active("s \"power-saver\"\n").as_deref(), Some("power-saver"));
    assert_eq!(parse_active("s \"\""), None);
    assert_eq!(parse_active(""), None);
}

#[test]
fn panel_with_48_and_60_hz() {
    let json = r#"{"outputs":[{"name":"eDP-1","connected":true,"enabled":true,"currentModeId":"1","modes":[
      {"id":"1","refreshRate":60.0019,"size":{"width":1920,"height":1080}},
      {"id":"2","refreshRate":48.0009,"size":{"width":1920,"height":1080}},
      {"id":"3","refreshRate":59.895,"size":{"width":1280,"height":1024}}]}]}"#;
    let screens = parse_screens(json);
    assert_eq!(screens[0].rates, [48, 60]);
    assert_eq!(screens[0].current_hz, 60);
}

#[test]
fn brightness_comes_from_the_kde_answer() {
    assert_eq!(parse_dimmable("s \"Built-in Screen\"\ni 4500\ni 10000\n"), Some(Dimmable { label: "Built-in Screen".into(), percent: 45 }));
    assert_eq!(parse_dimmable("s \"Odd\"\ni 0\ni 0\n"), None);
    assert_eq!(parse_dimmable(""), None);
}

#[test]
fn every_screen_gets_its_own_battery_rate() {
    let json = r#"{"outputs":[
      {"name":"eDP-1","connected":true,"enabled":true,"currentModeId":"1","modes":[
        {"id":"1","refreshRate":165.0,"size":{"width":2560,"height":1600}},{"id":"2","refreshRate":60.0,"size":{"width":2560,"height":1600}}]},
      {"name":"HDMI-A-1","connected":true,"enabled":true,"currentModeId":"1","modes":[
        {"id":"1","refreshRate":59.94,"size":{"width":3840,"height":2160}},{"id":"2","refreshRate":30.0,"size":{"width":3840,"height":2160}}]},
      {"name":"DP-2","connected":true,"enabled":false,"currentModeId":"1","modes":[{"id":"1","refreshRate":60.0,"size":{"width":800,"height":600}}]}]}"#;
    let s = parse_screens(json);
    assert_eq!(s.len(), 2, "a screen that is off has nothing to switch");
    assert_eq!((s[0].internal, s[0].saver_hz), (true, 60));
    // 30 Hz is offered but never picked, because it looks choppy.
    assert_eq!((s[1].internal, s[1].saver_hz, s[1].current_hz), (false, 60, 60));
}

#[test]
fn battery_rate_fits_any_panel() {
    for (rates, best) in [(vec![60], 60), (vec![48, 60], 48), (vec![40, 60, 90], 60), (vec![60, 120], 60), (vec![120], 120), (vec![48, 144], 48), (vec![30], 30), (vec![], 0)] {
        assert_eq!(saver_rate(&rates), best, "{rates:?}");
    }
}

#[test]
fn monitor_name_is_read_from_edid() {
    let mut edid = vec![0u8; 128];
    edid[72..77].copy_from_slice(&[0, 0, 0, 0xFC, 0]);
    edid[77..90].copy_from_slice(b"DELL U2720Q\n ");
    assert_eq!(edid_name(&edid).as_deref(), Some("DELL U2720Q"));
    assert_eq!(edid_name(&[0; 128]), None);
    assert_eq!(edid_name(&[1, 2, 3]), None);
}

