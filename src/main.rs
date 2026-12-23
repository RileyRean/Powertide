//! powertide, first preview. It reads the machine and reports what the rules would do. It changes no setting.
use powertide::{apps, checkup, device, history, rules, scan};
use std::fs;
use std::io::{Read, Write};
use std::path::PathBuf;
use std::process::Command;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

const HELP: &str = "powertide - preview, dry run only (changes no setting)
  powertide check [--json]   what this device can do
  powertide checkup          what is good for the battery and what could be better, as JSON
  powertide report           battery and plugged-in use of the last 7 days, as JSON
  powertide sample           add one reading to the history (the tray popup does this)
  powertide clear-history    delete the history
  powertide power            battery reading as JSON
  powertide apps             installed apps as JSON
  powertide watch            print what the rules would do, until Ctrl+C
  powertide status           one reading as JSON
  powertide mode <name>      auto, silent, balanced or turbo
  powertide rules            the current rules as JSON
  powertide defaults         the starter rules as JSON
  powertide save             read new rules (JSON) from standard input
  powertide reset            go back to the starter rules";

fn config_path() -> PathBuf {
    config_dir().join("powertide/rules.json")
}

fn config_dir() -> PathBuf {
    std::env::var_os("XDG_CONFIG_HOME").map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(std::env::var_os("HOME").unwrap_or_default()).join(".config"))
}

/// A damaged file is reported, never silently replaced.
fn load() -> Result<rules::Config, String> {
    // Rules made while the app was called kpower are kept: read here, written to the new place on the next save.
    let old = config_dir().join("kpower/rules.json");
    let path = if !config_path().exists() && old.exists() { old } else { config_path() };
    match fs::read_to_string(&path) {
        Ok(s) => serde_json::from_str(&s).map_err(|e| format!("{}: {e}", path.display())),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(rules::starter(device::power().has_battery)),
        Err(e) => Err(e.to_string()),
    }
}

fn save(c: &rules::Config) -> Result<(), String> {
    let p = config_path();
    let tmp = p.with_extension("tmp");
    fs::create_dir_all(p.parent().unwrap()).map_err(|e| e.to_string())?;
    fs::write(&tmp, serde_json::to_string_pretty(c).unwrap()).map_err(|e| e.to_string())?;
    fs::rename(tmp, p).map_err(|e| e.to_string())
}

fn minute_of_day() -> u32 {
    let out = Command::new("date").arg("+%H %M").output().ok();
    let s = out.map(|o| String::from_utf8_lossy(&o.stdout).into_owned()).unwrap_or_default();
    let v: Vec<u32> = s.split_whitespace().filter_map(|x| x.parse().ok()).collect();
    if v.len() == 2 { v[0] * 60 + v[1] } else { 0 }
}

fn facts(s: &mut scan::Scanner) -> (device::Power, rules::Facts) {
    let p = device::power();
    let r = s.scan();
    let f = rules::Facts {
        has_battery: p.has_battery, on_ac: p.on_ac, percent: p.percent, discharging: p.discharging,
        processes: r.processes, apps: r.apps, game: r.game, heavy: r.heavy, installer: r.installer,
        cpu: s.cpu_load(), minute_of_day: minute_of_day(),
    };
    (p, f)
}

fn now() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

fn json(v: &impl serde::Serialize) {
    println!("{}", serde_json::to_string(v).unwrap());
}

/// Where the rules would settle, from one reading. It has no past, so start delays are skipped.
fn settle(cfg: &rules::Config, f: &rules::Facts) -> rules::Decision {
    let mut cfg = cfg.clone();
    cfg.rules.iter_mut().for_each(|r| r.after = 0);
    rules::Engine::default().decide(&cfg, f, 0)
}

/// One reading for the history. Two popups may both ask for it, so a second one right after is ignored.
fn sample() -> Result<(), String> {
    let mut cfg = load()?;
    let (last, t, p) = (history::read_last(), now(), device::power());
    let replugged = last.as_ref().is_some_and(|l| l.ac != p.on_ac);
    if !replugged && last.as_ref().is_some_and(|l| t.saturating_sub(l.t) < 20) {
        return Ok(());
    }
    if replugged && cfg.auto_return && cfg.mode != "auto" {
        cfg.mode = "auto".into();
        save(&cfg)?;
    }
    if !cfg.history {
        return history::write(None, &history::Last::bare(t, p.on_ac)).map_err(|e| e.to_string());
    }
    let secs = history::interval(last.as_ref(), t);
    let (new, cpu, mut used) = history::usage(last.as_ref(), t, p.on_ac);
    if secs == 0 {
        used.clear();
    }
    let (_, mut f) = facts(&mut scan::Scanner::default());
    f.cpu = cpu;
    let s = history::Sample {
        t, secs, ac: p.on_ac, pct: p.percent, watts: p.watts.filter(|_| p.discharging), cpu,
        bright: device::brightness_now(), apps: used, would: settle(&cfg, &f),
    };
    history::write(Some(&s), &new).map_err(|e| e.to_string())
}

