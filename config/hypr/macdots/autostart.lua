hl.on("hyprland.start", function()
    hl.exec_cmd("dbus-update-activation-environment --systemd WAYLAND_DISPLAY XDG_CURRENT_DESKTOP")
    -- Sus tiempos salen de Ajustes; el demonio lo relanza cuando cambian.
    hl.exec_cmd([[sh -c 'c="$HOME/.config/macdots/hypridle.conf"; [ -f "$c" ] && exec hypridle -c "$c"; exec hypridle']])
    -- Barra, fondos, notificaciones y contraseñas de administrador.
    hl.exec_cmd("mac shell start")
    hl.exec_cmd("wl-paste --type text --watch cliphist store")
    hl.exec_cmd("wl-paste --type image --watch cliphist store")
end)
