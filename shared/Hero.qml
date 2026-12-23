// The mode as a big name on its own colour, with the reason (not in the popup) and what happens. "now" comes from Words.hero.
import QtQuick
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

Rectangle {
    id: hero
    property var now: ({profile: "", lead: "", name: "", why: ""})
    property string next: ""
    property bool small: false // in the popup
    property bool trouble: false
    default property alias extra: rows.data
    readonly property Look look: Look {}
    readonly property real size: Kirigami.Theme.defaultFont.pointSize

    color: look.mode(now.profile)
    radius: small ? 0 : 12
    implicitWidth: rows.implicitWidth + 2 * rows.x
    implicitHeight: rows.implicitHeight + (small ? 24 : 40)
    Behavior on color { ColorAnimation { duration: Kirigami.Units.longDuration } }

    component Line: Text {
        color: hero.look.onMode
        font.family: Kirigami.Theme.defaultFont.family
        textFormat: Text.PlainText
        wrapMode: Text.WordWrap
        Layout.fillWidth: true
    }
    ColumnLayout {
        id: rows
        x: hero.small ? 16 : 24
        y: hero.small ? 11 : 18
        width: parent.width - 2 * x
        spacing: 1
        Line { visible: !hero.small; text: hero.now.lead; font.pointSize: hero.size * 1.1; font.weight: Font.DemiBold }
        Line {
            text: hero.now.name
            font.pointSize: hero.size * (hero.small ? 2.1 : 3.6)
            font.weight: Font.Bold
            Accessible.role: Accessible.Heading
            Accessible.name: hero.now.lead + " " + text
            Line { visible: hero.small; anchors.right: parent.right; anchors.baseline: parent.baseline; text: hero.now.lead; font.pointSize: hero.size; font.weight: Font.DemiBold }
        }
        Line { visible: text !== "" && !hero.small; text: hero.now.why; font.pointSize: hero.size * (hero.small ? 1 : 1.2); font.weight: Font.Medium }
        Line { visible: text !== ""; text: hero.next; font.pointSize: hero.size * (hero.small ? 1 : 1.2); font.weight: hero.trouble ? Font.Bold : Font.Normal }
    }
}
