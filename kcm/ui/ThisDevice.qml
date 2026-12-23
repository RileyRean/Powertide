// What Powertide found on this device, in plain words. Things it can't do are listed with the reason.
import QtQuick
import QtQuick.Controls as QQC2
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

ColumnLayout {
    id: view
    required property var page
    spacing: Kirigami.Units.largeSpacing

    component Quiet: QQC2.Label { opacity: 0.75; wrapMode: Text.WordWrap; textFormat: Text.PlainText; Layout.fillWidth: true }

    RowLayout {
        spacing: Kirigami.Units.largeSpacing
        Kirigami.Icon {
            source: view.page.dev.kind === "laptop" ? "computer-laptop" : "computer"
            implicitWidth: Kirigami.Units.iconSizes.large
            implicitHeight: implicitWidth
        }
        ColumnLayout {
            spacing: 0
            Kirigami.Heading { level: 2; text: ((view.page.dev.vendor || "") + " " + (view.page.dev.model || "")).trim() || "Checking…"; textFormat: Text.PlainText; elide: Text.ElideRight; Layout.fillWidth: true }
            Quiet { text: "Read at " + view.page.checked.toLocaleTimeString(Qt.locale(), Locale.ShortFormat) + ". Powertide looks again by itself when a screen, charger or battery is added or removed." }
        }
        QQC2.Button { text: "Look Again"; icon.name: "view-refresh"; onClicked: view.page.lookAgain() }
    }

    Repeater {
        model: [
            {state: "yes", title: "Rules can use", mark: "emblem-success"},
            {state: "no", title: "Not possible here", mark: "emblem-unavailable"},
            {state: "info", title: "Also found", mark: "help-about"}
        ]
        ColumnLayout {
            id: group
            required property var modelData
            readonly property var items: view.page.dev.findings.filter(f => f.state === modelData.state)
            visible: items.length > 0
            Layout.fillWidth: true
            Kirigami.Heading { level: 3; text: group.modelData.title }
            Kirigami.AbstractCard {
                Layout.fillWidth: true
                contentItem: ColumnLayout {
                    spacing: Kirigami.Units.largeSpacing
                    Repeater {
                        model: group.items
                        RowLayout {
                            id: row
                            required property var modelData
                            spacing: Kirigami.Units.largeSpacing
                            Kirigami.Icon {
                                source: row.modelData.icon
                                opacity: group.modelData.state === "no" ? 0.5 : 1
                                implicitWidth: Kirigami.Units.iconSizes.smallMedium
                                implicitHeight: implicitWidth
                                Layout.alignment: Qt.AlignTop
                            }
                            ColumnLayout {
                                spacing: 0
                                QQC2.Label { text: row.modelData.title; textFormat: Text.PlainText; font.weight: Font.DemiBold }
                                Quiet { text: row.modelData.detail }
                            }
                            Kirigami.Icon {
                                source: group.modelData.mark
                                visible: group.modelData.state !== "info"
                                implicitWidth: Kirigami.Units.iconSizes.small
                                implicitHeight: implicitWidth
                            }
                        }
                    }
                }
            }
        }
    }
}
