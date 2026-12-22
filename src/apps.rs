//! Installed apps, and which app a running process belongs to. Reads only.
use crate::device::root;
use serde::Serialize;
use std::collections::BTreeMap;
use std::path::PathBuf;

#[derive(Clone, Debug, Default, Serialize, PartialEq)]
pub struct App {
    /// Name of the .desktop file without its ending, such as "org.kde.kate".
    pub id: String,
    pub name: String,
    pub icon: String,
}

fn folders() -> Vec<PathBuf> {
    if std::env::var_os("POWERTIDE_ROOT").is_some() {
        return vec![root().join("usr/share/applications")];
    }
    let home = PathBuf::from(std::env::var_os("HOME").unwrap_or_default());
    let mut v = vec![
        std::env::var_os("XDG_DATA_HOME").map(PathBuf::from).unwrap_or_else(|| home.join(".local/share")).join("applications"),
        home.join(".local/share/flatpak/exports/share/applications"),
        "/var/lib/flatpak/exports/share/applications".into(),
        "/var/lib/snapd/desktop/applications".into(),
    ];
    let shared = std::env::var("XDG_DATA_DIRS").unwrap_or_else(|_| "/usr/local/share:/usr/share".into());
    v.extend(shared.split(':').filter(|s| s.starts_with('/')).map(|s| PathBuf::from(s).join("applications")));
    v
}

/// Reads the main section of a .desktop file. Hidden entries and entries that are not apps give None.
pub fn parse_desktop(id: &str, text: &str) -> Option<App> {
    let mut app = App { id: id.into(), ..Default::default() };
    let mut is_app = false;
    for line in text.lines().skip_while(|l| l.trim() != "[Desktop Entry]").skip(1).take_while(|l| !l.starts_with('[')) {
        let Some((key, value)) = line.split_once('=') else { continue };
        let value = value.trim();
        match key.trim() {
            "Type" => is_app = value == "Application",
            "Name" => app.name = value.into(),
            "Icon" => app.icon = value.into(),
            "NoDisplay" | "Hidden" if value == "true" => return None,
            _ => {}
        }
    }
    (is_app && !app.name.is_empty()).then_some(app)
}

/// All apps a person can start, sorted by name. The first folder that has an app wins.
pub fn installed() -> Vec<App> {
    let mut found: BTreeMap<String, Option<App>> = BTreeMap::new();
    for folder in folders() {
        for file in std::fs::read_dir(folder).into_iter().flatten().flatten() {
            let path = file.path();
            if path.extension().and_then(|e| e.to_str()) != Some("desktop") {
                continue;
            }
            let Some(id) = path.file_stem().and_then(|s| s.to_str()) else { continue };
            if !found.contains_key(id) {
                let app = std::fs::read_to_string(&path).ok().and_then(|t| parse_desktop(id, &t));
                found.insert(id.into(), app);
            }
        }
    }
    let mut v: Vec<App> = found.into_values().flatten().collect();
    v.sort_by_key(|a| a.name.to_lowercase());
    v
}

/// The app a process belongs to. Plasma starts every app in a control group named after its .desktop file:
/// `app-org.kde.kate-4242.scope`, `app-firefox@1f2e.service`, `app-flatpak-org.gimp.GIMP-77.scope`,
/// `snap.firefox.firefox-<uuid>.scope`.
pub fn app_id(cgroup: &str) -> Option<String> {
    let path = cgroup.lines().next()?.rsplit("::").next()?;
    path.rsplit('/').find_map(|part| {
        let (unit, scope) = match part.strip_suffix(".scope") {
            Some(u) => (u, true),
            None => (part.strip_suffix(".service")?, false),
        };
        if let Some(rest) = unit.strip_prefix("snap.") {
            let mut names = rest.splitn(2, '.');
            let (snap, app) = (names.next()?, names.next()?);
            // The random part is a UUID: five groups joined by dashes.
            let app = if scope { app.rsplitn(6, '-').nth(5).unwrap_or(app) } else { app };
            return Some(format!("{snap}_{app}"));
        }
        let rest = unit.strip_prefix("app-")?;
        let rest = rest.split('@').next()?;
        let rest = if scope { rest.rsplit_once('-').map_or(rest, |(a, _)| a) } else { rest };
        let rest = rest.strip_prefix("flatpak-").unwrap_or(rest);
        Some(rest.replace("\\x2d", "-"))
    })
}

/// "desktop" for Plasma itself and "system" for everything else that is not an app.
pub fn group(cgroup: &str) -> String {
    app_id(cgroup).unwrap_or_else(|| if cgroup.contains("/session.slice/") { "desktop" } else { "system" }.into())
}
