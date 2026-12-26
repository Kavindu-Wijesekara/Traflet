import QtQuick
import QtQuick.Layouts
import org.kde.plasma.plasmoid
import org.kde.plasma.components as PlasmaComponents
import org.kde.plasma.extras as PlasmaExtras
import org.kde.kirigami as Kirigami

// The panel popup, or the whole widget when it sits on the desktop.
PlasmaExtras.Representation {
    id: full

    required property var widget

    readonly property var config: Plasmoid.configuration
    readonly property bool desktop: widget.onDesktop
    readonly property var colors: widget.colors
    readonly property bool fixedColors: colors.bg !== ""
    readonly property color ink: colors.text || Kirigami.Theme.textColor

    Layout.minimumWidth: Kirigami.Units.gridUnit * (desktop ? 11 : 18)
    Layout.minimumHeight: Kirigami.Units.gridUnit * (desktop ? 8 : 20)
    Layout.preferredWidth: Kirigami.Units.gridUnit * 22
    Layout.preferredHeight: Kirigami.Units.gridUnit * 30

    collapseMarginsHint: true

    // Plasma keeps this alive after the popup closes. Building nothing while it
    // is off screen means no work on each reading then.
    readonly property bool shown: Window.window !== null && Window.window.visible

    // Behind everything, footer included. On the desktop this replaces Plasma's
    // background; in the popup it sits inside Plasma's frame.
    background: Rectangle {
        visible: full.fixedColors || (full.desktop && full.config.translucent)
        radius: Kirigami.Units.cornerRadius * 2
        color: Qt.alpha(full.colors.bg || Kirigami.Theme.backgroundColor,
                        full.config.translucent ? full.config.backgroundOpacity / 100 : 1)
    }

    contentItem: Loader {
        active: full.shown
        sourceComponent: full.desktop ? desktopView : popupView
    }

    Component {
        id: desktopView

        Item {
            DesktopView {
                anchors.fill: parent
                // Plasma's own background already leaves a margin.
                anchors.margins: full.widget.ownBackground ? Kirigami.Units.largeSpacing : 0
                widget: full.widget
            }
        }
    }

    Component {
        id: popupView

        PlasmaComponents.ScrollView {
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
                    visible: full.widget.problem !== ""
                    type: Kirigami.MessageType.Warning
                    text: full.widget.problem
                }
                SpeedCard {
                    widget: full.widget
                    Layout.fillWidth: true
                    Layout.topMargin: Kirigami.Units.largeSpacing
                    showGraph: full.config.showGraph
                }
                TodayCard {
                    widget: full.widget
                    Layout.fillWidth: true
                    visible: status !== null
                        && (full.config.showToday || (full.config.showPlan && planState !== "none"))
                    withToday: full.config.showToday
                    withPlan: full.config.showPlan
                }
                AppList {
                    widget: full.widget
                    Layout.fillWidth: true
                    Layout.topMargin: Kirigami.Units.largeSpacing
                    visible: full.config.showNow && available
                    rows: full.config.appCount
                }
                AppList {
                    widget: full.widget
                    Layout.fillWidth: true
                    Layout.topMargin: Kirigami.Units.largeSpacing
                    today: true
                    visible: full.config.showTop && available
                    rows: full.config.appCount
                }
                ThemedButton {
                    Layout.alignment: Qt.AlignRight
                    Layout.topMargin: Kirigami.Units.largeSpacing
                    Layout.bottomMargin: Kirigami.Units.largeSpacing
                    visible: full.fixedColors
                    ink: full.ink
                    text: i18n("Open Traflet")
                    onClicked: full.widget.openApp()
                }
            }
        }
    }

    footer: PlasmaExtras.PlasmoidHeading {
        visible: !full.desktop && !full.fixedColors
        position: PlasmaComponents.ToolBar.Footer

        contentItem: RowLayout {
            Item {
                Layout.fillWidth: true
            }
            PlasmaComponents.Button {
                icon.name: "traflet"
                text: i18n("Open Traflet")
                onClicked: full.widget.openApp()
            }
        }
    }
}
