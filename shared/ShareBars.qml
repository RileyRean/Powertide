// Busiest apps as plain bars: icon, name, bar, percent.
import QtQuick
import QtQuick.Controls as QQC2
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

ColumnLayout {
    id: bars
    property var shares: []
    spacing: Kirigami.Units.smallSpacing

    Repeater {
        model: bars.shares
        RowLayout {
            id: row
            required property var modelData
            spacing: Kirigami.Units.largeSpacing
            Kirigami.Icon {
                source: row.modelData.icon
                fallback: "application-x-executable"
                implicitWidth: Kirigami.Units.iconSizes.small
                implicitHeight: implicitWidth
            }
            QQC2.Label {
                text: row.modelData.name
                textFormat: Text.PlainText
                elide: Text.ElideRight
                Layout.preferredWidth: Kirigami.Units.gridUnit * 9
                Layout.fillWidth: true
            }
            Item {
                Layout.preferredWidth: Kirigami.Units.gridUnit * 6
                Layout.fillWidth: true
                Layout.horizontalStretchFactor: 2
                implicitHeight: 8
                Rectangle { anchors.fill: parent; radius: 4; color: Qt.alpha(Kirigami.Theme.textColor, 0.09) }
                Rectangle { width: Math.max(8, parent.width * row.modelData.percent / 100); height: parent.height; radius: 4; color: Kirigami.Theme.highlightColor }
            }
            QQC2.Label {
                text: row.modelData.percent < 1 ? "<1%" : Math.round(row.modelData.percent) + "%"
                horizontalAlignment: Text.AlignRight
                Layout.preferredWidth: Kirigami.Units.gridUnit * 2
            }
        }
    }
}
