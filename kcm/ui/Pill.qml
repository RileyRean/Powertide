import QtQuick
import QtQuick.Controls as QQC2
import org.kde.kirigami as Kirigami

Rectangle {
    id: pill
    property alias text: label.text
    property string tip: ""
    property color tint: Kirigami.Theme.highlightColor
    implicitWidth: label.implicitWidth + Kirigami.Units.largeSpacing * 2
    implicitHeight: label.implicitHeight + Kirigami.Units.smallSpacing
    radius: height / 2
    color: Qt.alpha(tint, 0.16)
    QQC2.Label { id: label; anchors.centerIn: parent; font: Kirigami.Theme.smallFont; textFormat: Text.PlainText }
    HoverHandler { id: hover }
    QQC2.ToolTip.visible: hover.hovered && tip !== ""
    QQC2.ToolTip.text: tip
}
