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
    property color ink: Kirigami.Theme.textColor
    property string dim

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
                color: row.ink
                textFormat: Text.PlainText
                elide: Text.ElideRight
            }
            PlasmaComponents.Label {
                text: row.detail
                color: row.dim || row.ink
                font: Kirigami.Theme.smallFont
                opacity: row.dim ? 1 : 0.75
            }
        }
        Rectangle {
            Layout.fillWidth: true
            Layout.preferredHeight: 3
            visible: row.share >= 0
            radius: height / 2
            color: Qt.alpha(row.ink, 0.1)

            Rectangle {
                width: parent.width * Math.max(0, Math.min(1, row.share))
                height: parent.height
                radius: parent.radius
                color: row.barColor
            }
        }
    }
}
