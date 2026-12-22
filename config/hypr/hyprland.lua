-- Hyprland: un archivo por tema en macdots/.
-- Referencia: https://wiki.hypr.land/Configuring/Start/

-- Esta carpeta, aunque a este archivo se llegue por un enlace.
local dir = (os.getenv("XDG_CONFIG_HOME") or ((os.getenv("HOME") or "") .. "/.config")) .. "/hypr/"
package.path = dir .. "?.lua;" .. package.path

local function optional(name)
    local file = io.open(dir .. name, "r")
    if file then file:close(); dofile(dir .. name) end
end

-- Cada PC tiene sus pantallas en equipo.lua (lo genera el instalador y no va al repo).
optional("equipo.lua")
-- Las demás, a su resolución nativa y mayor frecuencia ("preferred" deja muchas a 60 Hz).
hl.monitor({ output = "", mode = "highres", position = "auto", scale = "auto" })

-- Hyprland guarda los módulos entre recargas: sin esto no vería los cambios.
for _, topic in ipairs({ "environment", "keyboard", "look", "rules", "keys", "autostart" }) do
    package.loaded["macdots." .. topic] = nil
end
for _, topic in ipairs({ "environment", "look", "rules", "keys", "autostart" }) do
    require("macdots." .. topic)
end

-- Reglas y atajos propios de cada equipo, fuera del repositorio.
optional("personal.lua")
