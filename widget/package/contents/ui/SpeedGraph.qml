import QtQuick
import QtQuick.Shapes

import "../code/logic.js" as Logic

// Download and upload over the last five minutes, each a line with a soft fill.
Item {
    id: graph

    property var points: []
    property bool binary: false
    property color downColor
    property color upColor
    property real lineWidth: 2
    property real fillOpacity: 0.25

    readonly property real scaleTop: Logic.axisTop(Logic.peak(points), binary)

    component Series: Shape {
        id: series

        property string field
        property color color

        readonly property var line: Logic.linePoints(graph.points, field, width, height, graph.scaleTop)
            .map(p => Qt.point(p.x, p.y))

        anchors.fill: parent
        preferredRendererType: Shape.CurveRenderer
        visible: line.length > 1

        ShapePath {
            strokeWidth: -1
            strokeColor: "transparent"
            fillGradient: LinearGradient {
                y1: 0
                y2: series.height
                GradientStop {
                    position: 0
                    color: Qt.alpha(series.color, graph.fillOpacity)
                }
                GradientStop {
                    position: 1
                    color: Qt.alpha(series.color, 0)
                }
            }
            PathPolyline {
                path: series.line.length > 1
                    ? [Qt.point(series.line[0].x, series.height), ...series.line,
                       Qt.point(series.line[series.line.length - 1].x, series.height)]
                    : []
            }
        }
        ShapePath {
            strokeWidth: graph.lineWidth
            strokeColor: series.color
            fillColor: "transparent"
            capStyle: ShapePath.RoundCap
            joinStyle: ShapePath.RoundJoin
            PathPolyline {
                path: series.line
            }
        }
    }

    Series {
        field: "down"
        color: graph.downColor
    }
    Series {
        field: "up"
        color: graph.upColor
    }
}
