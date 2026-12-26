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
    // Two rows need this much panel height to stay readable.
    readonly property bool stacked: vertical || height >= Kirigami.Theme.smallFont.pixelSize * 2.3
    readonly property real textSize: {
        if (vertical)
            return Kirigami.Theme.smallFont.pixelSize;
        const rows = stacked ? 2 : 1;
        return Math.max(8, Math.min(Kirigami.Theme.defaultFont.pixelSize,
                                    Math.floor(height / rows * 0.72)));
    }
    // Room for the widest reading, so the panel does not shift as speeds change.
    readonly property real valueWidth: Math.ceil(widest.advanceWidth)
    readonly property real arrowWidth: Math.ceil(arrow.advanceWidth) + Kirigami.Units.smallSpacing
    readonly property real contentWidth: (arrowWidth + valueWidth) * (stacked ? 1 : 2)
        + (stacked ? 0 : Kirigami.Units.largeSpacing) + Kirigami.Units.smallSpacing * 2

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
        text: "999 KB/s"
    }
    TextMetrics {
        id: arrow
        font.pixelSize: compact.textSize
        text: "\u2193"
    }

    SpeedGraph {
        anchors.fill: parent
        anchors.margins: 1
        visible: compact.widget.live
        points: compact.widget.points
        downColor: compact.widget.downColor
        upColor: compact.widget.upColor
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
            visible: !compact.vertical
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
                : compact.vertical ? reading.glyph + Logic.bytes(reading.value).replace(/ |B$/g, "")
                : Logic.speed(reading.value)
            color: compact.vertical ? reading.color : Kirigami.Theme.textColor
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
            color: compact.widget.downColor
        }
        Reading {
            Layout.fillWidth: true
            glyph: "\u2191"
            value: compact.widget.up
            color: compact.widget.upColor
        }
    }
}
