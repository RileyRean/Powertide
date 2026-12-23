// The switch between showing and doing. Turning it on first explains what will change and how to undo it.
import QtQuick
import QtQuick.Controls as QQC2
import QtQuick.Layouts
import org.kde.kirigami as Kirigami
import "Words.js" as Words

RowLayout {
    id: view
    required property var page
    readonly property var control: page.now.control || {on: false, running: false, failed: []}
    readonly property Look look: Look {}
    readonly property var things: [["profile", "Power profile"], ["refresh", "Screen refresh rate"], ["brightness", "Screen brightness"]].filter(t => Words.can(page.dev, t[0])).map(t => t[1])
    // The dialog describes the saved rules, so changes are applied first. Turning it off always works.
    readonly property bool unsaved: kcm.needsSave && !control.on
    spacing: 12

    Toggle {
        id: toggle
        checked: view.control.on
        enabled: view.things.length > 0 && !view.unsaved
        Accessible.name: "Full control"
        onToggled: {
            if (checked) explain.open()
            else kcm.control(false)
            checked = Qt.binding(() => view.control.on)
        }
    }
    ColumnLayout {
        spacing: 0
        QQC2.Label { text: "Full control"; font.weight: Font.DemiBold; color: view.look.text }
        QQC2.Label {
            text: Words.trouble(view.page.now) || (view.control.on ? "On. Your rules change settings as needed. Turn it off to get your earlier settings back."
                : view.unsaved ? "Off. Apply or reset your changes first, then you can turn it on."
                : "Off. Powertide shows what it would do and changes nothing.")
            color: Words.trouble(view.page.now) ? view.look.bad : view.look.muted
            wrapMode: Text.WordWrap
            Layout.fillWidth: true
        }
    }

    Kirigami.PromptDialog {
        id: explain
        parent: QQC2.Overlay.overlay
        title: "Turn on full control?"
        preferredWidth: Kirigami.Units.gridUnit * 27
        subtitle: "Powertide will change these by your rules:\n" + view.things.map(t => "•  " + t).join("\n")
            + "\n\n" + Words.sentence(view.page.now, view.page.dev).replace("Would ", "Right now it will ")
            + "\n\nIf you change one of these yourself, your choice stays until your rules want something else.\n\nTurning full control off puts your earlier settings back."
            + (view.page.dev.auto_cpufreq === true ? "\n\nauto-cpufreq is running and can override the power profile. You can turn it off under Checkup." : "")
        standardButtons: Kirigami.Dialog.NoButton
        customFooterActions: [
            Kirigami.Action { text: "Turn On"; icon.name: "dialog-ok"; onTriggered: { kcm.control(true); explain.close() } },
            Kirigami.Action { text: "Cancel"; icon.name: "dialog-cancel"; onTriggered: explain.close() }
        ]
    }
}
