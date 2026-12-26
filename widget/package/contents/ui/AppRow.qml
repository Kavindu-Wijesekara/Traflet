import QtQuick
import QtQuick.Layouts
import org.kde.plasma.components as PlasmaComponents
import org.kde.kirigami as Kirigami

// One app: icon, name and figures, with an optional bar for its share.
RowLayout {
    id: row

    property string name
    property string icon
    property string detail
    property real share: -1
    property color barColor: Kirigami.Theme.highlightColor

    spacing: Kirigami.Units.smallSpacing

    Kirigami.Icon {
        Layout.preferredWidth: Kirigami.Units.iconSizes.smallMedium
        Layout.preferredHeight: Kirigami.Units.iconSizes.smallMedium
        source: row.icon || "application-x-executable"
        fallback: "application-x-executable"
    }
    ColumnLayout {
        Layout.fillWidth: true
        spacing: 2

        RowLayout {
            spacing: Kirigami.Units.largeSpacing

            PlasmaComponents.Label {
                Layout.fillWidth: true
                text: row.name
                textFormat: Text.PlainText
                elide: Text.ElideRight
            }
            PlasmaComponents.Label {
                text: row.detail
                font: Kirigami.Theme.smallFont
                opacity: 0.75
            }
        }
        Rectangle {
            Layout.fillWidth: true
            Layout.preferredHeight: 3
            visible: row.share >= 0
            radius: height / 2
            color: Qt.alpha(Kirigami.Theme.textColor, 0.1)

            Rectangle {
                width: parent.width * Math.max(0, Math.min(1, row.share))
                height: parent.height
                radius: parent.radius
                color: row.barColor
            }
        }
    }
}
