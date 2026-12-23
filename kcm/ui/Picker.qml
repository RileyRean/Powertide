// A drop-down list with a dark field and a thin outline.
import QtQuick
import QtQuick.Controls as QQC2
import QtQuick.Templates as T
import org.kde.kirigami as Kirigami

T.ComboBox {
    id: control
    readonly property Look look: Look {}
    implicitWidth: Kirigami.Units.gridUnit * 8
    implicitHeight: Math.round(Kirigami.Units.gridUnit * 1.9)
    leftPadding: 10
    rightPadding: 26
    hoverEnabled: true
    opacity: enabled ? 1 : 0.45
    Accessible.role: Accessible.ComboBox
    background: Rectangle {
        radius: control.look.radius
        color: control.look.field
        border.width: control.activeFocus ? 2 : 1
        border.color: control.activeFocus || control.hovered ? control.look.text : control.look.outline
    }
    contentItem: Text { text: control.displayText; color: control.look.text; font: Kirigami.Theme.defaultFont; textFormat: Text.PlainText; elide: Text.ElideRight; verticalAlignment: Text.AlignVCenter }
    indicator: Kirigami.Icon { x: control.width - width - 8; y: (control.height - height) / 2; width: 12; height: 12; source: "go-down-symbolic"; isMask: true; color: control.look.muted }
    delegate: T.ItemDelegate {
        id: entry
        required property var modelData
        required property int index
        width: ListView.view ? ListView.view.width : 0
        implicitHeight: Math.round(Kirigami.Units.gridUnit * 1.8)
        leftPadding: 10
        text: modelData
        highlighted: control.highlightedIndex === index
        hoverEnabled: true
        background: Rectangle { radius: 4; color: entry.highlighted ? control.look.hover : "transparent" }
        contentItem: Text { text: entry.text; color: control.look.text; font.family: Kirigami.Theme.defaultFont.family; font.pointSize: Kirigami.Theme.defaultFont.pointSize; font.weight: control.currentIndex === entry.index ? Font.DemiBold : Font.Normal; textFormat: Text.PlainText; elide: Text.ElideRight; verticalAlignment: Text.AlignVCenter }
    }
    popup: T.Popup {
        y: control.height + 3
        width: control.width
        implicitHeight: Math.min(contentItem.implicitHeight + 8, Kirigami.Units.gridUnit * 16)
        padding: 4
        background: Rectangle { radius: control.look.radius; color: control.look.field; border.width: 1; border.color: control.look.outline }
        contentItem: ListView {
            clip: true
            implicitHeight: contentHeight
            model: control.popup.visible ? control.delegateModel : null
            currentIndex: control.highlightedIndex
            QQC2.ScrollIndicator.vertical: QQC2.ScrollIndicator {}
        }
    }
}
