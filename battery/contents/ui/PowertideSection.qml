// Powertide's part of the Power and Battery popup: one card above KDE's own rows.
import QtQuick
import QtQuick.Layouts
import org.kde.kirigami as Kirigami
import org.kde.kcmutils as KCMUtils
import org.kde.plasma.components as PC3
import org.kde.plasma.plasma5support as P5Support
import "Words.js" as Words

PC3.ItemDelegate {
    id: root

    property bool open: false
    property bool more: false
    property var now: ({power: {}, decision: {active: []}})
    property var dev: ({findings: []})
    property var report: null
    property string mode: "auto"
    property string problem: ""
    readonly property string bin: "/usr/bin/powertide"

    readonly property Look look: Look {}
    background.visible: false
    hoverEnabled: false
    text: "Powertide"
    Accessible.description: root.problem || Words.hero(now).lead + " " + Words.hero(now).name + ". " + Words.headline(now, dev)

    Keys.onLeftPressed: modePicker.step(-1)
    Keys.onRightPressed: modePicker.step(1)
    Keys.onReturnPressed: more = !more
    Keys.onSpacePressed: more = !more

    function pick(m) {
        mode = m
        exec.connectSource(bin + " mode " + m)
    }

    P5Support.DataSource {
        id: exec
        engine: "executable"
        onNewData: (cmd, data) => {
            disconnectSource(cmd)
            if (data["exit code"] !== 0) {
                root.problem = data["stderr"].trim() || "Powertide did not answer"
                return
            }
            root.problem = ""
            const what = cmd.split(" ")[1]
            if (what === "mode") {
                connectSource(root.bin + " status")
            } else if (what === "check") {
                root.dev = Words.parse(data["stdout"], root.dev)
            } else if (what === "report") {
                root.report = Words.parse(data["stdout"], null)
            } else {
                root.now = Words.parse(data["stdout"], root.now)
                root.mode = root.now.mode || root.mode
                // Something was plugged in or removed: read again what the device can do.
                if (root.dev.signature !== undefined && root.now.signature !== root.dev.signature) connectSource(root.bin + " check --json")
            }
        }
    }

    // Reads only while the popup is open, so a closed popup costs nothing.
    onOpenChanged: if (open) {
        exec.connectSource(bin + " check --json")
        exec.connectSource(bin + " report")
    }
    Timer {
        interval: 5000
        running: root.open
        repeat: true
        triggeredOnStart: true
        onTriggered: exec.connectSource(root.bin + " status")
    }

    component Small: PC3.Label {
        font: Kirigami.Theme.smallFont
        color: root.look.muted
        textFormat: Text.PlainText
        elide: Text.ElideRight
    }

    // Live values, only those that this device reports.
    readonly property var tiles: {
        const p = now.power, screen = (dev.screens || [])[0], out = []
        if (p.discharging === true && p.watts > 0) out.push(["In use now", p.watts.toFixed(1) + " W"])
        if (now.profile) out.push(["Power profile", Words.profiles[now.profile] || now.profile])
        if (screen && screen.current_hz > 0) out.push(["Refresh rate", screen.current_hz + " Hz"])
        if (now.cpu !== undefined && out.length < 3) out.push(["Processor use", now.cpu + "%"])
        return out
    }

    contentItem: Panel {
        id: card
        padding: 0
        topPadding: 0
        bottomPadding: 14
        leftPadding: 0
        rightPadding: 0
        background: Rectangle {
            radius: 10
            color: root.look.base
            border.width: root.activeFocus ? 2 : 1
            border.color: root.activeFocus ? root.look.text : root.look.edge
        }
        contentItem: ColumnLayout {
            spacing: Kirigami.Units.largeSpacing

            Hero {
                small: true
                topLeftRadius: 10
                topRightRadius: 10
                now: Words.hero(root.now)
                trouble: root.problem !== "" || Words.trouble(root.now) !== ""
                next: root.problem || Words.trouble(root.now) || (now.lead === "" ? "" : Words.headline(root.now, root.dev))
                Layout.fillWidth: true
            }

            ColumnLayout {
                id: body
                Layout.fillWidth: true
                Layout.leftMargin: 14
                Layout.rightMargin: 14
                spacing: Kirigami.Units.largeSpacing

                ModePicker {
                    id: modePicker
                    Layout.fillWidth: true
                    mode: root.mode
                    profile: root.now.profile || ""
                    onPicked: m => root.pick(m)
                }

                RowLayout {
                    visible: root.tiles.length > 0
                    spacing: 6
                    uniformCellSizes: true
                    Repeater {
                        model: root.tiles.length
                        Tile {
                            required property int index
                            small: true
                            label: root.tiles[index] ? root.tiles[index][0] : ""
                            value: root.tiles[index] ? root.tiles[index][1] : ""
                            Layout.fillWidth: true
                        }
                    }
                }

                FlatButton {
                    visible: !!root.now.update
                    icon.name: "system-software-update"
                    text: "Powertide " + root.now.update + " is ready…"
                    onClicked: KCMUtils.KCMLauncher.openSystemSettings("kcm_powertide")
                }

                RowLayout {
                    Layout.fillWidth: true
                    FlatButton {
                        main: true
                        text: "Powertide Settings…"
                        onClicked: KCMUtils.KCMLauncher.openSystemSettings("kcm_powertide")
                    }
                    Item { Layout.fillWidth: true }
                    FlatButton {
                        text: root.more ? "Show Less" : "Show More"
                        onClicked: root.more = !root.more
                    }
                }

                ColumnLayout {
                    visible: root.more
                    Layout.fillWidth: true
                    spacing: Kirigami.Units.smallSpacing

                    Repeater {
                        model: Words.reasons(root.now, root.dev)
                        RowLayout {
                            id: reason
                            required property var modelData
                            PC3.Label { color: root.look.text; text: reason.modelData.name + ": " + reason.modelData.text; Layout.fillWidth: true; elide: Text.ElideRight }
                            Small { text: reason.modelData.because }
                        }
                    }

                    Small {
                        visible: apps.shares.length > 0
                        text: "Busiest" + (root.dev.power && root.dev.power.has_battery ? " on battery" : "") + ", by processor use, last 7 days"
                        Layout.topMargin: Kirigami.Units.smallSpacing
                    }
                    ShareBars {
                        id: apps
                        Layout.fillWidth: true
                        shares: !root.report ? [] : (root.dev.power && root.dev.power.has_battery ? root.report.battery : root.report.plugged).apps.slice(0, 3)
                    }
                }
            }
        }
    }
}
