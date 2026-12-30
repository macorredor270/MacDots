pragma Singleton
import QtQuick

// All durations, shared delays, slide offsets and curves come from `config/macdots/animations.json`.
QtObject {
    id: root

    property bool reduced: false
    property var config: ({
            enabled: true,
            reduced: false,
            shared: {
                openDelayMs: 0,
                closeDelayMs: 0
            },
            durationsMs: {
                fast: 130,
                normal: 220,
                windowOpen: 340,
                windowClose: 180,
                popoverOpen: 320,
                popoverClose: 220,
                homeOpen: 320,
                homeClose: 170,
                pageSwitch: 320,
                trayDrawer: 320,
                notificationIn: 360,
                glide: 360,
                scene: 900
            },
            delaysMs: {
                tooltipShow: 300,
                notificationAutoHide: 6000,
                windowUnload: 600,
                popoverLeave: 450,
                greeting: 2600
            },
            offsetsPx: {
                windowSlideY: 14,
                popoverSlideY: 12,
                pageSlideY: 18,
                sceneSlide: 56
            },
            easing: {
                "default": "OutQuint",
                window: "OutQuint",
                popover: "OutQuint",
                page: "OutQuint"
            }
        })

    readonly property var easingMap: ({
            Linear: Easing.Linear,
            OutQuad: Easing.OutQuad,
            OutCubic: Easing.OutCubic,
            OutQuart: Easing.OutQuart,
            OutQuint: Easing.OutQuint,
            OutExpo: Easing.OutExpo,
            OutSine: Easing.OutSine,
            InOutQuad: Easing.InOutQuad,
            InOutCubic: Easing.InOutCubic,
            InOutQuint: Easing.InOutQuint
        })

    readonly property bool active: (config?.enabled ?? true) && !reduced && !(config?.reduced ?? false)

    function ms(group: string, key: string, fallback: int): int {
        if (!active)
            return 0;
        const value = config?.[group]?.[key];
        return typeof value === "number" && Number.isFinite(value) && value >= 0 ? Math.round(value) : fallback;
    }

    function rawMs(group: string, key: string, fallback: int): int {
        const value = config?.[group]?.[key];
        return typeof value === "number" && Number.isFinite(value) && value >= 0 ? Math.round(value) : fallback;
    }

    function px(key: string, fallback: int): int {
        if (!active)
            return 0;
        const value = config?.offsetsPx?.[key];
        return typeof value === "number" && Number.isFinite(value) ? Math.round(value) : fallback;
    }

    function curve(key: string, fallback: int): int {
        const name = config?.easing?.[key] ?? "";
        return easingMap[name] ?? fallback;
    }

    function apply(parsed: var): void {
        if (!parsed || typeof parsed !== "object" || Array.isArray(parsed))
            return;
        config = parsed;
    }

    // Core durations (backwards-compatible tokens).
    readonly property int fast: ms("durationsMs", "fast", 130)
    readonly property int normal: ms("durationsMs", "normal", 220)
    readonly property int easing: curve("default", Easing.OutQuint)

    // Shared open/close sync delays.
    readonly property int sharedOpenDelay: ms("shared", "openDelayMs", 0)

    // Per-surface durations.
    readonly property int windowOpen: ms("durationsMs", "windowOpen", 340)
    readonly property int windowClose: ms("durationsMs", "windowClose", 180)
    readonly property int popoverOpen: ms("durationsMs", "popoverOpen", 320)
    readonly property int popoverClose: ms("durationsMs", "popoverClose", 220)
    readonly property int homeOpen: ms("durationsMs", "homeOpen", 320)
    readonly property int homeClose: ms("durationsMs", "homeClose", 170)
    readonly property int pageSwitch: ms("durationsMs", "pageSwitch", 320)
    readonly property int trayDrawer: ms("durationsMs", "trayDrawer", 320)
    readonly property int notificationIn: ms("durationsMs", "notificationIn", 360)
    // Whatever goes from one place to another inside a window or the bar.
    readonly property int glide: ms("durationsMs", "glide", 360)
    // The few that are meant to be watched: the first start and the tour.
    readonly property int scene: ms("durationsMs", "scene", 900)

    // Functional timers & delays.
    readonly property int tooltipShow: rawMs("delaysMs", "tooltipShow", 300)
    readonly property int notificationAutoHide: rawMs("delaysMs", "notificationAutoHide", 6000)
    readonly property int popoverLeave: rawMs("delaysMs", "popoverLeave", 450)
    readonly property int greeting: rawMs("delaysMs", "greeting", 2600)
    readonly property int windowUnload: rawMs("delaysMs", "windowUnload", 600)

    // Subtle vertical slide offsets.
    readonly property int windowSlideY: px("windowSlideY", 14)
    readonly property int popoverSlideY: px("popoverSlideY", 12)
    readonly property int pageSlideY: px("pageSlideY", 18)
    readonly property int sceneSlide: px("sceneSlide", 56)

    // Curves.
    readonly property int windowEasing: curve("window", Easing.OutQuint)
    readonly property int popoverEasing: curve("popover", Easing.OutQuint)
    readonly property int pageEasing: curve("page", Easing.OutQuint)
}
