import QtQuick
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

import "../code/logic.js" as Logic

// A titled list of apps: their speed now, or today's data with a share bar.
ColumnLayout {
    id: list

    required property var widget
    property bool today: false
    property int rows: 5

    readonly property color ink: widget.colors.text || Kirigami.Theme.textColor
    readonly property var apps: today ? (widget.status ? widget.status.today : []) : widget.nowApps
    // Whether there is a reading to list at all.
    readonly property bool available: today ? widget.status !== null : widget.live

    // A narrow list shortens the speeds so app names stay readable.
    readonly property bool narrow: width < Kirigami.Units.gridUnit * 15

    function rate(value) {
        return narrow ? Logic.short(value, widget.binary) : Logic.speed(value, widget.binary);
    }

    spacing: Kirigami.Units.smallSpacing

    Kirigami.Heading {
        Layout.fillWidth: true
        level: 5
        color: list.widget.colors.dim || list.ink
        opacity: list.widget.colors.dim ? 1 : 0.7
        elide: Text.ElideRight
        text: list.today ? i18n("Top apps today") : i18n("Using the network now")
    }
    Hint {
        ink: list.ink
        dim: list.widget.colors.dim
        visible: list.apps.length === 0
        text: list.today ? i18n("No data used yet today") : i18n("Nothing is using the network")
    }
    Repeater {
        // A count, not the array, so rows are kept from one reading to the next.
        model: Math.min(list.apps.length, list.rows)
        AppRow {
            required property int index
            // Briefly missing while the list is shrinking.
            readonly property var app: list.apps[index] || ({ name: "", rx: 0, tx: 0, down: 0, up: 0 })
            Layout.fillWidth: true
            ink: list.ink
            dim: list.widget.colors.dim
            name: app.name
            icon: app.icon || ""
            detail: list.today ? Logic.bytes(app.rx + app.tx, list.widget.binary)
                : "\u2193" + (list.narrow ? "" : " ") + list.rate(app.down)
                    + (list.narrow ? " \u2191" : "   \u2191 ") + list.rate(app.up)
            barColor: list.widget.downColor
            // Relative to the largest app, which is first.
            share: !list.today || list.apps.length === 0 ? -1
                : (app.rx + app.tx) / Math.max(1, list.apps[0].rx + list.apps[0].tx)
        }
    }
}
