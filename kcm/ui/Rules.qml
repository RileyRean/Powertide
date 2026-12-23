import QtQuick
import QtQuick.Controls as QQC2
import QtQuick.Layouts
import org.kde.kirigami as Kirigami
import "Words.js" as Words
import "RuleWords.js" as RuleWords

ColumnLayout {
    id: view
    required property var page
    readonly property var rules: page.cfg.rules
    readonly property bool pinned: rules.length > 0 && RuleWords.isOtherwise(rules[rules.length - 1])
    readonly property int movable: rules.length - (pinned ? 1 : 0)
    readonly property Look look: Look {}
    spacing: 12

    function move(from, to) { page.change(c => c.rules.splice(to, 0, c.rules.splice(from, 1)[0])) }

    RowLayout {
        ColumnLayout {
            spacing: 0
            Kirigami.Heading { level: 1; text: "Rules"; font.weight: Font.DemiBold }
            QQC2.Label { text: "Auto reads these from top to bottom. For each setting, the first rule that fits decides. The Screen page picks the Hz unless a rule does."; color: view.look.muted; wrapMode: Text.WordWrap; Layout.fillWidth: true }
        }
        FlatButton {
            text: "Add Rule"
            icon.name: "list-add"
            enabled: kcm.rules !== ""
            down: pressed || addMenu.visible
            onClicked: addMenu.popup(this, 0, height)
            QQC2.Menu {
                id: addMenu
                Repeater {
                    model: RuleWords.templates
                    QQC2.MenuItem {
                        required property var modelData
                        text: modelData.label
                        icon.name: modelData.icon
                        onTriggered: editor.create(modelData.rule)
                    }
                }
            }
        }
    }

    Kirigami.InlineMessage {
        Layout.fillWidth: true
        visible: view.page.cfg.mode !== "auto" && view.rules.length > 0
        text: "These rules wait until the mode is set to Auto."
        actions: Kirigami.Action { text: "Use Auto"; onTriggered: view.page.change(c => c.mode = "auto") }
    }

    Repeater {
        model: view.rules
        Panel {
            id: card
            required property var modelData
            required property int index
            readonly property bool otherwise: view.pinned && index === view.rules.length - 1
            readonly property bool inCharge: modelData.enabled && view.page.cfg.mode === "auto" && Words.deciding(view.page.now, modelData.name)
            readonly property bool beats: RuleWords.beatsSaving(view.rules, index)
            readonly property var first: modelData.when[0] || {kind: "", value: ""}
            Layout.fillWidth: true
            lit: inCharge

            contentItem: RowLayout {
                spacing: Kirigami.Units.largeSpacing

                ColumnLayout {
                    spacing: 0
                    // The last rule always comes last. The empty space keeps the icons in line.
                    opacity: card.otherwise ? 0 : 1
                    enabled: !card.otherwise
                    QQC2.ToolButton {
                        icon.name: "arrow-up"; text: "Move " + card.modelData.name + " up"; display: QQC2.AbstractButton.IconOnly
                        implicitHeight: Kirigami.Units.gridUnit * 1.4
                        enabled: card.index > 0
                        onClicked: view.move(card.index, card.index - 1)
                    }
                    QQC2.ToolButton {
                        icon.name: "arrow-down"; text: "Move " + card.modelData.name + " down"; display: QQC2.AbstractButton.IconOnly
                        implicitHeight: Kirigami.Units.gridUnit * 1.4
                        enabled: card.index < view.movable - 1
                        onClicked: view.move(card.index, card.index + 1)
                    }
                }
                Kirigami.Icon {
                    source: card.first.kind === "app_running" ? RuleWords.app(card.first.value, view.page.apps).icon : RuleWords.kind(card.first.kind).icon
                    fallback: "application-x-executable"
                    opacity: card.modelData.enabled ? 1 : 0.4
                    implicitWidth: Kirigami.Units.iconSizes.medium
                    implicitHeight: implicitWidth
                }
                ColumnLayout {
                    Layout.fillWidth: true
                    spacing: Kirigami.Units.smallSpacing
                    opacity: card.modelData.enabled ? 1 : 0.6
                    Flow {
                        Layout.fillWidth: true
                        spacing: Kirigami.Units.smallSpacing * 2
                        Kirigami.Heading { level: 4; text: card.modelData.name; textFormat: Text.PlainText; wrapMode: Text.WordWrap; width: Math.min(implicitWidth + 1, parent.width) }
                        Pill { visible: card.inCharge; text: "In charge now"; tint: view.look.good; tip: "This rule decides at least one setting right now." }
                        Pill { visible: card.beats; text: "Also on battery"; tint: view.look.warn; tip: "This rule is above battery saving, so it wins on battery too. Move it down to let saving win." }
                    }
                    QQC2.Label { visible: text !== card.modelData.name; text: RuleWords.when(card.modelData, view.page.apps); textFormat: Text.PlainText; color: view.look.muted; wrapMode: Text.WordWrap; Layout.fillWidth: true }
                    Flow {
                        Layout.fillWidth: true
                        spacing: Kirigami.Units.smallSpacing
                        Repeater {
                            model: Words.pills(card.modelData.then, view.page.dev)
                            Pill {
                                required property var modelData
                                text: modelData.text
                                tint: view.look.muted
                                opacity: modelData.can ? 1 : 0.6
                                tip: modelData.can ? "" : "Not possible here. " + Words.why(modelData.what, view.page.dev)
                            }
                        }
                    }
                }
                Toggle {
                    checked: card.modelData.enabled
                    Accessible.name: "Use the rule " + card.modelData.name
                    onToggled: view.page.change(c => c.rules[card.index].enabled = checked)
                }
                QQC2.ToolButton {
                    icon.name: "document-edit"; text: "Edit " + card.modelData.name; display: QQC2.AbstractButton.IconOnly
                    onClicked: editor.edit(card.index)
                }
                QQC2.ToolButton {
                    icon.name: "edit-delete"; text: "Delete " + card.modelData.name; display: QQC2.AbstractButton.IconOnly
                    opacity: card.otherwise ? 0 : 1
                    enabled: !card.otherwise
                    onClicked: view.page.change(c => c.rules.splice(card.index, 1))
                }
            }
        }
    }

    RuleEditor { id: editor; page: view.page }
}
