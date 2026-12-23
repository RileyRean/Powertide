// A number to type. The arrow keys and the mouse wheel change it too.
import QtQuick
import QtQuick.Templates as T
import org.kde.kirigami as Kirigami

T.SpinBox {
    id: control
    readonly property Look look: Look {}
    implicitWidth: Kirigami.Units.gridUnit * 3
    implicitHeight: Math.round(Kirigami.Units.gridUnit * 1.9)
    editable: true
    wheelEnabled: true
    opacity: enabled ? 1 : 0.45
    validator: IntValidator { bottom: control.from; top: control.to }
    background: Rectangle {
        radius: control.look.radius
        color: control.look.field
        border.width: control.activeFocus ? 2 : 1
        border.color: control.activeFocus || control.hovered ? control.look.text : control.look.outline
    }
    contentItem: TextInput {
        text: control.displayText
        color: control.look.text
        font: Kirigami.Theme.defaultFont
        horizontalAlignment: Text.AlignHCenter
        verticalAlignment: Text.AlignVCenter
        selectByMouse: true
        selectionColor: control.look.outline
        validator: control.validator
        inputMethodHints: Qt.ImhDigitsOnly
    }
}
