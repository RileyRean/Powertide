//! Runs the program on invented devices of many kinds (example/devices).
use serde_json::Value;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

fn devices() -> PathBuf { Path::new(env!("CARGO_MANIFEST_DIR")).join("example/devices") }

fn ask(root: &Path, args: &[&str]) -> Value {
    let out = Command::new(env!("CARGO_BIN_EXE_powertide")).args(args).env("POWERTIDE_ROOT", root)
        .env("HOME", "/nonexistent").env_remove("XDG_CONFIG_HOME").env_remove("XDG_STATE_HOME").output().unwrap();
    assert!(out.status.success(), "{root:?} {args:?}: {}", String::from_utf8_lossy(&out.stderr));
    serde_json::from_slice(&out.stdout).unwrap()
}

fn check(name: &str) -> Value { ask(&devices().join(name), &["check", "--json"]) }

#[test]
fn every_device_gets_an_answer_to_every_question() {
    let mut count = 0;
    for d in fs::read_dir(devices()).unwrap().flatten() {
        for args in [&["check", "--json"][..], &["checkup"], &["status"], &["defaults"], &["report"], &["apps"]] {
            ask(&d.path(), args);
        }
        for f in ask(&d.path(), &["check", "--json"])["findings"].as_array().unwrap() {
            assert!(!f["detail"].as_str().unwrap().is_empty() && !f["title"].as_str().unwrap().is_empty(), "{f}");
        }
        count += 1;
    }
    assert!(count >= 6);
}

#[test]
fn two_batteries_count_as_one() {
    let d = check("two-battery-laptop");
    // 10% of 20 Wh and 90% of 60 Wh are 70% of 80 Wh. Only one of them is in use.
    assert_eq!((d["power"]["percent"].as_u64(), d["full_wh"].as_f64()), (Some(70), Some(80.0)));
    assert_eq!((d["power"]["discharging"].as_bool(), d["power"]["watts"].as_f64()), (Some(true), Some(7.5)));
    // The firmware backlight is preferred over the raw one next to it.
    assert_eq!(d["brightness_now"], 50);
}

#[test]
fn a_mouse_battery_does_not_make_a_desktop_a_laptop() {
    let d = check("desktop");
    assert_eq!((d["kind"].as_str(), d["power"]["has_battery"].as_bool(), d["power"]["on_ac"].as_bool()), (Some("desktop"), Some(false), Some(true)));
    let rules = ask(&devices().join("desktop"), &["defaults"]).to_string();
    assert!(!rules.contains("on_battery"));
    assert!(!ask(&devices().join("desktop"), &["checkup"]).to_string().contains("On battery"));
}

#[test]
fn a_laptop_that_charges_by_usb_c_knows_it_is_plugged_in() {
    let d = check("usb-c-laptop");
    assert_eq!((d["power"]["on_ac"].as_bool(), d["profile_problem"].as_str()), (Some(true), Some("tlp")));
    assert_eq!(d["screens"][0]["internal"], true);
}

#[test]
fn a_charging_battery_means_plugged_in() {
    let root = std::env::temp_dir().join(format!("powertide-charging-{}", std::process::id()));
    for (file, text) in [("AC/type", "Mains"), ("AC/online", "0"), ("BAT0/type", "Battery"), ("BAT0/status", "Charging"), ("BAT0/capacity", "50")] {
        let f = root.join("sys/class/power_supply").join(file);
        fs::create_dir_all(f.parent().unwrap()).unwrap();
        fs::write(f, text).unwrap();
    }
    assert_eq!(ask(&root, &["power"])["on_ac"], true);
    fs::remove_dir_all(root).unwrap();
}

fn copy(from: &Path, to: &Path) {
    fs::create_dir_all(to).unwrap();
    for e in fs::read_dir(from).unwrap().flatten() {
        if e.path().is_dir() { copy(&e.path(), &to.join(e.file_name())) } else { fs::copy(e.path(), to.join(e.file_name())).unwrap(); }
    }
}

#[test]
fn plugging_something_in_is_noticed() {
    let root = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("plugging");
    copy(&devices().join("virtual-machine"), &root);
    let seen = || ask(&root, &["status"])["signature"].as_str().unwrap().to_string();
    let _ = fs::remove_dir_all(root.join("sys/class/drm"));
    let _ = fs::remove_dir_all(root.join("usr"));
    let first = seen();
    assert_eq!(first, seen(), "nothing changed, so the signature stays");
    fs::create_dir_all(root.join("sys/class/drm/card0-HDMI-A-1")).unwrap();
    fs::write(root.join("sys/class/drm/card0-HDMI-A-1/status"), "connected\n").unwrap();
    let monitor = seen();
    assert_ne!(first, monitor);
    fs::create_dir_all(root.join("usr/share/dbus-1/system-services")).unwrap();
    fs::write(root.join("usr/share/dbus-1/system-services/net.hadess.PowerProfiles.service"), "").unwrap();
    assert_ne!(monitor, seen(), "the power profile service was installed");
}
