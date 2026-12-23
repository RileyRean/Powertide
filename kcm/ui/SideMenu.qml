// The pages on the left, and below them the mode and whether Powertide changes anything. In a narrow window it is one row on top.
import QtQuick
import QtQuick.Layouts
import QtQuick.Shapes
import QtQuick.Templates as T
import org.kde.kirigami as Kirigami
import "Words.js" as Words

Rectangle {
    id: menu
    required property var page
    property bool wide: true
    property int current: 0
    property int alerts: 0 // shown behind Checkup
    property bool update: false // a mark behind Updates
    readonly property Look look: Look {}
    readonly property var hero: Words.hero(page.now)
    readonly property bool control: (page.now.control || {}).on === true
    // Name and icon, drawn on a field of 20 by 20.
    readonly property var pages: [
        ["Overview", "M3,9 L10,3 L17,9 V17 H3 Z"],
        ["Rules", "M3,5 H17 M3,10 H17 M3,15 H17 M7,3 V7 M13,8 V12 M8,13 V17"],
        ["Screen", "M3,4 H17 V14 H3 Z M7,17 H13 M10,14 V17"],
        ["Checkup", "M4,10.5 L8,14.5 L16,5.5"],
        ["This Device", "M4,5 H16 V13 H4 Z M2,16 H18"],
        ["Updates", "M10,3 V13 M6,9 L10,13 L14,9 M4,17 H16"]
    ]
    function step(by) { current = Math.max(0, Math.min(pages.length - 1, current + by)) }

    color: look.rail
    implicitWidth: wide ? Kirigami.Units.gridUnit * 9.5 : list.implicitWidth + 16
    implicitHeight: list.implicitHeight + (wide ? foot.implicitHeight + 40 : 12)
    Accessible.role: Accessible.PageTabList
    Accessible.name: "Powertide pages"
    activeFocusOnTab: true
    Keys.onUpPressed: step(-1)
    Keys.onDownPressed: step(1)
    Keys.onLeftPressed: step(-1)
    Keys.onRightPressed: step(1)

    GridLayout {
        id: list
        x: 8
        y: menu.wide ? 12 : 6
        width: parent.width - 16
        columns: menu.wide ? 1 : menu.pages.length
        rowSpacing: 3
        columnSpacing: 2

        Repeater {
            model: menu.pages
            T.AbstractButton {
                id: item
                required property var modelData
                required property int index
                readonly property bool current: index === menu.current
                readonly property color ink: current ? menu.look.text : menu.look.muted
                Layout.fillWidth: true
                implicitWidth: implicitContentWidth + leftPadding + rightPadding
                implicitHeight: implicitContentHeight + topPadding + bottomPadding
                leftPadding: menu.wide ? 10 : 8
                rightPadding: leftPadding
                topPadding: menu.wide ? 9 : 7
                bottomPadding: topPadding
                hoverEnabled: true
                focusPolicy: Qt.NoFocus
                text: modelData[0]
                Accessible.role: Accessible.PageTab
                Accessible.name: text
                Accessible.selected: current
                onClicked: menu.current = index
                background: Rectangle {
                    radius: 8
                    color: item.current ? menu.look.hover : item.hovered ? menu.look.card : "transparent"
                    border.width: item.current && menu.activeFocus ? 2 : 0
                    border.color: menu.look.text
                }
                contentItem: RowLayout {
                    spacing: 10
                    Shape {
                        visible: menu.wide
                        Layout.preferredWidth: 20
                        Layout.preferredHeight: 20
                        preferredRendererType: Shape.CurveRenderer
                        ShapePath {
                            strokeColor: item.ink
                            strokeWidth: 1.6
                            fillColor: "transparent"
                            capStyle: ShapePath.RoundCap
                            joinStyle: ShapePath.RoundJoin
                            PathSvg { path: item.modelData[1] }
                        }
                    }
                    Text {
                        text: item.text
                        color: item.ink
                        font.family: Kirigami.Theme.defaultFont.family
                        font.pointSize: Kirigami.Theme.defaultFont.pointSize
                        font.weight: Font.DemiBold
                        horizontalAlignment: menu.wide ? Text.AlignLeft : Text.AlignHCenter
                        Layout.fillWidth: true
                    }
                    Text { visible: item.index === 3 ? menu.alerts > 0 : item.index === 5 && menu.update; text: item.index === 5 ? (menu.wide ? "New" : "•") : menu.alerts; color: menu.look.warn; font.family: Kirigami.Theme.defaultFont.family; font.weight: Font.Bold }
                }
            }
        }
    }

    ColumnLayout {
        id: foot
        visible: menu.wide && menu.hero.lead !== ""
        anchors { left: parent.left; right: parent.right; bottom: parent.bottom; margins: 14 }
        spacing: 2
        Rectangle { implicitHeight: 1; Layout.fillWidth: true; Layout.bottomMargin: 8; color: menu.look.edge }
        RowLayout {
            spacing: 8
            Rectangle { implicitWidth: 12; implicitHeight: 12; radius: 3; color: menu.look.mode(menu.hero.profile) }
            Text { text: menu.hero.name; color: menu.look.text; font.family: Kirigami.Theme.defaultFont.family; font.pointSize: Kirigami.Theme.defaultFont.pointSize; font.weight: Font.DemiBold }
        }
        Text {
            text: menu.control ? "Full control is on." : "Preview. Nothing is changed."
            color: menu.control ? menu.look.muted : menu.look.warn
            font: Kirigami.Theme.smallFont
            wrapMode: Text.WordWrap
            Layout.fillWidth: true
        }
    }
}
