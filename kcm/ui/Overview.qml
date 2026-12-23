import QtQuick
import QtQuick.Controls as QQC2
import QtQuick.Layouts
import org.kde.kirigami as Kirigami
import "Words.js" as Words

ColumnLayout {
    id: view
    required property var page
    readonly property var report: page.report
    readonly property bool enough: report !== null && report.battery.hours + report.plugged.hours >= 0.05
    readonly property Look look: Look {}
    spacing: 12

    component Quiet: QQC2.Label { color: view.look.muted; wrapMode: Text.WordWrap; Layout.fillWidth: true }

    // Live values, only those that this device reports.
    readonly property var tiles: {
        const now = page.now, p = now.power, dev = page.dev, out = []
        const add = (label, value, note) => out.push({label: label, value: value, note: note || ""})
        if (p.on_ac === undefined) return out
        add("Power", p.on_ac || !p.has_battery ? "Plugged in" : "On battery")
        if (p.has_battery) {
            add("Battery", p.percent + "%", dev.charge_limit_now && dev.charge_limit_now < 100 ? "Charges to " + dev.charge_limit_now + "%" : "")
            add("In use now", p.discharging && p.watts > 0 ? p.watts.toFixed(1) + " W" : "Unknown", p.discharging && p.watts > 0 ? "" : "Only known on battery")
            if (report && report.full_hours) add("Full charge lasts", Words.duration(report.full_hours), "At your average use")
        }
        if (now.profile) add("Power profile", Words.profiles[now.profile] || now.profile)
        if (now.cpu !== undefined) add("Processor use", now.cpu + "%")
        const screen = (dev.screens || [])[0]
        if (screen && screen.current_hz > 0) add("Refresh rate", screen.current_hz + " Hz", dev.screens.length > 1 ? screen.label : "")
        if (now.brightness !== null && now.brightness !== undefined) add("Brightness", now.brightness + "%")
        return out
    }

    // ---------- Mode ----------
    Hero {
        Layout.fillWidth: true
        now: Words.hero(view.page.now)
        trouble: Words.trouble(view.page.now) !== ""
        next: now.lead === "" ? "" : Words.trouble(view.page.now) || Words.headline(view.page.now, view.page.dev)
        ModePicker {
            Layout.topMargin: 14
            Layout.fillWidth: true
            Layout.maximumWidth: Kirigami.Units.gridUnit * 25
            ring: look.onMode
            mode: view.page.cfg.mode
            profile: view.page.now.profile || ""
            onPicked: m => view.page.change(c => c.mode = m)
        }
    }
    Panel {
        Layout.fillWidth: true
        contentItem: ColumnLayout {
            spacing: 12
            ControlSwitch { page: view.page; Layout.fillWidth: true }
            Rectangle { visible: back.visible; implicitHeight: 1; Layout.fillWidth: true; color: view.look.edge }
            Toggle {
                id: back
                visible: view.page.hasBattery
                text: "Return to Auto when you plug in or unplug"
                checked: view.page.cfg.auto_return
                onToggled: { view.page.change(c => c.auto_return = checked); checked = Qt.binding(() => view.page.cfg.auto_return) }
            }
        }
    }

    // ---------- Live values ----------
    Panel {
        visible: view.tiles.length > 0
        Layout.fillWidth: true
        contentItem: GridLayout {
            id: strip
            // As many as fit, but no nearly empty last row.
            columns: {
                const fit = Math.max(2, Math.min(4, Math.floor(view.width / (Kirigami.Units.gridUnit * 7.8)))), n = view.tiles.length
                return fit === 3 && n % 3 && n % 2 === 0 ? 2 : fit === 4 && n % 4 === 1 ? 3 : fit
            }
            columnSpacing: 0
            rowSpacing: 18
            uniformCellWidths: true
            Repeater {
                model: view.tiles.length
                Tile {
                    required property int index
                    readonly property var item: view.tiles[index] || {label: "", value: "", note: ""}
                    first: index % strip.columns === 0
                    label: item.label
                    value: item.value
                    note: item.note
                    Layout.fillWidth: true
                    Layout.fillHeight: true
                }
            }
        }
    }

    Kirigami.PlaceholderMessage {
        visible: !view.enough
        Layout.fillWidth: true
        Layout.margins: Kirigami.Units.gridUnit
        icon.name: "view-statistics"
        text: view.page.cfg.history ? "Collecting your first readings" : "Usage history is off"
        explanation: view.page.cfg.history ? "Keep the battery icon with Powertide in your system tray. The first numbers appear after a few minutes." : ""
    }

    // ---------- Last 24 hours ----------
    Panel {
        visible: view.enough && view.page.hasBattery
        Layout.fillWidth: true
        contentItem: ColumnLayout {
            RowLayout {
                spacing: Kirigami.Units.largeSpacing
                Kirigami.Heading { level: 3; text: "Battery level, last 24 hours"; Layout.fillWidth: true }
                Rectangle { implicitWidth: 10; implicitHeight: 10; radius: 2; color: chart.battery }
                QQC2.Label { text: "On battery"; font: Kirigami.Theme.smallFont }
                Rectangle { implicitWidth: 10; implicitHeight: 10; radius: 2; color: chart.plugged }
                QQC2.Label { text: "Plugged in"; font: Kirigami.Theme.smallFont }
            }
            Item {
                id: chart
                readonly property color battery: view.look.dark ? "#f0f1f3" : "#3a4049"
                readonly property color plugged: view.look.dark ? "#6b7380" : "#a9b0bb"
                readonly property var slots: view.report ? view.report.day : []
                readonly property real gutter: Kirigami.Units.gridUnit * 2.2
                readonly property real plot: height - Kirigami.Units.gridUnit
                readonly property real step: (width - gutter) / 48
                Layout.fillWidth: true
                implicitHeight: Kirigami.Units.gridUnit * 8

                Repeater {
                    model: [0, 50, 100]
                    Item {
                        required property int modelData
                        y: Math.round(chart.plot * (1 - modelData / 100) * 0.92 + chart.plot * 0.08)
                        width: chart.width
                        Rectangle { x: chart.gutter; width: parent.width - x; height: 1; color: Qt.alpha(Kirigami.Theme.textColor, 0.12) }
                        QQC2.Label { text: parent.modelData + "%"; font: Kirigami.Theme.smallFont; opacity: 0.75; anchors.verticalCenter: parent.top }
                    }
                }
                Repeater {
                    model: chart.slots
                    Item {
                        id: slot
                        required property var modelData
                        required property int index
                        readonly property bool known: modelData.pct !== null
                        readonly property date at: new Date(modelData.t * 1000)
                        x: chart.gutter + index * chart.step
                        width: chart.step
                        height: chart.height
                        Rectangle {
                            visible: slot.known
                            x: 1
                            width: parent.width - 2
                            height: slot.known ? Math.max(2, chart.plot * 0.92 * slot.modelData.pct / 100) : 0
                            y: chart.plot - height
                            topLeftRadius: 3
                            topRightRadius: 3
                            color: slot.modelData.ac ? chart.plugged : chart.battery
                            opacity: hover.hovered ? 0.75 : 1
                        }
                        QQC2.Label {
                            visible: slot.at.getMinutes() === 0 && slot.at.getHours() % 6 === 0
                            anchors.bottom: parent.bottom
                            anchors.horizontalCenter: parent.left
                            text: visible ? slot.at.toLocaleTimeString(Qt.locale(), Locale.ShortFormat) : ""
                            font: Kirigami.Theme.smallFont
                            opacity: 0.75
                        }
                        HoverHandler { id: hover }
                        QQC2.ToolTip.visible: hover.hovered
                        QQC2.ToolTip.text: slot.at.toLocaleTimeString(Qt.locale(), Locale.ShortFormat) + ": "
                            + (slot.known ? slot.modelData.pct + "%, " + (slot.modelData.ac ? "plugged in" : "on battery") : "asleep or off")
                    }
                }
            }
        }
    }

    // ---------- Battery compared with plugged in ----------
    GridLayout {
        visible: view.enough
        Layout.fillWidth: true
        columns: width > Kirigami.Units.gridUnit * 38 ? 2 : 1
        columnSpacing: Kirigami.Units.largeSpacing
        rowSpacing: Kirigami.Units.largeSpacing

        Panel {
            Layout.fillWidth: true
            Layout.preferredWidth: 1
            Layout.alignment: Qt.AlignTop
            contentItem: ColumnLayout {
                Kirigami.Heading { level: 3; text: view.page.hasBattery ? "Battery and plugged in, last 7 days" : "Your use, last 7 days" }
                Repeater {
                    model: {
                        const r = view.report
                        if (!r) return []
                        const n = (v, unit, digits) => v === null || v === undefined ? "No data" : v.toFixed(digits) + unit
                        // A computer without a battery only has the plugged-in side.
                        if (!view.page.hasBattery) return [["Time", Words.duration(r.plugged.hours)], ["Processor use", n(r.plugged.cpu, "%", 0)]]
                        return [
                            ["", "On battery", "Plugged in"],
                            ["Time", Words.duration(r.battery.hours), Words.duration(r.plugged.hours)],
                            ["Average power", n(r.battery.watts, " W", 1), "Not measured"],
                            ["Processor use", n(r.battery.cpu, "%", 0), n(r.plugged.cpu, "%", 0)],
                            ["Brightness", n(r.battery.bright, "%", 0), n(r.plugged.bright, "%", 0)]
                        ]
                    }
                    RowLayout {
                        id: line
                        required property var modelData
                        required property int index
                        Repeater {
                            model: line.modelData
                            QQC2.Label {
                                required property string modelData
                                required property int index
                                text: modelData
                                opacity: line.index === 0 || index === 0 || modelData === "Not measured" || modelData === "No data" ? 0.75 : 1
                                elide: Text.ElideRight
                                Layout.fillWidth: true
                                Layout.preferredWidth: 1
                            }
                        }
                    }
                }
                Quiet { visible: view.page.hasBattery; text: "Laptops measure power through the battery, so it is only known on battery."; font: Kirigami.Theme.smallFont }
            }
        }

        Panel {
            Layout.fillWidth: true
            Layout.preferredWidth: 1
            Layout.alignment: Qt.AlignTop
            contentItem: ColumnLayout {
                RowLayout {
                    Kirigami.Heading { level: 3; text: "Busiest apps"; Layout.fillWidth: true }
                    Picker { id: side; visible: view.page.hasBattery; model: ["On battery", "Plugged in"]; Accessible.name: "Show apps" }
                }
                ShareBars {
                    Layout.fillWidth: true
                    shares: view.report ? (view.page.hasBattery && side.currentIndex === 0 ? view.report.battery : view.report.plugged).apps : []
                }
                Quiet { text: "Share of processor use. The screen and Wi-Fi also use power but can't be split by app."; font: Kirigami.Theme.smallFont }
            }
        }
    }

    // ---------- What would have happened ----------
    Panel {
        visible: view.enough && view.report.events.length > 0
        Layout.fillWidth: true
        contentItem: ColumnLayout {
            Kirigami.Heading { level: 3; text: "What your rules chose" }
            Repeater {
                model: view.report ? view.report.events : []
                GridLayout {
                    id: event
                    readonly property bool tight: view.width < Kirigami.Units.gridUnit * 29
                    columns: tight ? 3 : 4
                    required property var modelData
                    readonly property var pills: Words.pills(Words.values(modelData.would), view.page.dev).filter(p => p.can)
                    columnSpacing: Kirigami.Units.largeSpacing
                    QQC2.Label { text: new Date(event.modelData.t * 1000).toLocaleTimeString(Qt.locale(), Locale.ShortFormat); opacity: 0.75; Layout.preferredWidth: Kirigami.Units.gridUnit * 4 }
                    Kirigami.Icon { source: event.modelData.ac ? "battery-full-charging" : "battery-060"; implicitWidth: Kirigami.Units.iconSizes.small; implicitHeight: implicitWidth }
                    QQC2.Label {
                        text: event.modelData.plug ? (event.modelData.ac ? "Plugged in" : "Unplugged")
                            : ((event.modelData.would.refresh || event.modelData.would.profile || {}).because || "Rules changed")
                        elide: Text.ElideRight
                        Layout.preferredWidth: Kirigami.Units.gridUnit * 9
                        Layout.fillWidth: event.tight
                    }
                    Flow {
                        Layout.columnSpan: event.tight ? 3 : 1
                        Layout.fillWidth: true
                        spacing: Kirigami.Units.smallSpacing
                        Repeater { model: event.pills; Pill { required property var modelData; text: modelData.text } }
                    }
                }
            }
        }
    }

    Flow {
        Layout.fillWidth: true
        spacing: 12
        Toggle {
            text: "Keep usage history on this computer for 14 days"
            checked: view.page.cfg.history
            onToggled: { view.page.change(c => c.history = checked); checked = Qt.binding(() => view.page.cfg.history) }
        }
        FlatButton { visible: view.enough; text: "Clear History…"; icon.name: "edit-clear-history"; onClicked: clear.open() }
    }

    Kirigami.PromptDialog {
        id: clear
        title: "Clear usage history?"
        subtitle: "The charts start again from now. Your rules are kept."
        standardButtons: Kirigami.Dialog.Cancel
        customFooterActions: Kirigami.Action { text: "Clear History"; icon.name: "edit-clear-history"; onTriggered: { kcm.ask("clear-history"); clear.close() } }
    }
}
