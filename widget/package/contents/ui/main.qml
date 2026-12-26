import QtQuick
import org.kde.plasma.plasmoid
import org.kde.plasma.core as PlasmaCore
import org.kde.plasma.plasma5support as Plasma5Support
import org.kde.kirigami as Kirigami

import "../code/logic.js" as Logic

PlasmoidItem {
    id: root

    readonly property string statusCommand: "/usr/local/bin/traflet-status"
    readonly property string appCommand: "kstart --application traflet"

    // Last good reading, null until one arrives or while the command fails.
    property var status: null
    property bool failed: false

    readonly property bool live: status !== null && status.collector === "ok"
    readonly property real down: live ? status.down : 0
    readonly property real up: live ? status.up : 0

    // Both test status itself: bindings on `live` can lag behind it by one step.
    readonly property var points: status && status.collector === "ok" ? status.points : []
    readonly property var nowApps: status && status.collector === "ok" ? status.now : []

    // Why there is nothing current to show, empty when all is well.
    readonly property string problem: {
        if (failed)
            return i18n("Cannot read Traflet's status. Is Traflet installed?");
        if (status === null || status.collector === "ok")
            return "";
        if (status.collector === "stopped")
            return i18n("The Traflet service is stopped. Speeds are not being recorded.");
        if (status.collector === "never_ran")
            return i18n("No data yet. The Traflet service has not run.");
        return i18n("Traflet could not read its data.");
    }

    readonly property bool binary: Plasmoid.configuration.binaryUnits
    // For the popup and desktop. Empty entries mean Plasma's colour.
    readonly property var colors: Logic.theme(Plasmoid.configuration.theme, Plasmoid.configuration.mode,
        Logic.isDark(String(Kirigami.Theme.backgroundColor)),
        String(Plasmoid.configuration.customDown), String(Plasmoid.configuration.customUp))
    readonly property color downColor: colors.down || Kirigami.Theme.highlightColor
    readonly property color upColor: colors.up || Kirigami.Theme.positiveTextColor

    property bool onDesktop: Plasmoid.formFactor === PlasmaCore.Types.Planar
    // A fixed theme or a translucent one draws its own background on the desktop.
    readonly property bool ownBackground: onDesktop && (colors.bg !== "" || Plasmoid.configuration.translucent)
    Plasmoid.backgroundHints: ownBackground ? PlasmaCore.Types.NoBackground : PlasmaCore.Types.DefaultBackground

    function openApp() {
        launcher.connectSource(appCommand);
        root.expanded = false;
    }

    // On the desktop the full view adapts to any size, so never fall back to the
    // panel item there.
    preferredRepresentation: onDesktop ? fullRepresentation : null
    switchWidth: Kirigami.Units.gridUnit * 14
    switchHeight: Kirigami.Units.gridUnit * 14

    toolTipMainText: "Traflet"
    toolTipSubText: {
        if (problem !== "")
            return problem;
        if (status === null)
            return i18n("Waiting for data");
        return i18n("Download %1, upload %2", Logic.speed(down, binary), Logic.speed(up, binary)) + "\n"
            + i18n("Today: %1 down, %2 up", Logic.bytes(status.today_rx, binary), Logic.bytes(status.today_tx, binary));
    }

    compactRepresentation: CompactRepresentation {
        widget: root
    }
    fullRepresentation: FullRepresentation {
        widget: root
    }

    Plasma5Support.DataSource {
        engine: "executable"
        connectedSources: [root.statusCommand]
        interval: 2000
        onNewData: (source, data) => {
            const parsed = data["exit code"] === 0 ? Logic.parseStatus(data.stdout) : null;
            root.status = parsed;
            root.failed = parsed === null;
            watchdog.restart();
        }
    }

    // A command that hangs never reports, so old speeds must not stay on the panel.
    Timer {
        id: watchdog
        interval: 10000
        running: true
        onTriggered: {
            root.status = null;
            root.failed = true;
        }
    }

    Plasma5Support.DataSource {
        id: launcher
        engine: "executable"
        onNewData: source => disconnectSource(source)
    }
}
