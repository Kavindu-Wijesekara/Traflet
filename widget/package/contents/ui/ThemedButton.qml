import QtQuick
import org.kde.plasma.components as PlasmaComponents
import org.kde.kirigami as Kirigami

// "Open Traflet" in the theme's own colours. Plasma's buttons take the Plasma
// theme's, which do not read on a fixed background.
Rectangle {
    id: button

    property color ink
    property string text
    signal clicked

    implicitWidth: row.implicitWidth + Kirigami.Units.smallSpacing * 2
    implicitHeight: row.implicitHeight + Kirigami.Units.smallSpacing * 2
    radius: Kirigami.Units.cornerRadius
    color: Qt.alpha(ink, mouse.containsMouse || activeFocus ? 0.15 : 0.05)
    border.color: Qt.alpha(ink, activeFocus ? 0.6 : 0.15)
    activeFocusOnTab: true

    Accessible.role: Accessible.Button
    Accessible.name: i18n("Open Traflet")
    Accessible.onPressAction: clicked()
    Keys.onReturnPressed: clicked()
    Keys.onSpacePressed: clicked()

    Row {
        id: row
        anchors.centerIn: parent
        spacing: Kirigami.Units.smallSpacing

        Kirigami.Icon {
            width: Kirigami.Units.iconSizes.small
            height: width
            source: "traflet"
        }
        PlasmaComponents.Label {
            visible: button.text !== ""
            text: button.text
            color: button.ink
        }
    }

    MouseArea {
        id: mouse
        anchors.fill: parent
        hoverEnabled: true
        onClicked: button.clicked()
    }
}
