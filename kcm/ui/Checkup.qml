import QtQuick
import QtQuick.Controls as QQC2
import QtQuick.Layouts
import org.kde.kirigami as Kirigami
import "Words.js" as Words

ColumnLayout {
    id: view
    required property var page
    readonly property var items: page.checkup || []
    readonly property int savings: items.filter(i => i.state === "save").length
    readonly property Look look: Look {}
    spacing: 12

    component Quiet: QQC2.Label { color: view.look.muted; wrapMode: Text.WordWrap; Layout.fillWidth: true }

    ColumnLayout {
        spacing: 0
        Kirigami.Heading {
            level: 1
            font.weight: Font.DemiBold
            text: view.page.checkup === null ? "Checking…" : view.savings === 0 ? "Nothing stands out right now"
                : view.savings === 1 ? "1 thing could save power" : view.savings + " things could save power"
        }
        Quiet { text: "This page only looks and explains. You decide what to change." }
    }

    Repeater {
        model: view.items
        Panel {
            id: card
            required property var modelData
            readonly property color tint: ({good: view.look.good, save: view.look.warn, tip: view.look.muted})[modelData.state]
            Layout.fillWidth: true
            contentItem: RowLayout {
                spacing: Kirigami.Units.largeSpacing
                Kirigami.Icon {
                    source: ({good: "emblem-success", save: "emblem-important", tip: "help-hint"})[card.modelData.state]
                    implicitWidth: Kirigami.Units.iconSizes.smallMedium
                    implicitHeight: implicitWidth
                    Layout.alignment: Qt.AlignTop
                }
                ColumnLayout {
                    spacing: 0
                    RowLayout {
                        Kirigami.Heading { level: 4; text: card.modelData.title; wrapMode: Text.WordWrap; Layout.fillWidth: true; Layout.maximumWidth: implicitWidth + 1 }
                        Pill {
                            text: ({good: "Good", save: "Could save power", tip: "Good to know"})[card.modelData.state]
                            tint: card.tint
                        }
                    }
                    Quiet { text: card.modelData.detail }
                    Quiet { visible: text !== ""; text: card.modelData.how }
                    FlatButton {
                        visible: card.modelData.action !== ""
                        Layout.topMargin: Kirigami.Units.smallSpacing
                        text: card.modelData.action === "auto-cpufreq-on" ? "Turn auto-cpufreq Back On…" : "Turn auto-cpufreq Off…"
                        onClicked: kcm.autoCpufreq(card.modelData.action === "auto-cpufreq-on")
                    }
                    RowLayout {
                        visible: card.modelData.command !== ""
                        Layout.topMargin: Kirigami.Units.smallSpacing
                        Kirigami.SelectableLabel { text: card.modelData.command; font.family: "monospace" }
                        FlatButton {
                            text: copied.running ? "Copied" : "Copy"
                            icon.name: "edit-copy"
                            onClicked: { clip.text = card.modelData.command; clip.selectAll(); clip.copy(); copied.start() }
                            Timer { id: copied; interval: 2000 }
                            TextEdit { id: clip; visible: false }
                        }
                    }
                }
            }
        }
    }

    // ---------- Measure a change ----------
    Panel {
        id: measure
        visible: view.page.hasBattery
        Layout.fillWidth: true

        readonly property int length: 60
        property real before: 0
        property real after: 0
        property var readings: []
        property int remaining: 0
        readonly property bool onBattery: view.page.now.power.on_ac === false
        function start() { readings = []; remaining = length; tick.start() }
        function stop() { tick.stop(); remaining = 0 }

        Connections {
            target: view.page
            function onPowerRead(p) {
                if (!tick.running) return
                if (p.on_ac) measure.stop()
                else if (p.watts > 0) measure.readings.push(p.watts)
            }
        }
        Timer {
            id: tick
            interval: 2000
            repeat: true
            onTriggered: {
                kcm.ask("power")
                measure.remaining -= 2
                if (measure.remaining > 0) return
                stop()
                const r = measure.readings
                if (r.length < 10) return
                const average = r.reduce((a, b) => a + b, 0) / r.length
                if (measure.before === 0) measure.before = average
                else measure.after = average
            }
        }

        contentItem: ColumnLayout {
            Kirigami.Heading { level: 3; text: "Measure what a change saves" }
            Quiet {
                text: !measure.onBattery && !measure.after ? "Unplug the charger to measure. Power can only be measured on battery."
                    : tick.running ? "Measuring, " + measure.remaining + " seconds left. Leave the laptop alone until it is done."
                    : measure.before === 0 ? "1. Measure for a minute.  2. Change one thing yourself, such as brightness.  3. Measure again."
                    : measure.after === 0 ? "Before: " + measure.before.toFixed(1) + " W. Now change one thing, then measure again."
                    : ""
                visible: text !== ""
            }
            QQC2.ProgressBar { visible: tick.running; from: 0; to: measure.length; value: measure.length - measure.remaining; Layout.fillWidth: true }
            ColumnLayout {
                visible: measure.after > 0 && !tick.running
                spacing: 0
                readonly property real saved: measure.before - measure.after
                Kirigami.Heading {
                    level: 2
                    text: Math.abs(parent.saved) < 0.3 ? "No clear difference" : Math.abs(parent.saved).toFixed(1) + " W " + (parent.saved > 0 ? "less" : "more")
                }
                Quiet {
                    readonly property real wh: view.page.dev.full_wh || 0
                    text: measure.after === 0 ? "" : "Before " + measure.before.toFixed(1) + " W, after " + measure.after.toFixed(1) + " W."
                        + (wh ? " A full charge would last about " + Words.duration(wh / measure.after) + " instead of " + Words.duration(wh / measure.before) + "." : "")
                }
            }
            RowLayout {
                FlatButton {
                    text: tick.running ? "Stop" : measure.before === 0 ? "Measure" : measure.after === 0 ? "Measure Again" : "Start Over"
                    enabled: measure.onBattery || measure.after > 0
                    onClicked: {
                        if (tick.running) { measure.stop(); return }
                        if (measure.after > 0) { measure.before = 0; measure.after = 0; return }
                        measure.start()
                    }
                }
            }
        }
    }
}
