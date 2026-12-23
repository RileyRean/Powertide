//! Only `control` may change a power, screen or brightness setting, and only with full control on.
use std::fs;

fn sources(dir: &str, ending: &str) -> Vec<(String, String)> {
    let mut v = vec![];
    for e in fs::read_dir(dir).unwrap().flatten() {
        let p = e.path();
        if p.to_str().unwrap().ends_with(ending) {
            v.push((p.display().to_string(), fs::read_to_string(&p).unwrap()));
        }
    }
    assert!(!v.is_empty());
    v
}

#[test]
fn only_reading_programs_are_started() {
    let allowed = [r#"Command::new("date").arg("+%H %M")"#, "Command::new(cmd).args(args)",
        r#"output("kscreen-doctor", &["-j"])"#, r#"output("busctl", &["--system", "get-property", name, path, name, what])"#,
        r#"output("busctl", &["--user", "get-property", NAME, "#,
        r#"output("busctl", &["--user", "--timeout=2", "call", NAME, "/org/kde/Solid/PowerManagement/PolicyAgent", NAME, "HasInhibition""#,
        "Command::new(cmd).args(options"];
    for (file, text) in sources("src", ".rs").into_iter().filter(|(f, _)| !f.ends_with("control.rs")) {
        for line in text.lines().filter(|l| l.contains("Command::new(") || (l.contains("output(\"") && !l.contains("fn "))) {
            assert!(allowed.iter().any(|a| line.contains(a)), "{file}: {line}");
        }
    }
}

#[test]
fn files_are_written_only_by_the_rule_list_and_the_history() {
    for (file, text) in sources("src", ".rs") {
        let writes = ["fs::write(", "OpenOptions", "File::create", "fs::rename(", "fs::remove_file("].iter().any(|w| text.contains(w));
        assert!(!writes || file.ends_with("main.rs") || file.ends_with("control.rs") || file.ends_with("history.rs") || file.ends_with("update.rs"), "{file} writes files");
    }
}

#[test]
fn our_screens_start_only_powertide() {
    let mut own = sources("kcm/ui", ".qml");
    own.extend(sources("shared", ".qml"));
    own.extend(sources("battery/contents/ui", ".qml").into_iter().filter(|(f, _)| f.contains("Powertide")));
    for (file, text) in own {
        for bad in ["kscreen-doctor", "powerprofilesctl", "busctl", "qdbus", "pkexec", "setProfile", "/sys/"] {
            assert!(!text.contains(bad), "{file} mentions {bad}");
        }
    }
}

#[test]
fn control_uses_only_these_commands() {
    let text = fs::read_to_string("src/control.rs").unwrap();
    let used: Vec<&str> = text.lines().filter(|l| l.contains("started(\"")).collect();
    assert_eq!(used.len(), 5);
    for line in used {
        assert!(["\"set-property\", bus, path, bus, \"ActiveProfile\"", "\"kscreen-doctor\", &[&format!(\"output.{name}.mode.{id}\")]", "\"SetBrightness\", \"iu\"", "\"powertide.service\""]
            .iter().any(|a| line.contains(a)), "{line}");
    }
    assert_eq!(text.matches("Command::new(").count(), 1);
}

#[test]
fn control_is_off_unless_someone_turned_it_on() {
    assert!(!powertide::control::State::default().on);
    let dir = std::env::temp_dir().join(format!("powertide-off-{}", std::process::id()));
    let run = |args: &[&str]| std::process::Command::new(env!("CARGO_BIN_EXE_powertide")).args(args).env("HOME", &dir)
        .env("XDG_STATE_HOME", &dir).env("XDG_CONFIG_HOME", &dir).output().unwrap();
    // The service ends at once instead of taking over.
    assert!(run(&["serve"]).status.success());
    assert!(!dir.join("powertide/control.json").exists());
}
