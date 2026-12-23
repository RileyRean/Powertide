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
    spacing: Kirigami.Units.largeSpacing

    component Quiet: QQC2.Label { opacity: 0.75; wrapMode: Text.WordWrap; Layout.fillWidth: true }

    // ---------- Now ----------
    Kirigami.AbstractCard {
        Layout.fillWidth: true
        contentItem: ColumnLayout {
            spacing: Kirigami.Units.largeSpacing
            RowLayout {
                spacing: Kirigami.Units.largeSpacing
                Kirigami.Icon { source: "powertide"; implicitWidth: Kirigami.Units.iconSizes.large; implicitHeight: implicitWidth }
                ColumnLayout {
                    spacing: 0
                    Kirigami.Heading { level: 2; text: Words.source(view.page.now.power) }
                    Quiet {
                        text: view.report && view.report.full_hours
                            ? "A full charge lasts about " + Words.duration(view.report.full_hours) + " at your average use."
                            : "Use your laptop on battery for a while to see how long a full charge lasts."
                        visible: view.page.hasBattery
                    }
                }
                ColumnLayout {
                    visible: view.page.now.power.discharging === true && view.page.now.power.watts > 0
                    spacing: 0
                    Kirigami.Heading { level: 1; text: parent.visible ? view.page.now.power.watts.toFixed(1) + " W" : ""; Layout.alignment: Qt.AlignRight }
                    QQC2.Label { text: "in use now"; font: Kirigami.Theme.smallFont; opacity: 0.75; Layout.alignment: Qt.AlignRight }
                }
            }
            ModePicker {
                Layout.fillWidth: true
                mode: view.page.cfg.mode
                onPicked: m => view.page.change(c => c.mode = m)
            }
            ColumnLayout {
                spacing: 0
                QQC2.Label { text: Words.sentence(view.page.now, view.page.dev); font.weight: Font.DemiBold; wrapMode: Text.WordWrap; Layout.fillWidth: true }
                Quiet { text: "Preview only. Powertide shows what it would do and changes nothing yet." }
            }
            QQC2.CheckBox {
                visible: view.page.hasBattery
                text: "Go back to Auto when the charger is plugged in or removed"
                checked: view.page.cfg.auto_return
                onToggled: { view.page.change(c => c.auto_return = checked); checked = Qt.binding(() => view.page.cfg.auto_return) }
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
    Kirigami.AbstractCard {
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
                readonly property color battery: Kirigami.Theme.highlightColor
                readonly property color plugged: Qt.alpha(Kirigami.Theme.textColor, 0.35)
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

        Kirigami.AbstractCard {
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

        Kirigami.AbstractCard {
            Layout.fillWidth: true
            Layout.preferredWidth: 1
            Layout.alignment: Qt.AlignTop
            contentItem: ColumnLayout {
                RowLayout {
                    Kirigami.Heading { level: 3; text: "Busiest apps"; Layout.fillWidth: true }
                    QQC2.ComboBox { id: side; visible: view.page.hasBattery; model: ["On battery", "Plugged in"]; Accessible.name: "Show apps" }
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
    Kirigami.AbstractCard {
        visible: view.enough && view.report.events.length > 0
        Layout.fillWidth: true
        contentItem: ColumnLayout {
            Kirigami.Heading { level: 3; text: "What Powertide would have done" }
            Repeater {
                model: view.report ? view.report.events : []
                RowLayout {
                    id: event
                    required property var modelData
                    readonly property var pills: Words.pills(Words.values(modelData.would), view.page.dev).filter(p => p.can)
                    spacing: Kirigami.Units.largeSpacing
                    QQC2.Label { text: new Date(event.modelData.t * 1000).toLocaleTimeString(Qt.locale(), Locale.ShortFormat); opacity: 0.75; Layout.preferredWidth: Kirigami.Units.gridUnit * 4 }
                    Kirigami.Icon { source: event.modelData.ac ? "battery-full-charging" : "battery-060"; implicitWidth: Kirigami.Units.iconSizes.small; implicitHeight: implicitWidth }
                    QQC2.Label {
                        text: event.modelData.plug ? (event.modelData.ac ? "Plugged in" : "Unplugged")
                            : ((event.modelData.would.refresh || event.modelData.would.profile || {}).because || "Rules changed")
                        elide: Text.ElideRight
                        Layout.preferredWidth: Kirigami.Units.gridUnit * 9
                    }
                    Flow {
                        Layout.fillWidth: true
                        spacing: Kirigami.Units.smallSpacing
                        Repeater { model: event.pills; Pill { required property var modelData; text: modelData.text } }
                    }
                }
            }
        }
    }

    RowLayout {
        Layout.fillWidth: true
        QQC2.CheckBox {
            text: "Keep usage history on this computer for 14 days"
            checked: view.page.cfg.history
            onToggled: { view.page.change(c => c.history = checked); checked = Qt.binding(() => view.page.cfg.history) }
        }
        Item { Layout.fillWidth: true }
        QQC2.Button { visible: view.enough; text: "Clear History…"; icon.name: "edit-clear-history"; onClicked: clear.open() }
    }

    Kirigami.PromptDialog {
        id: clear
        title: "Clear usage history?"
        subtitle: "The charts start again from now. Your rules are kept."
        standardButtons: Kirigami.Dialog.Cancel
        customFooterActions: Kirigami.Action { text: "Clear History"; icon.name: "edit-clear-history"; onTriggered: { kcm.ask("clear-history"); clear.close() } }
    }
}
