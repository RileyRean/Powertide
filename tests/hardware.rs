//! Cases taken from what a real Dell laptop on Kubuntu 26.04 reports.
use powertide::device::{parse_profiles, parse_screens};

#[test]
fn profiles_come_from_the_dbus_answer() {
    let text = r#"aa{sv} 2 2 "Profile" s "power-saver" "Driver" s "tuned" 2 "Profile" s "balanced" "Driver" s "tuned""#;
    assert_eq!(parse_profiles(text), ["power-saver", "balanced"]);
    assert!(parse_profiles("").is_empty());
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
