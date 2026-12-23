// Powertide's part of the Power and Battery popup. Laid out like KDE's own rows around it.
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

    background.visible: highlighted
    highlighted: activeFocus
    hoverEnabled: false
    text: "Powertide"
    Accessible.description: sentence.text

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
        opacity: 0.75
        textFormat: Text.PlainText
        elide: Text.ElideRight
    }

    contentItem: RowLayout {
        spacing: Kirigami.Units.gridUnit

        Kirigami.Icon {
            source: "powertide-symbolic"
            isMask: true
            color: Kirigami.Theme.textColor
            Layout.alignment: Qt.AlignTop
            Layout.preferredWidth: Kirigami.Units.iconSizes.medium
            Layout.preferredHeight: Kirigami.Units.iconSizes.medium
        }

        ColumnLayout {
            Layout.fillWidth: true
            spacing: Kirigami.Units.smallSpacing

            RowLayout {
                PC3.Label { text: root.text; Layout.fillWidth: true }
                PC3.Label {
                    visible: root.now.power.discharging === true && root.now.power.watts > 0
                    text: visible ? "Using " + root.now.power.watts.toFixed(1) + " W" : ""
                }
            }

            ModePicker {
                id: modePicker
                Layout.fillWidth: true
                Layout.topMargin: Kirigami.Units.smallSpacing
                Layout.bottomMargin: Kirigami.Units.smallSpacing
                mode: root.mode
                onPicked: m => root.pick(m)
            }

            PC3.Label {
                id: sentence
                text: root.problem || Words.sentence(root.now, root.dev)
                color: root.problem ? Kirigami.Theme.negativeTextColor : Kirigami.Theme.textColor
                textFormat: Text.PlainText
                wrapMode: Text.Wrap
                Layout.fillWidth: true
            }
            Small { text: "Preview only. Powertide changes nothing yet."; Layout.fillWidth: true }

            RowLayout {
                Layout.fillWidth: true
                PC3.ToolButton {
                    Layout.leftMargin: -leftPadding
                    icon.name: root.more ? "arrow-up" : "arrow-down"
                    text: root.more ? "Show less" : "Show more"
                    onClicked: root.more = !root.more
                }
                Item { Layout.fillWidth: true }
                PC3.ToolButton {
                    icon.name: "configure"
                    text: "Rules and Usage…"
                    onClicked: KCMUtils.KCMLauncher.openSystemSettings("kcm_powertide")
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
                        PC3.Label { text: reason.modelData.name + ": " + reason.modelData.text; Layout.fillWidth: true; elide: Text.ElideRight }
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
