-- Teclado: el del sistema, no uno fijo (con otro idioma no se podría ni desbloquear).
local function teclado()
    local function leer(ruta)
        local f = io.open(ruta, "r")
        if not f then return "" end
        local t = f:read("a") or ""
        f:close()
        return t
    end
    local v = "\n" .. leer("/etc/vconsole.conf")
    local x = leer("/etc/X11/xorg.conf.d/00-keyboard.conf")
    local v_layout = v:match('\nXKBLAYOUT="?([%w,_-]+)')
    local layout, variant
    if v_layout then
        layout = v_layout
        variant = v:match('\nXKBVARIANT="?([%w,_-]+)') or ""
    else
        layout = x:match('"XkbLayout"%s+"([%w,_-]+)"')
        variant = layout and (x:match('"XkbVariant"%s+"([%w,_-]+)"') or "") or ""
    end
    if not layout then
        -- Solo hay mapa de consola: «de-latin1» es «de», «la-latin1» es «latam».
        local mapa = (v:match('\nKEYMAP="?([%w_-]+)') or "us"):match("^%a+") or "us"
        layout = ({ la = "latam", uk = "gb", jp = "jp", cf = "ca", sg = "ch", sv = "se", dvorak = "us", colemak = "us" })[mapa] or mapa
    end
    return { layout = layout, variant = variant }
end

return teclado()
