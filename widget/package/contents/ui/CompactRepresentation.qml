import QtQuick
import QtQuick.Layouts
import org.kde.plasma.plasmoid
import org.kde.plasma.core as PlasmaCore
import org.kde.plasma.components as PlasmaComponents
import org.kde.kirigami as Kirigami

import "../code/logic.js" as Logic

// The panel item: both speeds over a faint graph of the last five minutes.
MouseArea {
    id: compact

    required property var widget

    readonly property bool vertical: Plasmoid.formFactor === PlasmaCore.Types.Vertical
    readonly property var config: Plasmoid.configuration
    readonly property bool downOnly: config.panelStyle === "down"
    readonly property bool arrows: config.panelArrows
    readonly property real scaling: config.textScale / 100
    readonly property bool stacked: Logic.stacked(config.panelStyle, vertical, height,
                                                  Kirigami.Theme.smallFont.pixelSize)
    readonly property real textSize: vertical
        ? Math.round(Kirigami.Theme.smallFont.pixelSize * scaling)
        : Logic.textSize(Kirigami.Theme.defaultFont.pixelSize, height, stacked && !downOnly ? 2 : 1, scaling)
    // Without arrows the colour is what tells the two apart.
    readonly property color plainText: Kirigami.Theme.textColor

    // The panel's background is Plasma's, so the mode does not apply here: a
    // theme's colours are picked for the panel and moved as far as needed to
    // read on it.
    readonly property var panelColors: Logic.theme(config.theme, "system",
        Logic.isDark(String(Kirigami.Theme.backgroundColor)),
        String(config.customDown), String(config.customUp))
    function onPanel(color, plasma) {
        if (color === "")
            return plasma;
        return config.theme === "custom" ? color
            : Logic.readable(color, String(Kirigami.Theme.backgroundColor));
    }
    readonly property color downColor: onPanel(panelColors.down, Kirigami.Theme.highlightColor)
    readonly property color upColor: onPanel(panelColors.up, Kirigami.Theme.positiveTextColor)

    // Room for the widest reading, so the panel does not shift as speeds change.
    readonly property real valueWidth: Math.ceil(widest.advanceWidth)
    readonly property real arrowWidth: arrows ? Math.ceil(arrow.advanceWidth) + Kirigami.Units.smallSpacing : 0
    readonly property bool pair: !stacked && !downOnly
    readonly property real contentWidth: (arrowWidth + valueWidth) * (pair ? 2 : 1)
        + (pair ? Kirigami.Units.largeSpacing : 0) + Kirigami.Units.smallSpacing * 2

    Layout.minimumWidth: vertical ? 0 : contentWidth
    Layout.preferredWidth: vertical ? -1 : contentWidth
    Layout.maximumWidth: vertical ? Infinity : contentWidth
    Layout.minimumHeight: vertical ? Math.ceil(textSize * 3) : 0
    Layout.maximumHeight: vertical ? Math.ceil(textSize * 3) : Infinity

    Accessible.name: widget.toolTipSubText
    Accessible.role: Accessible.Button

    property bool wasExpanded: false
    onPressed: wasExpanded = widget.expanded
    onClicked: widget.expanded = !wasExpanded

    TextMetrics {
        id: widest
        font.pixelSize: compact.textSize
        font.features: { "tnum": 1 }
        text: compact.widget.binary ? "1023 KiB/s" : "999 KB/s"
    }
    TextMetrics {
        id: arrow
        font.pixelSize: compact.textSize
        text: "\u2193"
    }

    SpeedGraph {
        anchors.fill: parent
        anchors.margins: 1
        visible: compact.widget.live && compact.config.panelGraph
        binary: compact.widget.binary
        // Nothing to work out while the graph is switched off.
        points: visible ? compact.widget.points : []
        downColor: compact.downColor
        upColor: compact.upColor
        lineWidth: 1
        fillOpacity: 0.3
        opacity: 0.35
    }

    component Reading: RowLayout {
        id: reading

        property string glyph
        property real value
        property color color

        spacing: Kirigami.Units.smallSpacing

        PlasmaComponents.Label {
            // A vertical panel has no room beside the figure, so the arrow joins it.
            visible: !compact.vertical && compact.arrows
            text: reading.glyph
            color: reading.color
            font.pixelSize: compact.textSize
            font.bold: true
        }
        PlasmaComponents.Label {
            Layout.fillWidth: true
            Layout.preferredWidth: compact.vertical ? -1 : compact.valueWidth
            // A vertical panel is too narrow for units in full.
            text: !compact.widget.live ? "\u2013"
                : compact.vertical ? (compact.arrows ? reading.glyph : "")
                    + Logic.short(reading.value, compact.widget.binary)
                : Logic.speed(reading.value, compact.widget.binary)
            color: compact.vertical || !compact.arrows ? reading.color : compact.plainText
            font.pixelSize: compact.textSize
            font.features: { "tnum": 1 }
            fontSizeMode: Text.HorizontalFit
            minimumPixelSize: 6
            horizontalAlignment: compact.vertical ? Text.AlignHCenter : Text.AlignRight
        }
    }

    GridLayout {
        anchors.centerIn: parent
        width: compact.vertical ? compact.width : implicitWidth
        columns: compact.stacked ? 1 : 2
        rowSpacing: 0
        columnSpacing: Kirigami.Units.largeSpacing
        opacity: compact.widget.live ? 1 : 0.6

        Reading {
            Layout.fillWidth: true
            glyph: "\u2193"
            value: compact.widget.down
            color: compact.downColor
        }
        Reading {
            Layout.fillWidth: true
            visible: !compact.downOnly
            glyph: "\u2191"
            value: compact.widget.up
            color: compact.upColor
        }
    }
}
