import QtQuick
import QtQuick.Layouts
import org.kde.plasma.components as PlasmaComponents
import org.kde.kirigami as Kirigami

PlasmaComponents.Label {
    property color ink: Kirigami.Theme.textColor
    // A palette's secondary text colour, empty to fade the text colour instead.
    property string dim

    Layout.fillWidth: true
    color: dim || ink
    font: Kirigami.Theme.smallFont
    opacity: dim ? 1 : 0.6
    wrapMode: Text.WordWrap
}
