// Powertide's colours, after RogControl's window: greys, plus the colour of the power mode. One set for dark themes, one for light.
import QtQuick
import org.kde.kirigami as Kirigami

QtObject {
    // Follows the theme's text colour, which is known on every kind of surface.
    readonly property bool dark: Kirigami.Theme.textColor.hslLightness > 0.5

    readonly property color base: dark ? "#24272c" : "#eceef1"
    readonly property color rail: dark ? "#1d2024" : "#e0e3e8"
    readonly property color card: dark ? "#2d3137" : "#ffffff"
    readonly property color field: dark ? "#1d2024" : "#f5f6f8"
    readonly property color edge: dark ? "#434953" : "#d3d7dd"
    readonly property color outline: dark ? "#6b7380" : "#7f8794"
    readonly property color hover: dark ? "#3a4049" : "#ced4dc"
    readonly property color pressed: dark ? "#4a515c" : "#bcc3cd"
    readonly property color text: dark ? "#f0f1f3" : "#1d2024"
    readonly property color muted: dark ? "#b2b9c3" : "#555c67"
    // The chosen one of several, the main button and a switch that is on.
    readonly property color accent: dark ? "#f0f1f3" : "#24272c"
    readonly property color accentText: dark ? "#16181b" : "#f0f1f3"
    readonly property color good: dark ? "#5cc49c" : "#1f7a58"
    readonly property color warn: dark ? "#f0c064" : "#8a5a00"
    readonly property color bad: dark ? "#f6a599" : "#b3261e"
    readonly property int radius: 6
    // The same in both themes: dark text on the colour of a mode, and the mode buttons' own dark strip.
    readonly property color onMode: "#111315"
    readonly property color strip: "#16181b"
    readonly property color stripText: "#f0f1f3"
    function mode(profile) { return ({"power-saver": "#5b9bd9", "balanced": "#3fae86", "performance": "#e0912a"})[profile] || "#98a2b0" }
}
