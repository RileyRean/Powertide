use powertide::{apps, device, history::*, rules::Decision};
use std::collections::BTreeMap;

fn sample(t: u64, ac: bool, watts: Option<f64>, app: &str) -> Sample {
    Sample { t, secs: 60, ac, pct: Some(80), watts, cpu: 10.0, bright: Some(50), apps: BTreeMap::from([(app.to_string(), 3.0)]), would: Decision::default() }
}

#[test]
fn battery_and_plugged_in_are_kept_apart() {
    let now = 1_000_000;
    let mut v: Vec<Sample> = (0..20).map(|i| sample(now - 3600 + i * 60, false, Some(if i < 10 { 8.0 } else { 12.0 }), "a")).collect();
    v.extend((20..40).map(|i| sample(now - 3600 + i * 60, true, None, "b")));
    let known = [apps::App { id: "a".into(), name: "App A".into(), icon: "a".into() }];
    let r = report(&v, now, Some(50.0), &known);
    assert_eq!(r.battery.watts, Some(10.0));
    assert_eq!(r.full_hours, Some(5.0));
    assert_eq!(r.battery.apps[0].name, "App A");
    assert_eq!(r.plugged.watts, None);
    assert_eq!(r.plugged.apps[0].name, "b");
    assert_eq!(r.day.len(), 48);
    assert_eq!(r.events.len(), 1);
    assert!(r.events[0].plug && r.events[0].ac);
}

#[test]
fn a_few_minutes_do_not_give_a_battery_time() {
    let v: Vec<Sample> = (0..5).map(|i| sample(1_000_000 + i * 60, false, Some(8.0), "a")).collect();
    assert_eq!(report(&v, 1_000_300, Some(50.0), &[]).full_hours, None);
    assert!(report(&[], 1_000_300, Some(50.0), &[]).battery.watts.is_none());
}

#[test]
fn time_asleep_does_not_count() {
    let last = Last::bare(1000, false);
    assert_eq!(interval(Some(&last), 1060), 60);
    assert_eq!(interval(Some(&last), 9000), 0);
    assert_eq!(interval(None, 9000), 0);
}

#[test]
fn processes_are_traced_to_their_app() {
    let id = |s: &str| apps::app_id(&format!("0::/user.slice/user-1000.slice/user@1000.service/app.slice/{s}\n"));
    assert_eq!(id("app-org.kde.kate-4242.scope").as_deref(), Some("org.kde.kate"));
    assert_eq!(id("app-org.kde.konsole@3f2a.service").as_deref(), Some("org.kde.konsole"));
    assert_eq!(id("app-flatpak-org.gimp.GIMP-77.scope").as_deref(), Some("org.gimp.GIMP"));
    assert_eq!(id("app-google\\x2dchrome-9.scope").as_deref(), Some("google-chrome"));
    assert_eq!(id("snap.firefox.firefox-6f1c2d3e-1111-2222-3333-444455556666.scope").as_deref(), Some("firefox_firefox"));
    assert_eq!(id("dbus.service"), None);
    assert_eq!(apps::group("0::/user.slice/user@1000.service/session.slice/plasma-plasmashell.service"), "desktop");
    assert_eq!(apps::group("0::/system.slice/cups.service"), "system");
}

#[test]
fn hidden_entries_are_not_offered() {
    let d = |extra: &str| apps::parse_desktop("x", &format!("[Desktop Entry]\nType=Application\nName=X\nIcon=i\n{extra}\n[Desktop Action new]\nName=Other\n"));
    assert_eq!(d("").unwrap().name, "X");
    assert!(d("NoDisplay=true").is_none());
}

#[test]
fn saver_rate_suits_the_screen() {
    assert_eq!(device::saver_rate(&[48, 60]), 48);
    assert_eq!(device::saver_rate(&[60, 165]), 60);
    assert_eq!(device::saver_rate(&[30, 60]), 60);
    assert_eq!(device::saver_rate(&[60]), 60);
}
