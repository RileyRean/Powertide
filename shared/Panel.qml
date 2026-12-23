// A card, a little lighter than the page. "lit" marks the one that counts right now.
import QtQuick
import QtQuick.Templates as T

T.Control {
    id: panel
    property bool lit: false
    readonly property Look look: Look {}

    implicitWidth: implicitContentWidth + leftPadding + rightPadding
    implicitHeight: implicitContentHeight + topPadding + bottomPadding
    leftPadding: 18
    rightPadding: 18
    topPadding: 14
    bottomPadding: 15
    background: Rectangle { radius: 10; color: panel.lit ? panel.look.hover : panel.look.card }
}
