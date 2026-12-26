import QtQuick
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

// A framed box. Also the source of the text colour for what is inside it.
Rectangle {
    id: card

    required property var widget
    readonly property color ink: widget.colors.text || Kirigami.Theme.textColor
    default property alias content: inner.data

    implicitHeight: inner.implicitHeight + Kirigami.Units.largeSpacing * 2
    radius: Kirigami.Units.cornerRadius
    color: Qt.alpha(ink, 0.05)
    border.color: Qt.alpha(ink, 0.1)

    ColumnLayout {
        id: inner
        anchors.fill: parent
        anchors.margins: Kirigami.Units.largeSpacing
        spacing: Kirigami.Units.smallSpacing
    }
}