fn describe(d: &rules::Decision) -> String {
    let mut v = vec![];
    for (name, s, unit) in [("profile", &d.profile, ""), ("refresh", &d.refresh, ""), ("brightness at most", &d.brightness, "%")] {
        if let Some(s) = s {
            v.push(format!("{name} {}{unit} ({})", s.value, s.because));
        }
    }
    v.join(", ")
}

fn run(args: &[String]) -> Result<(), String> {
    match args.first().map(String::as_str) {
        Some("check") => {
            let d = device::assess();
            if args.iter().any(|a| a == "--json") {
                println!("{}", serde_json::to_string_pretty(&d).unwrap());
            } else {
                println!("{} {} ({})\n", d.vendor, d.model, d.kind);
                for f in &d.findings {
                    println!("  [{}] {}: {}", match f.state.as_str() { "yes" => "x", "info" => "i", _ => " " }, f.title, f.detail);
                }
                println!("\nThis check only reads. No setting was changed.");
            }
        }
        Some("watch") => {
            let (mut s, mut e, start) = (scan::Scanner::default(), rules::Engine::default(), Instant::now());
            let mut last = String::new();
            println!("DRY RUN: showing what would happen. Nothing is changed. Ctrl+C to stop.");
            loop {
                let cfg = load()?;
                let (p, f) = facts(&mut s);
                let text = describe(&e.decide(&cfg, &f, start.elapsed().as_secs()));
                if !text.is_empty() && text != last {
                    let watts = p.watts.map(|w| format!(", drain {w:.1} W")).unwrap_or_default();
                    println!("[{:>5}s] {}{watts} -> would set {text}", start.elapsed().as_secs(), if p.on_ac { "charger" } else { "battery" });
                    last = text;
                }
                std::thread::sleep(Duration::from_secs(if p.on_ac { 3 } else { 6 }));
            }
        }
        Some("status") => {
            let mut s = scan::Scanner::default();
            s.cpu_load();
            s.scan(); // an installer counts only when a second look shows it working
            std::thread::sleep(Duration::from_millis(600));
            let (p, f) = facts(&mut s);
            let cfg = load()?;
            let d = settle(&cfg, &f);
            println!("{}", serde_json::json!({ "power": p, "brightness": device::brightness_now(), "decision": d, "mode": cfg.mode, "cpu": f.cpu.round(), "signature": device::signature() }));
        }
        Some("checkup") => json(&checkup::run(&device::assess())),
        Some("report") => {
            let t = now();
            json(&history::report(&history::load(t.saturating_sub(7 * 86400)), t, device::full_wh(), &apps::installed()));
        }
        Some("sample") => sample()?,
        Some("clear-history") => history::clear(),
        Some("power") => json(&device::power()),
        Some("apps") => json(&apps::installed()),
        Some("mode") => {
            let mode = args.get(1).map(String::as_str).unwrap_or_default();
            if !["auto", "silent", "balanced", "turbo"].contains(&mode) {
                return Err("mode is one of: auto, silent, balanced, turbo".into());
            }
            let mut c = load()?;
            c.mode = mode.into();
            save(&c)?;
        }
        Some("rules") => println!("{}", serde_json::to_string_pretty(&load()?).unwrap()),
        Some("save") => {
            let mut text = String::new();
            std::io::stdin().take(1 << 20).read_to_string(&mut text).map_err(|e| e.to_string())?;
            save(&serde_json::from_str(&text).map_err(|e| e.to_string())?)?;
        }
        Some("defaults") => println!("{}", serde_json::to_string_pretty(&rules::starter(device::power().has_battery)).unwrap()),
        Some("reset") => save(&rules::starter(device::power().has_battery))?,
        _ => println!("{HELP}"),
    }
    std::io::stdout().flush().ok();
    Ok(())
}

fn main() {
    if let Err(e) = run(&std::env::args().skip(1).collect::<Vec<_>>()) {
        eprintln!("powertide: {e}");
        std::process::exit(1);
    }
}
