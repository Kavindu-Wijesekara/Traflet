import QtQuick
import QtQuick.Layouts
import org.kde.plasma.components as PlasmaComponents
import org.kde.kirigami as Kirigami

import "../code/logic.js" as Logic

// Both speeds now, over a graph of the last five minutes.
Card {
    id: card

    property bool showGraph: true
    property bool showAxis: true
    // The graph takes any height the card is given beyond this.
    property real graphHeight: Kirigami.Units.gridUnit * 5
    property bool showButton: false

    component Speed: ColumnLayout {
        id: figure

        property string label
        property real value
        property color color

        Layout.fillWidth: true
        Layout.preferredWidth: 1
        Layout.minimumWidth: 0
        spacing: 0

        PlasmaComponents.Label {
            Layout.fillWidth: true
            text: figure.label
            color: figure.color
            font: Kirigami.Theme.smallFont
            elide: Text.ElideRight
        }
        PlasmaComponents.Label {
            Layout.fillWidth: true
            text: card.widget.live ? Logic.speed(figure.value, card.widget.binary) : "\u2013"
            color: card.ink
            font.pixelSize: Kirigami.Theme.defaultFont.pixelSize * 2
            font.weight: Font.DemiBold
            font.features: { "tnum": 1 }
            fontSizeMode: Text.HorizontalFit
            minimumPixelSize: 8
        }
    }

    RowLayout {
        Layout.fillWidth: true
        spacing: Kirigami.Units.largeSpacing

        Speed {
            label: "\u2193 " + i18n("Download")
            value: card.widget.down
            color: card.widget.downColor
        }
        Speed {
            label: "\u2191 " + i18n("Upload")
            value: card.widget.up
            color: card.widget.upColor
        }
        ThemedButton {
            Layout.alignment: Qt.AlignTop
            visible: card.showButton
            ink: card.ink
            onClicked: card.widget.openApp()
        }
    }

    Item {
        Layout.fillWidth: true
        Layout.fillHeight: true
        Layout.preferredHeight: card.graphHeight
        Layout.minimumHeight: 0
        Layout.topMargin: Kirigami.Units.smallSpacing
        visible: card.showGraph

        // Gridlines at half and full scale.
        Repeater {
            model: [0, 0.5, 1]
            Rectangle {
                required property real modelData
                y: Math.round((parent.height - 1) * modelData)
                width: parent.width
                height: 1
                color: Qt.alpha(card.ink, 0.1)
            }
        }
        SpeedGraph {
            id: graph
            anchors.fill: parent
            points: card.widget.points
            binary: card.widget.binary
            downColor: card.widget.downColor
            upColor: card.widget.upColor
        }
        Hint {
            anchors.centerIn: parent
            width: implicitWidth
            ink: card.ink
            dim: card.widget.colors.dim
            // No room for words in the smallest desktop graph.
            visible: card.widget.points.length < 2 && parent.height > implicitHeight * 2
            text: i18n("No recent readings")
        }
    }

    RowLayout {
        Layout.fillWidth: true
        visible: card.showGraph && card.showAxis

        Hint {
            ink: card.ink
            dim: card.widget.colors.dim
            text: i18n("5 min ago")
        }
        Hint {
            ink: card.ink
            dim: card.widget.colors.dim
            horizontalAlignment: Text.AlignHCenter
            text: card.widget.points.length > 1
                ? i18n("scale %1", Logic.speed(graph.scaleTop, card.widget.binary)) : ""
        }
        Hint {
            ink: card.ink
            dim: card.widget.colors.dim
            horizontalAlignment: Text.AlignRight
            text: i18n("now")
        }
    }
}
