//! powertide. It reads the machine and reports what the rules would do. Only with full control on does it change settings,
//! see `control`.
use powertide::{apps, checkup, control, device, history, rules, scan, update};
use std::fs;
use std::io::{Read, Write};
use std::path::PathBuf;
use std::process::Command;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

const HELP: &str = "powertide - power rules for Kubuntu (changes no setting unless you turn full control on)
  powertide control <on|off> let the rules change settings, or stop and put the earlier settings back
  powertide check [--json]   what this device can do
  powertide checkup          what is good for the battery and what could be better, as JSON
  powertide report           battery and plugged-in use of the last 7 days, as JSON
  powertide sample           add one reading to the history (the tray popup does this)
  powertide clear-history    delete the history
  powertide power            battery reading as JSON
  powertide version          this version and a newer one, if known, as JSON
  powertide update-check     look for a new version now (installs nothing)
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
        Ok(s) => serde_json::from_str::<rules::Config>(&s).map(rules::Config::upgrade).map_err(|e| format!("{}: {e}", path.display())),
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

fn facts(cfg: &rules::Config, s: &mut scan::Scanner) -> (device::Power, rules::Facts) {
    let p = device::power();
    let r = s.scan();
    let f = rules::Facts {
        has_battery: p.has_battery, on_ac: p.on_ac, percent: p.percent, discharging: p.discharging,
        processes: r.processes, apps: r.apps, video: cfg.needs_video(p.has_battery && (!p.on_ac || p.discharging)) && device::screen_kept_on(), game: r.game, heavy: r.heavy, installer: r.installer,
        cpu: s.cpu_load(), minute_of_day: if cfg.needs_clock() { minute_of_day() } else { 0 },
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
    let mut e = rules::Engine::default();
    e.at_once = true;
    e.decide(cfg, f, 0)
}

/// One reading for the history. Two popups may both ask for it, so a second one right after is ignored.
fn sample() -> Result<(), String> {
    // A screen that was missing when full control was turned off gets its own setting back once it is there.
    let note = control::load();
    if !note.on && !note.before.is_empty() && note.waiting != device::signature() {
        put_back(false).ok();
    }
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
    let (_, mut f) = facts(&cfg, &mut scan::Scanner::default());
    f.cpu = cpu;
    let s = history::Sample {
        t, secs, ac: p.on_ac, pct: p.percent, watts: p.watts.filter(|_| p.discharging), cpu,
        bright: device::brightness_now(), apps: used, would: settle(&cfg, &f),
    };
    history::write(Some(&s), &new).map_err(|e| e.to_string())
}

fn control_status() -> serde_json::Value {
    let s = control::load();
    let running = s.on && control::running(&s);
    let changed = if running { control::changed(&s) } else { vec![] };
    serde_json::json!({ "on": s.on, "running": running, "failed": s.failed, "changed": changed })
}

fn switch(on: bool) -> Result<(), String> {
    if std::env::var_os("POWERTIDE_ROOT").is_some() {
        return Err("Sample devices can't be controlled.".into());
    }
    let mut s = control::load();
    s.on = on;
    if on {
        control::save(&s).map_err(|e| e.to_string())?;
        if control::service(true) {
            return Ok(());
        }
        switch(false).ok();
        return Err("The background service could not be started, so nothing was changed.".into());
    }
    control::service(false);
    put_back(false)
}

/// Returns every setting to what it was. `on` says whether control stays on for the next start of the service.
fn put_back(on: bool) -> Result<(), String> {
    let mut c = control::Controller::new(control::State { on, pid: 0, ..control::load() });
    let done = c.restore(&mut control::Computer::default());
    c.state.waiting = if done { String::new() } else { device::signature() };
    control::save(&c.state).map_err(|e| e.to_string())?;
    if done { Ok(()) } else { Err("Full control is off. One setting could not be put back yet, because its screen or service doesn't answer. Powertide tries again when that changes.".into()) }
}

/// Ends with this code to be started again, after an update replaced the program.
const RESTART: i32 = 75;

/// The background service. It looks at the charger and the rule file every two seconds and at everything else every six.
fn serve() -> Result<(), String> {
    let mut c = control::Controller::new(control::load());
    if !c.state.on || std::env::var_os("POWERTIDE_ROOT").is_some() {
        return Ok(());
    }
    c.state.pid = std::process::id();
    c.started_in(fs::read_to_string("/proc/sys/kernel/random/boot_id").unwrap_or_default().trim());
    control::save(&c.state).map_err(|e| e.to_string())?;
    let (mut hands, mut s, mut e, start) = (control::Computer::default(), scan::Scanner::default(), rules::Engine::default(), Instant::now());
    s.cpu_load();
    let changed = || fs::metadata(config_path()).and_then(|m| m.modified()).ok();
    let (mut seen, mut plugged, mut tick) = (changed(), device::power().on_ac, 0u32);
    // The settings are only read when the rules want something else or the hardware changed. Most of the time neither did.
    let mut last: Option<(rules::Decision, String)> = None;
    let mut tries = 0; // of changes that did not work, with a longer pause each time
    let mut next_try = 0;
    loop {
        if tick % 3 == 0 {
            // A damaged rule file changes nothing: the last settings stay until it can be read again.
            if let Ok(cfg) = load() {
                let d = e.decide(&cfg, &facts(&cfg, &mut s).1, start.elapsed().as_secs());
                let hardware = device::signature();
                if c.state.decision.as_ref() != Some(&d) {
                    c.state.decision = Some(d.clone());
                    control::save(&c.state).ok();
                }
                // Right after login some services answer a little later, so the first minute looks every time.
                let same = last.as_ref().is_some_and(|(old, h)| old.same_settings(&d) && *h == hardware);
                let time = start.elapsed().as_secs();
                let mut again = false;
                if !same {
                    (tries, next_try) = (0, time + 10);
                } else if !c.state.failed.is_empty() && tries < 5 && time >= next_try {
                    tries += 1;
                    next_try = time + (10 << tries);
                    c.retry();
                    again = true;
                }
                let settled = time > 60 && same && !again;
                if !settled && c.follow(&d, &mut hands, &mut |s| control::save(s)) {
                    last = Some((d, hardware));
                }
            }
        }
        std::thread::sleep(Duration::from_secs(2));
        tick += 1;
        if fs::read_link("/proc/self/exe").is_ok_and(|p| p.to_string_lossy().ends_with(" (deleted)")) {
            std::process::exit(RESTART);
        }
        let (ac, file) = (device::power().on_ac, changed());
        if ac != plugged {
            // KDE applies its own settings for the charger first.
            std::thread::sleep(Duration::from_secs(2));
            if let Ok(mut cfg) = load() {
                if cfg.auto_return && cfg.mode != "auto" {
                    cfg.mode = "auto".into();
                    save(&cfg)?;
                }
            }
        }
        if ac != plugged || file != seen {
            tick = 0;
        }
        (plugged, seen) = (ac, file);
    }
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
                let (p, f) = facts(&cfg, &mut s);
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
            let cfg = load()?;
            let (p, f) = facts(&cfg, &mut s);
            let service = control::load();
            let d = service.decision.clone().filter(|_| service.on && control::running(&service)).unwrap_or_else(|| settle(&cfg, &f));
            println!("{}", serde_json::json!({ "power": p, "brightness": device::brightness_now(), "profile": device::profile_now(), "decision": d, "mode": cfg.mode, "control": control_status(), "update": update::load().newer(), "cpu": f.cpu.round(), "signature": device::signature() }));
        }
        Some("checkup") => json(&checkup::run(&device::assess())),
        Some("report") => {
            let t = now();
            json(&history::report(&history::load(t.saturating_sub(7 * 86400)), t, device::full_wh(), &apps::installed()));
        }
        Some("sample") => {
            sample()?;
            // The popup asks for this once a minute, so automatic checks need no service of their own.
            if update::ready() && load().is_ok_and(|c| update::load().due(&c.updates, now())) {
                update::check(now()).ok();
            }
        }
        Some("clear-history") => history::clear(),
        Some("power") => json(&device::power()),
        Some("version") => {
            let f = update::load();
            json(&serde_json::json!({ "version": update::CURRENT, "ready": update::ready(), "update": f.newer(), "news": f.news, "checked": f.checked, "problem": if f.problem.is_empty() { update::install_problem() } else { f.problem.clone() }, "automatic": update::automatic() }));
        }
        // For the automatic installer, which runs as administrator and asks this as the person who turned it on.
        Some("update-interval") => println!("{}", update::interval(&load()?.updates).unwrap_or(0)),
        Some("update-check") => {
            if !update::ready() {
                return Err("Updates are not set up in this version yet.".into());
            }
            let f = update::check(now()).map_err(|e| e.to_string())?;
            if !f.problem.is_empty() {
                return Err(f.problem);
            }
        }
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
        Some("control") => match args.get(1).map(String::as_str) {
            Some("on") => switch(true)?,
            Some("off") => switch(false)?,
            // systemd calls this when the service ends. After a crash the earlier settings come back.
            Some("ended") if std::env::var("SERVICE_RESULT").is_ok_and(|r| r != "success") => put_back(control::load().on)?,
            Some("ended") => {}
            _ => return Err("control is one of: on, off".into()),
        },
        Some("serve") => serve()?,
        Some("rules") => println!("{}", serde_json::to_string_pretty(&load()?).unwrap()),
        Some("save") => {
            let mut text = String::new();
            std::io::stdin().take(1 << 20).read_to_string(&mut text).map_err(|e| e.to_string())?;
            save(&serde_json::from_str::<rules::Config>(&text).map_err(|e| e.to_string())?.upgrade())?;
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
