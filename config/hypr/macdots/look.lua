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
            size = 6,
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
        -- Con el ratón, la ventana va pegada al cursor.
        animate_manual_resizes       = false,
        animate_mouse_windowdragging = false,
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

-- Animaciones: la misma curva y los mismos tiempos que la interfaz (config/macdots/animations.json):
-- arranca al momento y se posa suave; irse es más rápido que llegar. La velocidad va en décimas de segundo.
hl.curve("glide", { type = "bezier", points = { { 0.22, 1.0 }, { 0.36, 1.0 } } })
-- Lo que se va aguanta hasta que lo de al lado lo tapa: si no, asoma el fondo y parece un parpadeo.
hl.curve("linger", { type = "bezier", points = { { 0.45, 0.0 }, { 0.6, 1.0 } } })
for _, one in ipairs({
    { leaf = "windowsIn",   speed = 3.6, style = "popin 90%" },
    { leaf = "windowsOut",  speed = 2.2, style = "popin 92%" },
    { leaf = "windowsMove", speed = 3.6 },
    { leaf = "fadeIn",      speed = 1.6 },
    { leaf = "fadeOut",     speed = 2.2, bezier = "linger" },
    { leaf = "workspaces",  speed = 4.0, style = "slide" },
    { leaf = "border",      speed = 3.0 },
    -- rofi y las demás capas que no son de MacDots.
    { leaf = "layersIn",    speed = 3.4, style = "popin 94%" },
    { leaf = "layersOut",   speed = 1.8, style = "popin 96%" },
}) do
    hl.animation({ leaf = one.leaf, enabled = true, speed = one.speed, bezier = one.bezier or "glide", style = one.style })
end

-- Al pasar a pantalla completa, las demás esperan a que las tapen; al volver ya están ahí.
local function fade_in(speed, bezier)
    hl.animation({ leaf = "fadeIn", enabled = true, speed = speed, bezier = bezier })
end
local fullscreen_seq = 0
hl.on("window.fullscreen", function(win)
    if win == nil or (win.fullscreen or 0) == 0 then return end
    fullscreen_seq = fullscreen_seq + 1
    local seq = fullscreen_seq
    fade_in(2.6, "linger")
    hl.timer(function()
        if seq == fullscreen_seq then fade_in(1.6, "glide") end
    end, { timeout = 300, type = "oneshot" })
end)
