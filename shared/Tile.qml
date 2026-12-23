// One live value: label, big value and an optional line below. Several stand side by side with thin lines between them.
import QtQuick
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

Item {
    id: tile
    property string label
    property string value
    property string note: ""
    property bool first: false // no line on the left
    // The popup has less room than the settings page.
    property bool small: false
    readonly property Look look: Look {}
    readonly property int gap: first || small ? 0 : 14
    implicitWidth: lines.implicitWidth + gap
    implicitHeight: lines.implicitHeight
    Accessible.role: Accessible.StaticText
    Accessible.name: label + ": " + value + (note ? ", " + note : "")

    component Line: Text {
        color: tile.look.muted
        font: Kirigami.Theme.smallFont
        textFormat: Text.PlainText
        elide: Text.ElideRight
        Layout.fillWidth: true
    }
    Rectangle { visible: !tile.first && !tile.small; width: 1; height: parent.height; color: tile.look.edge }
    ColumnLayout {
        id: lines
        x: tile.gap
        width: parent.width - x - 6
        spacing: 1
        Line {
            text: tile.label
            color: tile.small ? tile.look.muted : tile.look.text
            font.family: Kirigami.Theme.defaultFont.family
            font.pointSize: tile.small ? Kirigami.Theme.smallFont.pointSize : Kirigami.Theme.defaultFont.pointSize
            font.weight: tile.small ? Font.Normal : Font.DemiBold
        }
        Line {
            text: tile.value
            color: tile.look.text
            font.family: Kirigami.Theme.defaultFont.family
            font.pointSize: Kirigami.Theme.defaultFont.pointSize * (tile.small ? 1.35 : 1.7)
            font.weight: Font.DemiBold
        }
        Line { visible: tile.note !== ""; text: tile.note }
    }
}
