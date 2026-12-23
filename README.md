# Powertide

Power automation for Kubuntu, inside the Power and Battery popup and System Settings.

Created by [RileyRean](https://github.com/RileyRean). Built with Claude.

**It starts as a preview.** It reads your laptop, records how the battery is used, and shows what its rules would do.
Until you turn on full control it changes no power, screen or brightness setting and runs no background service.

It writes only in two folders of yours:

- `~/.config/powertide/` your rules
- `~/.local/state/powertide/` the usage history, one short line a minute, deleted after 14 days. It holds battery level,
  power, brightness, processor use and app names. It never leaves the computer. You can clear it or turn it off on the Overview page.

![Powertide in the Power and Battery popup](docs/popup.png)
![Overview page](docs/overview.png)
![Rules page](docs/rules.png)
![Screen page](docs/screen.png)
![This Device page](docs/this-device.png)

The pictures show invented example data.

## Full control
The switch is on the Overview page and off at first. When it is on, a small service in your own session changes three things by
your rules, each through the service that owns it: the power profile (power-profiles-daemon), the screen's refresh rate and the
brightness (both KDE). It sets no processor frequency. The processor or Linux picks that, and This Device shows which.

- A setting that you change yourself stays until your rules want something else.
- Your earlier settings are noted before each change. They come back when you turn full control off, after a crash and when you
  remove the package. A screen that isn't connected at that moment gets its setting back when it is.
- auto-cpufreq steers the processor too. If it is on, Checkup offers to turn it off or back on. This asks for your
  password.

## Dynamic Hz
The Screen page gives each situation its own refresh rate, from the rates your screen really has: on battery, video on battery, game
on battery, plugged in, game while plugged in. It has its own switch, and a rule that names a rate goes first. Like everything else
it only changes the screen with full control on. A switch can blink the screen, so a video or game counts after 5 seconds and until
a minute after it ends. "Video" means that a program asks KDE to keep the screen on, which calls and presentations do too.

## Updates
0.8.0 comes without its update source, so its Updates page only says so. The version after it adds this:

The Updates page looks for a new version (every few hours, days, weeks or months, or only when you ask), shows what is new and installs it after you agree and
type your password. Installing by itself, as often as you chose, is a separate switch and off at first.

Updates come from the `packages` branch of this repository. Your computer reads only the package `powertide` from it and refuses a
wrong or missing signature. As with any package, its install scripts run as administrator, so whoever holds the signing key could
change your computer. The key is kept outside this repository.

The package also adds the source to the system's own updates, so that a Plasma update and the matching Powertide arrive together.
Set `Enabled: no` in `/etc/apt/sources.list.d/powertide.sources` to leave it out there. Removing Powertide removes it.

## Install (Kubuntu 26.04, 64-bit Intel/AMD)

Build the package with `./build-deb.sh` first (the needed packages are listed at its top), then:

    sudo apt install ./powertide_0.8.0_amd64.deb

Log out and in. Right-click the system tray > Configure System Tray > Entries. Set "Power and Battery" to
"Never show (disabled)" and "Power and Battery with Powertide" to "Always show".
Rules, usage and the checkup are in System Settings > Powertide, or behind "Powertide Settings…" in the popup.

Remove with `sudo apt remove powertide`, then set "Power and Battery" back to "Shown when relevant".

## Which devices
Nothing about a particular model is built in. Powertide asks Linux and KDE what the device has: every screen and its
refresh rates, brightness, power profiles, batteries, processor and graphics. It looks again when something is plugged in or removed.
What a device lacks is left out or explained on the This Device page.

- Tested: Kubuntu 26.04 with Plasma 6.6 in a test system, on invented devices (`example/devices`): gaming laptop with a second
  monitor, laptop with two batteries, desktop, USB-C tablet, virtual machine.
- Expected to work, not tested: other 64-bit Intel and AMD devices with Kubuntu 26.04.
- Won't work: Kubuntu 24.04 and older (Plasma 5), and ARM devices with this package.
- Newer Plasma versions may need an updated copy of the battery widget.

## Layout
- `src/` Rust program: device (`device.rs`), rules (`rules.rs`), running programs (`scan.rs`), apps (`apps.rs`),
  history (`history.rs`), checkup (`checkup.rs`), full control (`control.rs`), looking for updates (`update.rs`)
- `kcm/` System Settings page: QML screens and a small C++ loader
- `battery/` KDE's Power and Battery widget (from powerdevil 6.6.7) plus the `Powertide*.qml` files.
  It is a copy, so it needs refreshing for new Plasma versions.
- `shared/` pieces used by both screens, `icons/` the app icon
- `tests/` run with `cargo test`. `safety.rs` fails if code outside `control.rs` could change a setting.
- `packaging/` update source and installer, services, auto-cpufreq helper, package scripts, and `news.txt` with what is new
- `example/` invented devices and data for tests and pictures
- `build-deb.sh` run on Kubuntu 26.04 to build the package

It was first called kpower. Rules made with it are kept, and this package replaces it.

## Licence
Copyright (C) 2026 RileyRean. GPL-3.0-or-later (`LICENSE`). The files in `battery/` that come from KDE keep their own licence headers (LGPL-2.0-or-later, see `LICENSES/`).
