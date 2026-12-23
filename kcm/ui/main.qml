import QtQuick
import QtQuick.Controls as QQC2
import QtQuick.Layouts
import org.kde.kirigami as Kirigami
import org.kde.kcmutils as KCM
import "Words.js" as Words

KCM.AbstractKCM {
    id: page

    readonly property var cfg: Words.parse(kcm.rules, {mode: "auto", auto_return: true, history: true, rules: []})
    property var dev: ({findings: [], screens: [], profiles: [], power: {}})
    property date checked: new Date()
    // The device is read again when something was plugged in or removed.
    readonly property string signature: now.signature || ""
    onSignatureChanged: if (dev.signature !== undefined && signature !== dev.signature) lookAgain()
    function lookAgain() { ["check", "checkup"].forEach(w => kcm.ask(w)) }
    readonly property Look look: Look {}
    readonly property bool wide: width > Kirigami.Units.gridUnit * 40
    property var now: ({power: {}, decision: {active: []}})
    property var report: null
    property var checkup: null
    property var apps: []
    property var version: ({})
    property string opened: "" // the version when this window opened
    property string busy: "" // the update step that is running
    readonly property bool hasBattery: dev.power.has_battery === true
    property string problem: ""
    signal powerRead(var power)

    function change(edit) {
        if (kcm.rules === "") return // the rule file could not be read: leave it alone
        const copy = JSON.parse(JSON.stringify(cfg))
        edit(copy)
        kcm.rules = JSON.stringify(copy, null, 2)
    }

    Component.onCompleted: ["check", "status", "report", "checkup", "apps", "version"].forEach(w => kcm.ask(w))

    Connections {
        target: kcm
        function onAnswered(what, text) {
            if (what === "status") page.now = Words.parse(text, page.now)
            else if (what === "check") { page.dev = Words.parse(text, page.dev); page.checked = new Date() }
            else if (what === "report") page.report = Words.parse(text, null)
            else if (what === "checkup") page.checkup = Words.parse(text, [])
            else if (what === "apps") page.apps = Words.parse(text, [])
            else if (what === "version") {
                page.version = Words.parse(text, {})
                if (!page.opened) page.opened = page.version.version || ""
            }
            else if (what === "power") page.powerRead(Words.parse(text, {}))
            else if (what === "clear-history") kcm.ask("report")
        }
        function onStarted(what) { if (what.startsWith("update")) page.busy = what }
        function onFinished(what, problem) {
            if (what === page.busy) page.busy = ""
            if (what.startsWith("update")) kcm.ask("version")
            if (what !== "update-check") page.problem = problem // the Updates page says what a check found
            ;["status", "check", "checkup"].forEach(w => kcm.ask(w))
        }
    }
    Timer { interval: 5000; running: page.visible; repeat: true; onTriggered: kcm.ask("status") }
    Timer { interval: 60000; running: page.visible; repeat: true; onTriggered: ["check", "report", "checkup"].forEach(w => kcm.ask(w)) }

    framedView: false
    padding: 0

    Rectangle { anchors.fill: parent; color: page.look.base }
    GridLayout {
        anchors.fill: parent
        columns: page.wide ? 2 : 1
        columnSpacing: 0
        rowSpacing: 0

        SideMenu {
            id: menu
            page: page
            wide: page.wide
            update: !!page.version.update
            alerts: (page.checkup || []).filter(i => i.state === "save").length
            onCurrentChanged: scroll.contentItem.contentY = 0
            Layout.fillWidth: !page.wide
            Layout.fillHeight: page.wide
        }
        QQC2.ScrollView {
            id: scroll
            Layout.fillWidth: true
            Layout.fillHeight: true
            contentWidth: availableWidth
            contentHeight: pages.implicitHeight + 40
            QQC2.ScrollBar.horizontal.policy: QQC2.ScrollBar.AlwaysOff

            ColumnLayout {
                id: pages
                x: 20
                y: 18
                width: scroll.availableWidth - 40
                spacing: 12

                Kirigami.InlineMessage {
                    Layout.fillWidth: true
                    visible: kcm.error !== ""
                    type: Kirigami.MessageType.Error
                    text: kcm.error + (kcm.rules === "" ? "\nYour rule file was left as it is. Use Defaults to start again from the starter rules." : "")
                }

                Kirigami.InlineMessage {
                    Layout.fillWidth: true
                    visible: page.problem !== ""
                    type: Kirigami.MessageType.Error
                    text: page.problem
                    showCloseButton: true
                    onVisibleChanged: if (!visible) page.problem = ""
                }

                Kirigami.InlineMessage {
                    Layout.fillWidth: true
                    visible: !!page.version.update && page.version.version === page.opened && menu.current !== 5
                    type: Kirigami.MessageType.Positive
                    text: "Powertide " + page.version.update + " is ready to install. You have " + page.version.version + "."
                    actions: Kirigami.Action { text: "See Update"; icon.name: "system-software-update"; onTriggered: menu.current = 5 }
                }

                // Without a readable rule file there is nothing to show or change here, only the message above.
                Overview { visible: menu.current === 0 && kcm.rules !== ""; page: page; Layout.fillWidth: true }
                Rules { visible: menu.current === 1 && kcm.rules !== ""; page: page; Layout.fillWidth: true }
                DynamicHz { visible: menu.current === 2 && kcm.rules !== ""; page: page; Layout.fillWidth: true }
                Checkup { visible: menu.current === 3; page: page; Layout.fillWidth: true }
                ThisDevice { visible: menu.current === 4; page: page; Layout.fillWidth: true }
                Updates { visible: menu.current === 5; page: page; Layout.fillWidth: true }
            }
        }
    }
}
