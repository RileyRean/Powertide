// A button that opens a searchable list of installed apps. A typed program name works too.
import QtQuick
import QtQuick.Controls as QQC2
import QtQuick.Layouts
import org.kde.kirigami as Kirigami
import "RuleWords.js" as RuleWords

QQC2.Button {
    id: picker
    property string value: ""
    property var apps: []
    readonly property var app: RuleWords.app(value, apps)
    signal picked(string value)

    text: value ? app.name : "Choose an app…"
    icon.name: value ? app.icon : "search"
    onClicked: popup.open()

    QQC2.Popup {
        id: popup
        y: parent.height
        width: Kirigami.Units.gridUnit * 16
        height: Kirigami.Units.gridUnit * 15
        padding: Kirigami.Units.smallSpacing
        onOpened: { search.text = ""; search.forceActiveFocus() }
        function choose(value) { picker.picked(value); close() }

        contentItem: ColumnLayout {
            Kirigami.SearchField {
                id: search
                Layout.fillWidth: true
                placeholderText: "Search apps, or type a program name"
                onAccepted: if (list.count > 0) popup.choose("app:" + list.model[0].id); else if (text.trim()) popup.choose(text.trim())
            }
            QQC2.ScrollView {
                Layout.fillWidth: true
                Layout.fillHeight: true
                ListView {
                    id: list
                    clip: true
                    model: picker.apps.filter(a => a.name.toLowerCase().indexOf(search.text.trim().toLowerCase()) >= 0)
                    delegate: QQC2.ItemDelegate {
                        required property var modelData
                        width: ListView.view.width
                        text: modelData.name
                        icon.name: modelData.icon
                        onClicked: popup.choose("app:" + modelData.id)
                    }
                }
            }
            QQC2.Button {
                visible: search.text.trim() !== "" && list.count === 0
                Layout.fillWidth: true
                text: "Use the program “" + search.text.trim() + "”"
                onClicked: popup.choose(search.text.trim())
            }
        }
    }
}
