// A switch as in RogControl: light with a dark knob when it is on. With a text it also takes the place of a check box.
import QtQuick
import QtQuick.Templates as T
import org.kde.kirigami as Kirigami

T.Switch {
    id: control
    readonly property Look look: Look {}
    implicitWidth: implicitContentWidth
    implicitHeight: Math.max(22, implicitContentHeight)
    hoverEnabled: true
    opacity: enabled ? 1 : 0.45
    Keys.onReturnPressed: { toggle(); toggled() }
    indicator: Rectangle {
        y: (control.height - height) / 2
        width: 38
        height: 22
        radius: 11
        color: control.checked ? control.look.accent : control.look.field
        border.width: 1
        border.color: control.checked ? control.look.accent : control.hovered ? control.look.text : control.look.outline
        Rectangle {
            x: control.checked ? parent.width - width - 4 : 4
            y: 4
            width: 14
            height: 14
            radius: 7
            color: control.checked ? control.look.accentText : control.look.muted
            Behavior on x { NumberAnimation { duration: Kirigami.Units.shortDuration } }
        }
        Rectangle { anchors.fill: parent; anchors.margins: -3; visible: control.visualFocus; radius: 14; color: "transparent"; border.width: 2; border.color: control.look.text }
    }
    contentItem: Text {
        leftPadding: 38 + (text ? 10 : 0)
        text: control.text
        color: control.look.text
        font: Kirigami.Theme.defaultFont
        verticalAlignment: Text.AlignVCenter
    }
}
