local has_nvidia = require("macdots.environment")
local kb = require("macdots.keyboard")

hl.config({
    general = {
        allow_tearing = true,
        gaps_in  = 4,
        gaps_out = 8,
        border_size = 1,
        resize_on_border = true,
        extend_border_grab_area = 15,
        col = {
            -- `macd` lo cambia después por el acento del fondo.
            active_border   = { colors = { "rgba(ffffffee)", "rgba(8c8c8cee)" }, angle = 45 },
            inactive_border = "rgba(323232aa)",
        },
        layout = "dwindle",
    },

    decoration = {
        rounding = 10,
        active_opacity   = 1.0,
        inactive_opacity = 1.0,
        blur = {
            enabled = true,
            size = 7,
            passes = 2,
            vibrancy = 0.35,
            vibrancy_darkness = 0.25,
            contrast = 1.04,
            brightness = 0.94,
            ignore_opacity = true,
            new_optimizations = true,
        },
        shadow = {
            enabled = true,
            range = 18,
            render_power = 3,
            color = 0x88000000,
        },
    },

    render = {
        direct_scanout        = has_nvidia and 0 or 2,
        keep_unmodified_copy  = has_nvidia and 1 or 2,
        new_render_scheduling = not has_nvidia,
    },

    cursor = {
        no_hardware_cursors = has_nvidia and 1 or 2,
    },

    animations = { enabled = true },

    dwindle = { preserve_split = true },

    debug = { vfr = true },   -- Hyprland 0.57 movió misc.vfr a debug.vfr

    misc = {
        disable_hyprland_logo        = true,
        disable_splash_rendering     = true,
        force_default_wallpaper      = 0,
        animate_manual_resizes       = true,
        animate_mouse_windowdragging = true,
        -- Si el bloqueo se cierra solo, hyprlock puede tomar su lugar.
        allow_session_lock_restore   = true,
        vrr = 2,   -- refresco variable solo a pantalla completa (si el monitor lo tiene)
    },

    input = {
        kb_layout = kb.layout,
        kb_variant = kb.variant,
        follow_mouse = 1,
        touchpad = {
            natural_scroll       = false,
            tap_to_click         = true,
            disable_while_typing = true,
        },
    },
})

-- Panel y pantalla táctil: tres dedos para cambiar de escritorio. Sin táctil no hace nada.
hl.config({ gestures = { workspace_swipe_touch = true } })
hl.gesture({ fingers = 3, direction = "horizontal", action = "workspace" })

-- Animaciones: un solo motor (el compositor, a los Hz del monitor). Curva que
-- arranca de golpe y frena suave; la velocidad va en décimas de segundo.
hl.curve("fluid", { type = "bezier", points = { { 0.16, 1.0 }, { 0.3, 1.0 } } })
hl.curve("snap",  { type = "bezier", points = { { 0.05, 0.9 }, { 0.10, 1.0 } } })
hl.animation({ leaf = "windows",     enabled = true, speed = 1.3, bezier = "fluid", style = "popin 92%" })
hl.animation({ leaf = "windowsIn",   enabled = true, speed = 1.3, bezier = "fluid", style = "popin 92%" })
hl.animation({ leaf = "windowsOut",  enabled = true, speed = 0.9, bezier = "fluid", style = "popin 94%" })
hl.animation({ leaf = "windowsMove", enabled = true, speed = 1.3, bezier = "snap" })
hl.animation({ leaf = "fade",        enabled = true, speed = 0.9, bezier = "fluid" })
hl.animation({ leaf = "workspaces",  enabled = true, speed = 1.4, bezier = "fluid", style = "slide" })
hl.animation({ leaf = "border",      enabled = true, speed = 1.0, bezier = "fluid" })
hl.animation({ leaf = "layersIn",    enabled = true, speed = 1.0, bezier = "fluid", style = "popin 96%" })
hl.animation({ leaf = "layersOut",   enabled = true, speed = 0.7, bezier = "fluid", style = "fade" })
