// A button with a thin outline, or filled when it is the main one of its card. Keyboard focus shows as a ring.
import QtQuick
import QtQuick.Layouts
import QtQuick.Templates as T
import org.kde.kirigami as Kirigami

T.Button {
    id: button
    property bool main: false
    readonly property Look look: Look {}
    implicitWidth: implicitContentWidth + leftPadding + rightPadding
    implicitHeight: implicitContentHeight + topPadding + bottomPadding
    leftPadding: 14
    rightPadding: 14
    topPadding: 7
    bottomPadding: 7
    hoverEnabled: true
    opacity: enabled ? 1 : 0.45
    Keys.onReturnPressed: click()
    background: Rectangle {
        radius: button.look.radius
        color: button.main ? Qt.alpha(button.look.accent, button.down ? 0.75 : button.hovered ? 0.9 : 1)
            : button.down ? button.look.pressed : button.hovered ? button.look.hover : "transparent"
        border.width: button.main ? 0 : 1
        border.color: button.look.outline
        Rectangle {
            anchors.fill: parent
            anchors.margins: -3
            visible: button.visualFocus
            radius: button.look.radius + 3
            color: "transparent"
            border.width: 2
            border.color: button.look.text
        }
    }
    contentItem: RowLayout {
        spacing: 7
        readonly property color ink: button.main ? button.look.accentText : button.look.text
        Kirigami.Icon {
            visible: button.icon.name !== ""
            source: button.icon.name
            isMask: true
            color: parent.ink
            implicitWidth: Kirigami.Units.iconSizes.small
            implicitHeight: implicitWidth
        }
        Text { text: button.text; textFormat: Text.PlainText; color: parent.ink; font.family: Kirigami.Theme.defaultFont.family; font.pointSize: Kirigami.Theme.defaultFont.pointSize; font.weight: button.main ? Font.DemiBold : Font.Normal; Layout.alignment: Qt.AlignHCenter }
    }
}
