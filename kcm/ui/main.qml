import QtQuick
import QtQuick.Controls as QQC2
import QtQuick.Layouts
import org.kde.kirigami as Kirigami
import org.kde.kcmutils as KCM
import "Words.js" as Words

KCM.SimpleKCM {
    id: page

    readonly property var cfg: Words.parse(kcm.rules, {mode: "auto", auto_return: true, history: true, rules: []})
    property var dev: ({findings: [], screens: [], profiles: [], power: {}})
    property date checked: new Date()
    // The device is read again when something was plugged in or removed.
    readonly property string signature: now.signature || ""
    onSignatureChanged: if (dev.signature !== undefined && signature !== dev.signature) lookAgain()
    function lookAgain() { ["check", "checkup"].forEach(w => kcm.ask(w)) }
    property var now: ({power: {}, decision: {active: []}})
    property var report: null
    property var checkup: null
    property var apps: []
    readonly property bool hasBattery: dev.power.has_battery === true
    signal powerRead(var power)

    function change(edit) {
        if (kcm.rules === "") return // the rule file could not be read: leave it alone
        const copy = JSON.parse(JSON.stringify(cfg))
        edit(copy)
        kcm.rules = JSON.stringify(copy, null, 2)
    }

    Component.onCompleted: ["check", "status", "report", "checkup", "apps"].forEach(w => kcm.ask(w))

    Connections {
        target: kcm
        function onAnswered(what, text) {
            if (what === "status") page.now = Words.parse(text, page.now)
            else if (what === "check") { page.dev = Words.parse(text, page.dev); page.checked = new Date() }
            else if (what === "report") page.report = Words.parse(text, null)
            else if (what === "checkup") page.checkup = Words.parse(text, [])
            else if (what === "apps") page.apps = Words.parse(text, [])
            else if (what === "power") page.powerRead(Words.parse(text, {}))
            else if (what === "clear-history") kcm.ask("report")
        }
    }
    Timer { interval: 5000; running: page.visible; repeat: true; onTriggered: kcm.ask("status") }
    Timer { interval: 60000; running: page.visible; repeat: true; onTriggered: ["check", "report", "checkup"].forEach(w => kcm.ask(w)) }

    header: QQC2.TabBar {
        id: tabs
        QQC2.TabButton { text: "Overview" }
        QQC2.TabButton { text: "Rules" }
        QQC2.TabButton { text: "Checkup" }
        QQC2.TabButton { text: "This Device" }
    }

    ColumnLayout {
        spacing: Kirigami.Units.largeSpacing

        Kirigami.InlineMessage {
            Layout.fillWidth: true
            visible: kcm.error !== ""
            type: Kirigami.MessageType.Error
            text: kcm.error + (kcm.rules === "" ? "\nYour rule file was left as it is. Use Defaults to start again from the starter rules." : "")
        }

        // Without a readable rule file there is nothing to show or change here, only the message above.
        Overview { visible: tabs.currentIndex === 0 && kcm.rules !== ""; page: page; Layout.fillWidth: true }
        Rules { visible: tabs.currentIndex === 1 && kcm.rules !== ""; page: page; Layout.fillWidth: true }
        Checkup { visible: tabs.currentIndex === 2; page: page; Layout.fillWidth: true }
        ThisDevice { visible: tabs.currentIndex === 3; page: page; Layout.fillWidth: true }
    }
}
