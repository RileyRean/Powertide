// Takes one reading a minute for the usage history, and one straight away when the charger changes.
import QtQuick
import org.kde.plasma.plasma5support as P5Support

Item {
    id: recorder
    property bool pluggedIn
    visible: false

    function read() { exec.connectSource("/usr/bin/powertide sample") }
    // The charger is reported a moment before the battery readings follow.
    onPluggedInChanged: soon.restart()

    P5Support.DataSource {
        id: exec
        engine: "executable"
        onNewData: cmd => disconnectSource(cmd)
    }
    Timer { id: soon; interval: 3000; onTriggered: recorder.read() }
    Timer { interval: 60000; running: true; repeat: true; triggeredOnStart: true; onTriggered: recorder.read() }
}
