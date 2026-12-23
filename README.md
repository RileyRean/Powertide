# Powertide (preview)

Power automation for Kubuntu, inside the Power and Battery popup and System Settings.

Created by [RileyRean](https://github.com/RileyRean). Built with Claude.

**This is a preview.** It reads your laptop, records how the battery is used, and shows what its rules would do.
It changes no power, screen or brightness setting. It needs no administrator rights and runs no background service.

It writes only in two folders of yours:

- `~/.config/powertide/` your rules
- `~/.local/state/powertide/` the usage history, one short line a minute, deleted after 14 days. It holds battery level,
  power, brightness, processor use and app names. It never leaves the computer. You can clear it or turn it off on the Overview page.

![Powertide in the Power and Battery popup](docs/popup.png)
![Overview page](docs/overview.png)
![Rules page](docs/rules.png)
![This Device page](docs/this-device.png)

The pictures show invented example data.

## Install (Kubuntu 26.04, 64-bit Intel/AMD)

Build the package with `./build-deb.sh` first (the needed packages are listed at its top), then:

    sudo apt install ./powertide_0.6.0_amd64.deb

Log out and in. Right-click the system tray > Configure System Tray > Entries. Set "Power and Battery" to
"Never show (disabled)" and "Power and Battery with Powertide" to "Always show".
Rules, usage and the checkup are in System Settings > Powertide.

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
  history (`history.rs`), checkup (`checkup.rs`)
- `kcm/` System Settings page: QML screens and a small C++ loader
- `battery/` KDE's Power and Battery widget (from powerdevil 6.6.7) plus the `Powertide*.qml` files.
  It is a copy, so it needs refreshing for new Plasma versions.
- `shared/` pieces used by both screens, `icons/` the app icon
- `tests/` run with `cargo test`. `safety.rs` fails if code that could change a setting is added.
- `example/` invented devices and data for tests and pictures
- `build-deb.sh` run on Kubuntu 26.04 to build the package

It was first called kpower. Rules made with it are kept, and this package replaces it.

## Licence
Copyright (C) 2026 RileyRean. GPL-3.0-or-later (`LICENSE`). The files in `battery/` that come from KDE keep their own licence headers (LGPL-2.0-or-later, see `LICENSES/`).
