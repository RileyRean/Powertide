// Dynamic Hz: which refresh rate each situation gets, as on RogControl's Display page.
import QtQuick
import QtQuick.Controls as QQC2
import QtQuick.Layouts
import org.kde.kirigami as Kirigami
import "Words.js" as Words

ColumnLayout {
    id: view
    required property var page
    readonly property Look look: Look {}
    readonly property var hz: page.cfg.hz || {on: false}
    readonly property var screens: page.dev.screens || []
    readonly property var able: Words.switchable(page.dev)
    readonly property bool possible: able.length > 0
    readonly property int highest: Math.max(0, ...able.map(s => s.rates[s.rates.length - 1]))
    spacing: 12

    component Quiet: QQC2.Label { color: view.look.muted; wrapMode: Text.WordWrap; textFormat: Text.PlainText; Layout.fillWidth: true }

    // With one screen these are its real rates. With several, each screen gets the nearest rate it has.
    readonly property var options: {
        const usual = ["normal", "Your usual rate"]
        if (able.length !== 1) return [usual, ["saver", "Battery-friendly rate"], ["60", "60 Hz or lower"], ["max", "Highest rate"]]
        const s = able[0]
        return [usual].concat(s.rates.map(r => [r === s.saver_hz ? "saver" : r === highest ? "max" : String(r), r + " Hz"]))
    }
    function place(value) {
        const at = options.findIndex(o => o[0] === value)
        if (at >= 0 || able.length !== 1 || value === "normal") return at
        return options.findIndex(o => o[0] !== "normal" && Words.rateOn(o[0], able[0]) === Words.rateOn(value, able[0]))
    }

    ColumnLayout {
        spacing: 0
        Kirigami.Heading { level: 1; text: "Screen"; font.weight: Font.DemiBold }
        Quiet { text: "A lower Hz saves power. A higher Hz makes movement smoother." }
    }

    Panel {
        Layout.fillWidth: true
        contentItem: ColumnLayout {
            spacing: 10
            RowLayout {
                spacing: 12
                Toggle {
                    checked: view.hz.on
                    enabled: view.possible
                    Accessible.name: "Dynamic Hz"
                    onToggled: { view.page.change(c => c.hz.on = checked); checked = Qt.binding(() => view.hz.on) }
                }
                ColumnLayout {
                    spacing: 0
                    QQC2.Label { text: "Dynamic Hz"; font.weight: Font.DemiBold; color: view.look.text }
                    Quiet {
                        text: !view.possible ? Words.why("refresh", view.page.dev) + ", so there is nothing to switch."
                            : view.hz.on ? "The screen's Hz follows what you are doing." : "Off. The screen's Hz stays as it is, unless one of your rules sets it."
                    }
                }
            }
            Rectangle { visible: rows.visible; implicitHeight: 1; Layout.fillWidth: true; color: view.look.edge }
            ColumnLayout {
                id: rows
                visible: view.possible && view.hz.on
                spacing: 8
                Repeater {
                    model: [["battery", "On battery", true], ["battery_video", "Video or call on battery", true], ["battery_game", "Steam game on battery", true],
                            ["plugged", "Plugged in", false], ["game", "Steam game, plugged in", false]].filter(s => view.page.hasBattery || !s[2])
                    RowLayout {
                        id: row
                        required property var modelData
                        QQC2.Label { text: view.page.hasBattery ? row.modelData[1] : row.modelData[0] === "game" ? "Steam game" : "Normal use"; color: view.look.text; Layout.fillWidth: true; elide: Text.ElideRight }
                        Picker {
                            Layout.preferredWidth: Kirigami.Units.gridUnit * 11
                            Accessible.name: row.modelData[1]
                            model: view.options.map(o => o[1])
                            currentIndex: view.place(view.hz[row.modelData[0]])
                            onActivated: i => { const v = view.options[i][0], k = row.modelData[0]; view.page.change(c => c.hz[k] = v) }
                        }
                    }
                }
                Quiet {
                    font: Kirigami.Theme.smallFont
                    text: "Each switch can blink the screen for a moment. So a video or game counts after 5 seconds and until a minute after it ends. "
                        + "If you change the Hz yourself, your choice stays until the situation changes."
                }
            }
            QQC2.Label {
                readonly property var d: view.page.now.decision.refresh
                visible: view.possible && !!d
                text: visible ? (view.page.now.control && view.page.now.control.running ? "Now: " : "Would use now: ") + Words.hz(d.value, view.page.dev) + " (" + d.because.replace("Dynamic Hz, ", "") + ")" : ""
                textFormat: Text.PlainText
                font.weight: Font.DemiBold
                wrapMode: Text.WordWrap
                Layout.fillWidth: true
            }
            Quiet { visible: view.possible && !(view.page.now.control && view.page.now.control.on); text: "Full control is off, so the screen is not changed. You can turn it on under Overview." }
        }
    }

    Repeater {
        model: view.screens
        Panel {
            id: card
            required property var modelData
            readonly property var s: modelData
            Layout.fillWidth: true
            contentItem: ColumnLayout {
                spacing: 4
                Kirigami.Heading { level: 3; text: card.s.label; textFormat: Text.PlainText; elide: Text.ElideRight; Layout.fillWidth: true }
                QQC2.Label { text: card.s.current_hz + " Hz now. " + (card.s.rates.length > 1 ? "It can run at " + Words.list(card.s.rates.map(String)) + " Hz." : "It has no other rate."); wrapMode: Text.WordWrap; Layout.fillWidth: true }
                Quiet {
                    visible: card.s.rates.length > 1
                    text: card.s.rates[card.s.rates.length - 1] > 60
                        ? "Going down to " + card.s.saver_hz + " Hz on battery can make a clear difference. How much depends on the screen."
                        : "Expect a small gain from " + card.s.saver_hz + " Hz, because this screen doesn't go above " + card.s.rates[card.s.rates.length - 1] + " Hz. Scrolling looks a little less smooth."
                }
                Quiet {
                    text: ({
                        "automatic": "Adaptive sync is on for full-screen apps. The screen then follows the app's own speed, on top of the Hz above.",
                        "always": "Adaptive sync is always on. The screen follows what is shown, on top of the Hz above.",
                        "never": "The screen can do adaptive sync, but it is off. You can turn it on in KDE's Display settings."
                    })[card.s.adaptive] || "No adaptive sync here, so switching between fixed rates is what is left."
                }
            }
        }
    }
}
