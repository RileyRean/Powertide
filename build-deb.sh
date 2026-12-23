#!/bin/sh
# Needs: cargo, cmake, extra-cmake-modules, g++, qt6-base-dev, qt6-declarative-dev, libkf6kcmutils-dev, libkf6coreaddons-dev
set -e
cd "$(dirname "$0")"
[ -x target/release/powertide ] || cargo build --release
rm -rf build pkg
# the popup and the settings page share these two files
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
mkdir -p pkg/DEBIAN
cat > pkg/DEBIAN/control <<CTL
Package: powertide
Version: 0.6.0
Architecture: amd64
Maintainer: RileyRean <116844959+RileyRean@users.noreply.github.com>
Homepage: https://github.com/RileyRean/Powertide
Depends: libc6, libstdc++6, libqt6core6t64, libkf6coreaddons6, libkf6kcmutilscore6, libkf6kcmutilsquick6, qml6-module-org-kde-kirigami, qml6-module-org-kde-kcmutils, qml6-module-org-kde-plasma-plasma5support, powerdevil
Recommends: systemsettings, libkscreen-bin
Suggests: power-profiles-daemon | tuned-ppd
Provides: kpower
Conflicts: kpower
Replaces: kpower
Section: utils
Priority: optional
Description: Power rules for Kubuntu, inside Power and Battery (preview, dry run only)
 Shows in the battery popup and System Settings what its rules would do.
 Changes no setting.
CTL
dpkg-deb --root-owner-group -Zxz --build pkg powertide_0.6.0_amd64.deb
