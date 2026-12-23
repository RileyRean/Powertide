#!/bin/sh
# Needs: cargo, cmake, extra-cmake-modules, g++, qt6-base-dev, qt6-declarative-dev, libkf6kcmutils-dev, libkf6coreaddons-dev
set -e
cd "$(dirname "$0")"
# Always the current code. POWERTIDE_BUILT=1 is for a machine that got the finished program from another one.
[ -n "${POWERTIDE_BUILT:-}" ] || cargo build --release --locked
rm -rf build pkg
# the popup and the settings page share these files
cp shared/* kcm/ui/
cmake -S kcm -B build -DCMAKE_INSTALL_PREFIX=/usr -DCMAKE_BUILD_TYPE=Release
cmake --build build -j
DESTDIR="$PWD/pkg" cmake --install build
install -Dm755 target/release/powertide pkg/usr/bin/powertide
w=pkg/usr/share/plasma/plasmoids/org.powertide.battery
mkdir -p $w && cp -r battery/metadata.json battery/contents $w/
cp shared/* $w/contents/ui/
install -Dm644 -t pkg/usr/share/icons/hicolor/scalable/apps icons/*.svg
install -Dm644 README.md pkg/usr/share/doc/powertide/README.md
# Updates come from a signed source and limited to this one package. See packaging/.
# Without the public key there is no source either, and the Updates page says that updates are not set up yet.
if [ -e packaging/powertide.gpg ]; then
    install -Dm644 packaging/powertide.gpg pkg/usr/share/keyrings/powertide.gpg
    install -Dm644 packaging/powertide.sources pkg/usr/share/powertide/powertide.sources
fi
# Full control: a user service that stays off until someone turns it on, and the helper for auto-cpufreq.
install -Dm644 packaging/powertide.service pkg/usr/lib/systemd/user/powertide.service
install -Dm755 packaging/auto-cpufreq pkg/usr/lib/powertide/auto-cpufreq
# The updater, and the timer for people who want updates without being asked.
install -Dm755 packaging/update pkg/usr/lib/powertide/update
install -Dm644 -t pkg/usr/lib/systemd/system packaging/powertide-update.service packaging/powertide-auto-update.service packaging/powertide-update.timer
install -Dm644 packaging/org.powertide.policy pkg/usr/share/polkit-1/actions/org.powertide.policy
mkdir -p pkg/DEBIAN
install -m755 packaging/postinst packaging/prerm packaging/postrm pkg/DEBIAN/
cat > pkg/DEBIAN/control <<CTL
Package: powertide
Version: 0.8.0
Architecture: amd64
Maintainer: RileyRean <116844959+RileyRean@users.noreply.github.com>
Homepage: https://github.com/RileyRean/Powertide
Depends: libc6, libstdc++6, libqt6core6t64, libkf6coreaddons6, libkf6kcmutilscore6, libkf6kcmutilsquick6, qml6-module-org-kde-kirigami, qml6-module-org-kde-kcmutils, qml6-module-org-kde-plasma-plasma5support, powerdevil (>= 4:6.6), powerdevil (<< 4:6.7~), apt (>= 3.1), libkscreen-bin, pkexec
Recommends: systemsettings
Suggests: power-profiles-daemon | tuned-ppd
Provides: kpower
Conflicts: kpower
Replaces: kpower
News: $(paste -sd "|" packaging/news.txt | sed "s/|/ | /g")
Section: utils
Priority: optional
Description: Power rules for Kubuntu, inside Power and Battery
 Shows in the battery popup and System Settings what its rules would do.
 Changes settings only after you turn full control on.
CTL
dpkg-deb --root-owner-group -Zxz --build pkg powertide_0.8.0_amd64.deb
