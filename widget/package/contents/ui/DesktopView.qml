import QtQuick
import QtQuick.Layouts
import org.kde.plasma.plasmoid
import org.kde.plasma.components as PlasmaComponents
import org.kde.kirigami as Kirigami

import "../code/logic.js" as Logic

// The desktop widget: shows as many of the enabled sections as fit the size the
// user gave it, in two columns when it is wide. The graph takes what is left.
Item {
    id: view

    required property var widget

    readonly property var config: Plasmoid.configuration
    readonly property color ink: widget.colors.text || Kirigami.Theme.textColor
    readonly property real gap: Kirigami.Units.smallSpacing
    readonly property bool wide: width >= Kirigami.Units.gridUnit * 30
    readonly property real columnWidth: wide ? (width - gap * 2) / 2 : width

    // A short widget gives up the graph's axis labels, then some graph height.
    readonly property bool roomy: height >= Kirigami.Units.gridUnit * 11
    readonly property real graphFloor: Kirigami.Units.gridUnit * 3
    // Card padding, speed figures, graph at its smallest and the axis labels.
    readonly property real speedBase: Kirigami.Units.largeSpacing * 2 + figure.implicitHeight
        + (config.showGraph ? graphFloor + gap * 2 + (roomy ? axis.implicitHeight + gap : 0) : 0)
    readonly property real warningHeight: warning.visible ? warning.implicitHeight + gap : 0

    readonly property var sizes: ({
        gap: gap,
        today: config.showToday ? todayCard.todayHeight : 0,
        // Alone, the limit needs a card of its own, with padding.
        plan: !config.showPlan || todayCard.planHeight === 0 ? 0
            : todayCard.planHeight + (config.showToday && todayCard.status ? gap : Kirigami.Units.largeSpacing * 2),
        title: title.implicitHeight,
        nowRow: nowSample.implicitHeight,
        topRow: topSample.implicitHeight,
        nowRows: config.showNow && widget.live
            ? Math.min(config.appCount, Math.max(1, widget.nowApps.length)) : 0,
        topRows: config.showTop && widget.status
            ? Math.min(config.appCount, Math.max(1, widget.status.today.length)) : 0
    })
    readonly property var leftFit: Logic.fitSections(height - warningHeight - speedBase,
        wide ? Object.assign({}, sizes, { nowRows: 0, topRows: 0 }) : sizes)
    readonly property var rightFit: Logic.fitSections(height - warningHeight,
        Object.assign({}, sizes, { today: 0, plan: 0 }))
    readonly property var appFit: wide ? rightFit : leftFit
    readonly property bool twoColumns: wide && (rightFit.nowRows > 0 || rightFit.topRows > 0)

    // Never drawn: the heights the fit is worked out from.
    Item {
        visible: false

        ColumnLayout {
            id: figure
            spacing: 0
            PlasmaComponents.Label {
                text: "Ag"
                font: Kirigami.Theme.smallFont
            }
            PlasmaComponents.Label {
                text: "Ag"
                font.pixelSize: Kirigami.Theme.defaultFont.pixelSize * 2
                font.weight: Font.DemiBold
            }
        }
        Hint {
            id: axis
            text: "Ag"
        }
        Kirigami.Heading {
            id: title
            level: 5
            text: "Ag"
        }
        AppRow {
            id: nowSample
            name: "Ag"
            detail: "Ag"
        }
        AppRow {
            id: topSample
            name: "Ag"
            detail: "Ag"
            share: 0
        }
    }

    Hint {
        id: warning
        width: parent.width
        ink: view.ink
        opacity: 1
        visible: view.widget.problem !== ""
        maximumLineCount: 3
        elide: Text.ElideRight
        text: "\u26a0 " + view.widget.problem
    }

    RowLayout {
        anchors.fill: parent
        anchors.topMargin: view.warningHeight
        spacing: view.gap * 2

        ColumnLayout {
            Layout.fillWidth: true
            Layout.fillHeight: true
            Layout.preferredWidth: 1
            spacing: view.gap

            SpeedCard {
                widget: view.widget
                Layout.fillWidth: true
                // With no graph there is nothing to stretch.
                Layout.fillHeight: view.config.showGraph
                showGraph: view.config.showGraph
                showAxis: view.roomy
                graphHeight: view.graphFloor
                showButton: view.columnWidth >= Kirigami.Units.gridUnit * 16
            }
            TodayCard {
                id: todayCard
                widget: view.widget
                Layout.fillWidth: true
                visible: view.leftFit.today || view.leftFit.plan
                withToday: view.leftFit.today
                withPlan: view.leftFit.plan
            }
            AppList {
                widget: view.widget
                Layout.fillWidth: true
                visible: !view.wide && rows > 0
                rows: view.leftFit.nowRows
            }
            AppList {
                widget: view.widget
                Layout.fillWidth: true
                today: true
                visible: !view.wide && rows > 0
                rows: view.leftFit.topRows
            }
            Item {
                Layout.fillHeight: true
                visible: !view.config.showGraph
            }
        }

        ColumnLayout {
            Layout.fillWidth: true
            Layout.fillHeight: true
            Layout.preferredWidth: 1
            visible: view.twoColumns
            spacing: view.gap

            AppList {
                widget: view.widget
                Layout.fillWidth: true
                visible: rows > 0
                rows: view.rightFit.nowRows
            }
            AppList {
                widget: view.widget
                Layout.fillWidth: true
                today: true
                visible: rows > 0
                rows: view.rightFit.topRows
            }
            Item {
                Layout.fillHeight: true
            }
        }
    }
}
