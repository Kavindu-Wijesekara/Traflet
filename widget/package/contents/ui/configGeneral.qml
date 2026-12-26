import QtQuick
import QtQuick.Controls as Controls
import QtQuick.Layouts
import org.kde.kirigami as Kirigami
import org.kde.kcmutils as KCM
import org.kde.kquickcontrols as KQuickControls

KCM.SimpleKCM {
    id: page

    property string cfg_mode
    property string cfg_theme
    property alias cfg_customDown: customDown.color
    property alias cfg_customUp: customUp.color
    property bool cfg_binaryUnits
    property string cfg_panelStyle
    property alias cfg_panelGraph: panelGraph.checked
    property alias cfg_panelArrows: panelArrows.checked
    property alias cfg_textScale: textScale.value
    property alias cfg_showGraph: showGraph.checked
    property alias cfg_showToday: showToday.checked
    property alias cfg_showPlan: showPlan.checked
    property alias cfg_showNow: showNow.checked
    property alias cfg_showTop: showTop.checked
    property alias cfg_appCount: appCount.value
    property bool cfg_translucent
    property alias cfg_backgroundOpacity: backgroundOpacity.value

    // A drop-down whose stored value is separate from its label.
    component Choice: Controls.ComboBox {
        property var stored
        signal chosen(var value)

        textRole: "text"
        valueRole: "value"
        onActivated: chosen(currentValue)
        Component.onCompleted: currentIndex = Qt.binding(() => indexOfValue(stored))
    }

    Kirigami.FormLayout {
        Choice {
            Kirigami.FormData.label: i18n("Mode:")
            stored: page.cfg_mode
            onChosen: value => page.cfg_mode = value
            model: [
                { value: "system", text: i18n("Follow Plasma") },
                { value: "light", text: i18n("Light") },
                { value: "dark", text: i18n("Dark") }
            ]
        }
        Choice {
            Kirigami.FormData.label: i18n("Theme:")
            stored: page.cfg_theme
            onChosen: value => page.cfg_theme = value
            model: [
                { value: "system", text: i18n("Default (Plasma colours)") },
                { value: "midnight", text: i18n("Midnight") },
                { value: "ocean", text: i18n("Ocean") },
                { value: "forest", text: i18n("Forest") },
                { value: "sunset", text: i18n("Sunset") },
                { value: "mono", text: i18n("Mono") },
                { value: "custom", text: i18n("Custom speed colours") }
            ]
        }
        KQuickControls.ColorButton {
            id: customDown
            Kirigami.FormData.label: i18n("Download colour:")
            visible: page.cfg_theme === "custom"
        }
        KQuickControls.ColorButton {
            id: customUp
            Kirigami.FormData.label: i18n("Upload colour:")
            visible: page.cfg_theme === "custom"
        }
        Choice {
            Kirigami.FormData.label: i18n("Units:")
            stored: page.cfg_binaryUnits
            onChosen: value => page.cfg_binaryUnits = value
            model: [
                { value: false, text: i18n("Decimal (KB, MB)") },
                { value: true, text: i18n("Binary (KiB, MiB), like Plasma's monitor") }
            ]
        }

        Kirigami.Separator {
            Kirigami.FormData.isSection: true
            Kirigami.FormData.label: i18n("On a panel")
        }
        Choice {
            Kirigami.FormData.label: i18n("Layout:")
            stored: page.cfg_panelStyle
            onChosen: value => page.cfg_panelStyle = value
            model: [
                { value: "auto", text: i18n("Automatic") },
                { value: "stacked", text: i18n("Stacked") },
                { value: "row", text: i18n("Side by side") },
                { value: "down", text: i18n("Download only") }
            ]
        }
        Controls.CheckBox {
            id: panelGraph
            text: i18n("Graph behind the speeds")
        }
        Controls.CheckBox {
            id: panelArrows
            text: i18n("Arrows")
        }
        RowLayout {
            Kirigami.FormData.label: i18n("Text size:")
            Controls.Slider {
                id: textScale
                from: 70
                to: 150
                stepSize: 5
            }
            Controls.Label {
                text: i18n("%1%", textScale.value)
            }
        }

        Kirigami.Separator {
            Kirigami.FormData.isSection: true
            Kirigami.FormData.label: i18n("Desktop and popup")
        }
        Controls.CheckBox {
            id: showGraph
            Kirigami.FormData.label: i18n("Show:")
            text: i18n("Speed graph")
        }
        Controls.CheckBox {
            id: showToday
            text: i18n("Today's total")
        }
        Controls.CheckBox {
            id: showPlan
            text: i18n("Monthly limit")
        }
        Controls.CheckBox {
            id: showNow
            text: i18n("Apps using the network now")
        }
        Controls.CheckBox {
            id: showTop
            text: i18n("Top apps today")
        }
        Controls.SpinBox {
            id: appCount
            Kirigami.FormData.label: i18n("Apps per list:")
            from: 1
            to: 5
        }
        Choice {
            Kirigami.FormData.label: i18n("Background:")
            stored: page.cfg_translucent
            onChosen: value => page.cfg_translucent = value
            model: [
                { value: false, text: i18n("Solid") },
                { value: true, text: i18n("Translucent") }
            ]
        }
        RowLayout {
            Kirigami.FormData.label: i18n("Opacity:")
            enabled: page.cfg_translucent
            Controls.Slider {
                id: backgroundOpacity
                from: 0
                to: 100
                stepSize: 5
            }
            Controls.Label {
                text: i18n("%1%", backgroundOpacity.value)
            }
        }
    }
}
