import QtQuick
import QtQuick.Controls as QQC2
import org.kde.kirigami as Kirigami

Rectangle {
    id: pill
    property alias text: label.text
    property string tip: ""
    readonly property Look look: Look {}
    property color tint: look.muted
    implicitWidth: label.implicitWidth + Kirigami.Units.largeSpacing * 2
    implicitHeight: label.implicitHeight + Kirigami.Units.smallSpacing
    radius: 4
    color: Qt.alpha(tint, 0.18)
    Text { id: label; anchors.centerIn: parent; font: Kirigami.Theme.smallFont; color: pill.look.text; textFormat: Text.PlainText }
    HoverHandler { id: hover }
    QQC2.ToolTip.visible: hover.hovered && tip !== ""
    QQC2.ToolTip.text: tip
}
