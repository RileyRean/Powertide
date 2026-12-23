// The four modes as buttons on one dark strip. The chosen one is light.
import QtQuick
import QtQuick.Controls as QQC2
import QtQuick.Templates as T
import org.kde.kirigami as Kirigami

Item {
    id: picker

    property string mode: "auto"
    property string profile: "" // the power profile that is active now
    signal picked(string mode)

    readonly property var modes: [["auto", "Auto", "-"], ["silent", "Silent", "power-saver"], ["balanced", "Balanced", "balanced"], ["turbo", "Turbo", "performance"]]
    readonly property int current: modes.findIndex(m => m[0] === mode)
    property color ring: look.text // the keyboard focus, which has to stand out from what is behind
    readonly property Look look: Look {}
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

    implicitHeight: Math.round(Kirigami.Units.gridUnit * 2.1)
    implicitWidth: Kirigami.Units.gridUnit * 17
    LayoutMirroring.enabled: false

    Rectangle {
        anchors.fill: parent
        radius: 10
        color: picker.look.strip
        Rectangle {
            anchors.fill: parent
            anchors.margins: -4
            visible: picker.activeFocus
            radius: 13
            color: "transparent"
            border.width: 2
            border.color: picker.ring
        }
    }
    Repeater {
        model: picker.modes
        T.AbstractButton {
            id: button
            required property var modelData
            required property int index
            readonly property bool current: index === picker.current
            readonly property bool active: modelData[2] === picker.profile
            readonly property string status: (current ? "Chosen" : "") + (current && active ? ", " : "") + (active ? "active now" : "")
            width: (picker.width - 8) / picker.modes.length
            height: picker.height - 8
            x: 4 + index * width
            y: 4
            text: modelData[1]
            hoverEnabled: true
            focusPolicy: Qt.NoFocus
            Accessible.role: Accessible.RadioButton
            Accessible.name: text
            Accessible.description: status
            Accessible.checked: current
            onClicked: picker.picked(modelData[0])
            QQC2.ToolTip.visible: hovered && status !== ""
            QQC2.ToolTip.delay: Kirigami.Units.toolTipDelay
            QQC2.ToolTip.text: status.charAt(0).toUpperCase() + status.slice(1)
            background: Rectangle {
                radius: 7
                color: button.current ? picker.look.stripText : button.hovered ? "#343941" : "transparent"
                Behavior on color { ColorAnimation { duration: Kirigami.Units.shortDuration } }
            }
            contentItem: Text {
                text: button.text
                font.family: Kirigami.Theme.defaultFont.family
                font.pointSize: Kirigami.Theme.defaultFont.pointSize
                font.weight: Font.DemiBold
                color: button.current ? picker.look.strip : picker.look.stripText
                horizontalAlignment: Text.AlignHCenter
                verticalAlignment: Text.AlignVCenter
                elide: Text.ElideRight
            }
        }
    }
}
