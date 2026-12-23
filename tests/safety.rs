//! The preview must not be able to change a power, screen or brightness setting.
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
        r#"output("kscreen-doctor", &["-j"])"#, r#"output("busctl", &["--system", "get-property", name, path, name, "Profiles"])"#,
        r#"output("busctl", &["--user", "get-property", NAME, "#];
    for (file, text) in sources("src", ".rs") {
        for line in text.lines().filter(|l| l.contains("Command::new(") || (l.contains("output(\"") && !l.contains("fn "))) {
            assert!(allowed.iter().any(|a| line.contains(a)), "{file}: {line}");
        }
    }
}

#[test]
fn files_are_written_only_by_the_rule_list_and_the_history() {
    for (file, text) in sources("src", ".rs") {
        let writes = ["fs::write(", "OpenOptions", "File::create", "fs::rename(", "fs::remove_file("].iter().any(|w| text.contains(w));
        assert!(!writes || file.ends_with("main.rs") || file.ends_with("history.rs"), "{file} writes files");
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
