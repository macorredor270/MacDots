hl.on("hyprland.start", function()
    hl.exec_cmd("dbus-update-activation-environment --systemd WAYLAND_DISPLAY XDG_CURRENT_DESKTOP")
    -- Sus tiempos salen de Ajustes; el demonio lo relanza cuando cambian.
    hl.exec_cmd([[sh -c 'c="$HOME/.config/macdots/hypridle.conf"; [ -f "$c" ] && exec hypridle -c "$c"; exec hypridle']])
    -- Barra, fondos, notificaciones, contraseñas de administrador y el cubo de Super.
    hl.exec_cmd("mac shell start")
    -- Terminal ya cargada y oculta: Super+Intro abre una ventana al instante.
    hl.exec_cmd("kitty --single-instance --start-as=hidden sleep infinity")
    hl.exec_cmd("wl-paste --type text --watch cliphist store")
    hl.exec_cmd("wl-paste --type image --watch cliphist store")
end)
