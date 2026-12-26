import QtQuick
import QtQuick.Layouts
import org.kde.plasma.components as PlasmaComponents
import org.kde.kirigami as Kirigami

import "../code/logic.js" as Logic

// Today's total and the monthly limit, either of which can be left out.
Card {
    id: card

    property bool withToday: true
    property bool withPlan: true

    readonly property var status: widget.status
    readonly property var plan: status ? status.plan : null
    readonly property string planState: Logic.planState(plan)
    readonly property bool fixedColors: widget.colors.bg !== ""
    readonly property bool darkBg: fixedColors && Logic.isDark(widget.colors.bg)

    // Heights for the desktop layout, zero when there is nothing to show.
    readonly property real todayHeight: status ? today.implicitHeight + Kirigami.Units.largeSpacing * 2 : 0
    readonly property real planHeight: planState !== "none" ? limit.implicitHeight : 0

    function day(text) {
        const parts = text.split("-");
        return new Date(parts[0], parts[1] - 1, parts[2]).toLocaleDateString(Qt.locale(), "d MMM");
    }
    function size(value) {
        return Logic.bytes(value, widget.binary);
    }

    ColumnLayout {
        id: today
        Layout.fillWidth: true
        visible: card.withToday

        RowLayout {
            Layout.fillWidth: true

            PlasmaComponents.Label {
                Layout.fillWidth: true
                text: i18n("Today")
                color: card.widget.colors.dim || card.ink
                opacity: card.widget.colors.dim ? 1 : 0.7
                elide: Text.ElideRight
            }
            Kirigami.Heading {
                level: 2
                color: card.ink
                text: card.status ? card.size(card.status.today_rx + card.status.today_tx) : ""
            }
        }
        Hint {
            ink: card.ink
            dim: card.widget.colors.dim
            horizontalAlignment: Text.AlignRight
            wrapMode: Text.NoWrap
            elide: Text.ElideLeft
            text: card.status
                ? i18n("%1 down, %2 up", card.size(card.status.today_rx), card.size(card.status.today_tx))
                : ""
        }
    }

    ColumnLayout {
        id: limit
        Layout.fillWidth: true
        Layout.topMargin: card.withToday ? Kirigami.Units.smallSpacing : 0
        visible: card.withPlan && card.planState !== "none"
        spacing: 2

        Rectangle {
            Layout.fillWidth: true
            Layout.preferredHeight: Kirigami.Units.smallSpacing * 2
            radius: height / 2
            color: Qt.alpha(card.ink, 0.1)

            Rectangle {
                width: card.planState === "none" ? 0
                    : parent.width * Math.min(1, card.plan.used / card.plan.limit_bytes)
                height: parent.height
                radius: parent.radius
                color: card.planState === "over"
                        ? (card.fixedColors ? (card.darkBg ? "#ff6b6b" : "#c0262c") : Kirigami.Theme.negativeTextColor)
                    : card.planState === "warning"
                        ? (card.fixedColors ? (card.darkBg ? "#ffb454" : "#a35f00") : Kirigami.Theme.neutralTextColor)
                    : (card.fixedColors ? card.widget.downColor : Kirigami.Theme.highlightColor)
            }
        }
        Hint {
            ink: card.ink
            dim: card.widget.colors.dim
            text: card.planState === "none" ? ""
                : (card.plan.network ? card.plan.network + ": " : "")
                    + i18n("%1 of %2 used, period ends %3", card.size(card.plan.used),
                           card.size(card.plan.limit_bytes), card.day(card.plan.period_end))
        }
        Hint {
            ink: card.ink
            dim: card.widget.colors.dim
            // Words as well as colour, for the two states that need attention.
            text: card.planState === "over" ? i18n("Limit reached")
                : card.planState === "warning"
                    ? i18n("On course for %1, over your limit", card.size(card.plan.projected))
                : card.planState === "ok"
                    ? i18n("On course for %1", card.size(card.plan.projected))
                : ""
        }
    }
}
