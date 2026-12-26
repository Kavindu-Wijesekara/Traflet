import QtQuick
import QtQuick.Layouts
import org.kde.plasma.components as PlasmaComponents
import org.kde.plasma.extras as PlasmaExtras
import org.kde.kirigami as Kirigami

import "../code/logic.js" as Logic

PlasmaExtras.Representation {
    id: popup

    required property var widget

    readonly property var status: widget.status
    readonly property var points: widget.points
    readonly property var nowApps: widget.nowApps
    readonly property var todayApps: status ? status.today : []
    readonly property var plan: status ? status.plan : null
    readonly property string planState: Logic.planState(plan)

    Layout.minimumWidth: Kirigami.Units.gridUnit * 18
    Layout.minimumHeight: Kirigami.Units.gridUnit * 20
    Layout.preferredWidth: Kirigami.Units.gridUnit * 22
    Layout.preferredHeight: Kirigami.Units.gridUnit * 30

    collapseMarginsHint: true

    function day(text) {
        const parts = text.split("-");
        return new Date(parts[0], parts[1] - 1, parts[2]).toLocaleDateString(Qt.locale(), "d MMM");
    }

    component SectionTitle: Kirigami.Heading {
        Layout.fillWidth: true
        Layout.topMargin: Kirigami.Units.largeSpacing
        level: 5
        opacity: 0.7
    }

    component Hint: PlasmaComponents.Label {
        Layout.fillWidth: true
        font: Kirigami.Theme.smallFont
        opacity: 0.6
        wrapMode: Text.WordWrap
    }

    component Card: Rectangle {
        default property alias content: inner.data

        Layout.fillWidth: true
        implicitHeight: inner.implicitHeight + Kirigami.Units.largeSpacing * 2
        radius: Kirigami.Units.cornerRadius
        color: Qt.alpha(Kirigami.Theme.textColor, 0.05)
        border.color: Qt.alpha(Kirigami.Theme.textColor, 0.1)

        ColumnLayout {
            id: inner
            anchors.fill: parent
            anchors.margins: Kirigami.Units.largeSpacing
            spacing: Kirigami.Units.smallSpacing
        }
    }

    component Speed: ColumnLayout {
        id: figure

        property string label
        property real value
        property color color

        Layout.fillWidth: true
        Layout.preferredWidth: 1
        spacing: 0

        PlasmaComponents.Label {
            text: figure.label
            color: figure.color
            font: Kirigami.Theme.smallFont
        }
        PlasmaComponents.Label {
            text: popup.widget.live ? Logic.speed(figure.value) : "\u2013"
            font.pixelSize: Kirigami.Theme.defaultFont.pixelSize * 2
            font.weight: Font.DemiBold
            font.features: { "tnum": 1 }
        }
    }

    contentItem: PlasmaComponents.ScrollView {
        id: scroll

        contentWidth: availableWidth
        PlasmaComponents.ScrollBar.horizontal.policy: PlasmaComponents.ScrollBar.AlwaysOff

        ColumnLayout {
            width: scroll.availableWidth - Kirigami.Units.largeSpacing * 2
            x: Kirigami.Units.largeSpacing
            spacing: Kirigami.Units.smallSpacing

            Kirigami.InlineMessage {
                Layout.fillWidth: true
                Layout.topMargin: Kirigami.Units.largeSpacing
                visible: popup.widget.problem !== ""
                type: Kirigami.MessageType.Warning
                text: popup.widget.problem
            }

            Card {
                Layout.topMargin: Kirigami.Units.largeSpacing

                RowLayout {
                    Layout.fillWidth: true
                    spacing: Kirigami.Units.largeSpacing

                    Speed {
                        label: "\u2193 " + i18n("Download")
                        value: popup.widget.down
                        color: popup.widget.downColor
                    }
                    Speed {
                        label: "\u2191 " + i18n("Upload")
                        value: popup.widget.up
                        color: popup.widget.upColor
                    }
                }

                Item {
                    Layout.fillWidth: true
                    Layout.preferredHeight: Kirigami.Units.gridUnit * 5
                    Layout.topMargin: Kirigami.Units.smallSpacing

                    // Gridlines at half and full scale.
                    Repeater {
                        model: [0, 0.5, 1]
                        Rectangle {
                            required property real modelData
                            y: Math.round((parent.height - 1) * modelData)
                            width: parent.width
                            height: 1
                            color: Qt.alpha(Kirigami.Theme.textColor, 0.1)
                        }
                    }
                    SpeedGraph {
                        id: graph
                        anchors.fill: parent
                        points: popup.points
                        downColor: popup.widget.downColor
                        upColor: popup.widget.upColor
                    }
                    Hint {
                        anchors.centerIn: parent
                        width: implicitWidth
                        visible: popup.points.length < 2
                        text: i18n("No recent readings")
                    }
                }

                RowLayout {
                    Layout.fillWidth: true

                    Hint {
                        text: i18n("5 min ago")
                    }
                    Hint {
                        horizontalAlignment: Text.AlignHCenter
                        text: popup.points.length > 1 ? i18n("scale %1", Logic.speed(graph.scaleTop)) : ""
                    }
                    Hint {
                        horizontalAlignment: Text.AlignRight
                        text: i18n("now")
                    }
                }
            }

            Card {
                visible: popup.status !== null

                RowLayout {
                    Layout.fillWidth: true

                    PlasmaComponents.Label {
                        Layout.fillWidth: true
                        text: i18n("Today")
                        opacity: 0.7
                    }
                    Kirigami.Heading {
                        level: 2
                        text: popup.status ? Logic.bytes(popup.status.today_rx + popup.status.today_tx) : ""
                    }
                }
                Hint {
                    horizontalAlignment: Text.AlignRight
                    text: popup.status
                        ? i18n("%1 down, %2 up", Logic.bytes(popup.status.today_rx), Logic.bytes(popup.status.today_tx))
                        : ""
                }

                ColumnLayout {
                    Layout.topMargin: Kirigami.Units.smallSpacing
                    visible: popup.planState !== "none"
                    spacing: 2

                    Rectangle {
                        Layout.fillWidth: true
                        Layout.preferredHeight: Kirigami.Units.smallSpacing * 2
                        radius: height / 2
                        color: Qt.alpha(Kirigami.Theme.textColor, 0.1)

                        Rectangle {
                            width: popup.planState === "none" ? 0
                                : parent.width * Math.min(1, popup.plan.used / popup.plan.limit_bytes)
                            height: parent.height
                            radius: parent.radius
                            color: popup.planState === "over" ? Kirigami.Theme.negativeTextColor
                                : popup.planState === "warning" ? Kirigami.Theme.neutralTextColor
                                : Kirigami.Theme.highlightColor
                        }
                    }
                    Hint {
                        text: popup.planState === "none" ? ""
                            : i18n("%1 of %2 used, period ends %3", Logic.bytes(popup.plan.used),
                                   Logic.bytes(popup.plan.limit_bytes), popup.day(popup.plan.period_end))
                    }
                    Hint {
                        // Words as well as colour, for the two states that need attention.
                        text: popup.planState === "over" ? i18n("Limit reached")
                            : popup.planState === "warning"
                                ? i18n("On course for %1, over your limit", Logic.bytes(popup.plan.projected))
                            : popup.planState === "ok"
                                ? i18n("On course for %1", Logic.bytes(popup.plan.projected))
                            : ""
                    }
                }
            }

            SectionTitle {
                visible: popup.widget.live
                text: i18n("Using the network now")
            }
            Hint {
                visible: popup.widget.live && popup.nowApps.length === 0
                text: i18n("Nothing is using the network")
            }
            Repeater {
                model: popup.nowApps
                AppRow {
                    required property var modelData
                    Layout.fillWidth: true
                    name: modelData.name
                    icon: modelData.icon || ""
                    detail: "\u2193 " + Logic.speed(modelData.down) + "   \u2191 " + Logic.speed(modelData.up)
                }
            }

            SectionTitle {
                visible: popup.status !== null
                text: i18n("Top apps today")
            }
            Hint {
                visible: popup.status !== null && popup.todayApps.length === 0
                text: i18n("No data used yet today")
            }
            Repeater {
                model: popup.todayApps
                AppRow {
                    required property var modelData
                    Layout.fillWidth: true
                    name: modelData.name
                    icon: modelData.icon || ""
                    detail: Logic.bytes(modelData.rx + modelData.tx)
                    // Relative to the largest app, which is first.
                    share: (modelData.rx + modelData.tx)
                        / Math.max(1, popup.todayApps[0].rx + popup.todayApps[0].tx)
                }
            }
        }
    }

    footer: PlasmaExtras.PlasmoidHeading {
        position: PlasmaComponents.ToolBar.Footer

        contentItem: RowLayout {
            Item {
                Layout.fillWidth: true
            }
            PlasmaComponents.Button {
                icon.name: "traflet"
                text: i18n("Open Traflet")
                onClicked: popup.widget.openApp()
            }
        }
    }
}
