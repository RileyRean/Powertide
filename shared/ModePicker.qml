// The four modes as one connected switch. Colours come from the user's theme.
import QtQuick
import QtQuick.Templates as T
import org.kde.kirigami as Kirigami

Item {
    id: picker

    property string mode: "auto"
    signal picked(string mode)

    readonly property var modes: [["auto", "Auto"], ["silent", "Silent"], ["balanced", "Balanced"], ["turbo", "Turbo"]]
    readonly property int current: modes.findIndex(m => m[0] === mode)
    function step(by) {
        const i = Math.max(0, Math.min(modes.length - 1, current + by))
        if (i !== current) picked(modes[i][0])
    }

    // One stop for the Tab key, then the arrow keys choose.
    activeFocusOnTab: true
    Keys.onLeftPressed: step(-1)
    Keys.onRightPressed: step(1)
    Accessible.role: Accessible.PageTabList
    Accessible.name: "Mode"

    implicitHeight: Math.round(Kirigami.Units.gridUnit * 1.7)
    implicitWidth: Kirigami.Units.gridUnit * 17
    LayoutMirroring.enabled: false

    Rectangle {
        anchors.fill: parent
        radius: Kirigami.Units.cornerRadius + 2
        color: Qt.alpha(Kirigami.Theme.textColor, 0.09)
        border.width: picker.activeFocus ? 2 : 0
        border.color: Kirigami.Theme.textColor
    }
    Rectangle {
        visible: picker.current >= 0
        x: 2 + picker.current * width
        y: 2
        width: (picker.width - 4) / picker.modes.length
        height: picker.height - 4
        radius: Kirigami.Units.cornerRadius
        color: Kirigami.Theme.highlightColor
        Behavior on x { NumberAnimation { duration: Kirigami.Units.shortDuration; easing.type: Easing.InOutQuad } }
    }
    Repeater {
        model: picker.modes
        T.AbstractButton {
            id: button
            required property var modelData
            required property int index
            readonly property bool current: index === picker.current
            x: 2 + index * width
            y: 2
            width: (picker.width - 4) / picker.modes.length
            height: picker.height - 4
            text: modelData[1]
            hoverEnabled: true
            focusPolicy: Qt.NoFocus
            Accessible.role: Accessible.RadioButton
            Accessible.name: text
            Accessible.checked: current
            onClicked: picker.picked(modelData[0])
            background: Rectangle {
                radius: Kirigami.Units.cornerRadius
                color: button.hovered && !button.current ? Qt.alpha(Kirigami.Theme.textColor, 0.08) : "transparent"
            }
            contentItem: Text {
                text: button.text
                font.family: Kirigami.Theme.defaultFont.family
                font.pointSize: Kirigami.Theme.defaultFont.pointSize
                font.weight: button.current ? Font.DemiBold : Font.Normal
                color: button.current ? Kirigami.Theme.highlightedTextColor : Kirigami.Theme.textColor
                horizontalAlignment: Text.AlignHCenter
                verticalAlignment: Text.AlignVCenter
                elide: Text.ElideRight
            }
        }
    }
}
