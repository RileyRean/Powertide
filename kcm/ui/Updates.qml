// Looking for a new version and installing it, as on RogControl's Updates page.
import QtQuick
import QtQuick.Controls as QQC2
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

ColumnLayout {
    id: view
    required property var page
    readonly property Look look: Look {}
    readonly property var v: page.version
    readonly property string busy: page.busy
    // False when this package came without an update source.
    readonly property bool ready: v.ready !== false
    // The version these pages came with. After an update the program is newer than the open window.
    readonly property bool installed: page.opened !== "" && v.version !== undefined && v.version !== page.opened
    // "off", or a number and a unit such as "3 days".
    readonly property var every: /^\d+ (hours|days|weeks|months)$/.test(page.cfg.updates || "") ? page.cfg.updates.split(" ") : []
    readonly property bool asks: every.length === 0
    readonly property int count: asks ? 1 : Number(every[0])
    readonly property string unit: asks ? "days" : every[1]
    readonly property string often: count === 1 ? "every " + unit.slice(0, -1) : "every " + count + " " + unit
    function setEvery(v) { page.change(c => c.updates = v) }
    spacing: 12

    component Quiet: QQC2.Label { color: view.look.muted; wrapMode: Text.WordWrap; textFormat: Text.PlainText; Layout.fillWidth: true }

    Kirigami.Heading { level: 1; text: "Updates"; font.weight: Font.DemiBold }

    Panel {
        Layout.fillWidth: true
        contentItem: ColumnLayout {
            spacing: 8
            RowLayout {
                spacing: 12
                Kirigami.Icon { source: "powertide"; implicitWidth: Kirigami.Units.iconSizes.large; implicitHeight: implicitWidth }
                ColumnLayout {
                    spacing: 0
                    Kirigami.Heading {
                        level: 2
                        Layout.fillWidth: true
                        wrapMode: Text.WordWrap
                        text: !view.ready ? "Updates are not set up yet" : view.busy === "update" ? "Installing…" : view.busy === "update-check" ? "Looking for a new version…"
                            : view.installed ? "Powertide " + view.v.version + " is installed" : view.v.update ? "Powertide " + view.v.update + " is ready"
                            : view.v.checked ? "Powertide is up to date" : "Not checked yet"
                    }
                    Quiet {
                        text: !view.ready ? "You have version " + view.v.version + ". It can't update itself yet. The next version brings that." : view.installed ? "Close and open System Settings to see the new pages. The battery popup follows at your next login."
                            : "You have version " + (view.v.version || "…") + "." + (view.v.checked ? " Last checked " + new Date(view.v.checked * 1000).toLocaleString(Qt.locale(), Locale.ShortFormat) + "." : "")
                    }
                }
            }
            QQC2.Label { visible: !!view.v.problem && view.v.problem !== view.page.problem && view.busy === ""; text: view.v.problem || ""; color: view.look.bad; textFormat: Text.PlainText; wrapMode: Text.WordWrap; Layout.fillWidth: true }
            ColumnLayout {
                visible: !!view.v.update && (view.v.news || []).length > 0
                spacing: 4
                QQC2.Label { text: "What's new"; font.weight: Font.DemiBold }
                Repeater {
                    model: view.v.news || []
                    Quiet { required property string modelData; text: "•  " + modelData }
                }
            }
            RowLayout {
                visible: view.ready
                spacing: 8
                FlatButton { text: "Check Now"; icon.name: "view-refresh"; enabled: view.busy === ""; onClicked: kcm.checkUpdate() }
                FlatButton { visible: !!view.v.update; main: true; text: "Install Update"; icon.name: "system-software-update"; enabled: view.busy === ""; onClicked: ask.open() }
            }
            QQC2.ProgressBar { visible: view.busy !== ""; indeterminate: true; Layout.fillWidth: true }
        }
    }

    Panel {
        visible: view.ready
        Layout.fillWidth: true
        contentItem: ColumnLayout {
            spacing: 10
            Kirigami.Heading { level: 3; text: "Update settings" }
            GridLayout {
                columns: view.width < Kirigami.Units.gridUnit * 30 ? 1 : 2
                QQC2.Label { text: "Look for new versions"; Layout.fillWidth: true }
                RowLayout {
                    spacing: 8
                    Picker {
                        Layout.preferredWidth: Kirigami.Units.gridUnit * 9
                        Accessible.name: "Look for new versions"
                        enabled: kcm.rules !== ""
                        model: ["By itself, every", "Only when I ask"]
                        currentIndex: view.asks ? 1 : 0
                        onActivated: i => view.setEvery(i === 1 ? "off" : "1 days")
                    }
                    Count {
                        visible: !view.asks
                        Accessible.name: "How many"
                        enabled: kcm.rules !== ""
                        from: 1; to: 999
                        value: view.count
                        onValueModified: view.setEvery(value + " " + view.unit)
                    }
                    Picker {
                        readonly property var all: ["hours", "days", "weeks", "months"]
                        visible: !view.asks
                        Layout.preferredWidth: Kirigami.Units.gridUnit * 6
                        Accessible.name: "Hours, days, weeks or months"
                        enabled: kcm.rules !== ""
                        model: view.count === 1 ? ["hour", "day", "week", "month"] : all
                        currentIndex: all.indexOf(view.unit)
                        onActivated: i => view.setEvery(view.count + " " + all[i])
                    }
                }
            }
            RowLayout {
                spacing: 12
                Toggle {
                    checked: view.v.automatic === true
                    // Turning it off stays possible, turning it on needs an interval.
                    enabled: view.busy === "" && (!view.asks || view.v.automatic === true)
                    Accessible.name: "Install updates by themselves"
                    onToggled: { kcm.autoUpdate(checked); checked = Qt.binding(() => view.v.automatic === true) }
                }
                ColumnLayout {
                    spacing: 0
                    QQC2.Label { text: "Install updates by themselves" }
                    Quiet { text: view.v.automatic && view.asks ? "Paused, because Powertide looks only when you ask."
                        : view.v.automatic ? "On. Powertide looks " + view.often + " and installs a new version without asking."
                        : view.asks ? "Off. This needs Powertide to look by itself."
                        : "Off. Powertide only tells you. Turning this on asks for your password once." }
                }
            }
        }
    }

    Quiet { visible: view.ready; text: "Updates come from RileyRean's Powertide page on GitHub. Your computer checks their signature and refuses anything that was changed on the way." }

    Kirigami.PromptDialog {
        id: ask
        parent: QQC2.Overlay.overlay
        title: "Install Powertide " + (view.v.update || "") + "?"
        preferredWidth: Kirigami.Units.gridUnit * 24
        subtitle: "It asks for your password, downloads the update, checks its signature and installs it. Your rules, history and full control stay as they are."
        standardButtons: Kirigami.Dialog.NoButton
        customFooterActions: [
            Kirigami.Action { text: "Install"; icon.name: "dialog-ok"; onTriggered: { kcm.installUpdate(); ask.close() } },
            Kirigami.Action { text: "Cancel"; icon.name: "dialog-cancel"; onTriggered: ask.close() }
        ]
    }
}
