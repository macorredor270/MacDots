-- Variables de la sesión. Devuelve si las pantallas cuelgan de una NVIDIA.

-- Las herramientas viven en ~/.local/bin: se añade al PATH de la sesión.
local home = os.getenv("HOME") or ""
if home ~= "" then
    local path = os.getenv("PATH") or "/usr/local/bin:/usr/bin"
    local local_bin = home .. "/.local/bin"
    if not (":" .. path .. ":"):find(":" .. local_bin .. ":", 1, true) then
        hl.env("PATH", local_bin .. ":" .. path)
    end
end

-- Las variables de NVIDIA solo valen si las pantallas cuelgan de ella. En un portátil
-- híbrido las mueve la gráfica integrada, y forzar NVIDIA deja la pantalla en negro.
local function nvidia_manda()
    local driver = io.open("/proc/driver/nvidia/version", "r")
    if not driver then return false end
    driver:close()
    -- "10": hay pantallas en NVIDIA y ninguna en otra gráfica. "00": nada detectado.
    local p = io.popen([[n=0; o=0; for s in /sys/class/drm/card*-*/status; do
        read -r e < "$s"; [ "$e" = connected ] || continue
        c=${s%/*}; c=${c%%-*}; read -r v < "$c/device/vendor"
        if [ "$v" = 0x10de ]; then n=1; else o=1; fi
      done 2>/dev/null
      if [ "$n$o" = 00 ]; then n=1; grep -qsE '0x(8086|1002)' /sys/class/drm/card*/device/vendor && o=1; fi
      echo "$n$o"]])
    if not p then return false end
    local r = p:read("l")
    p:close()
    return r == "10"
end
local has_nvidia = nvidia_manda()
if has_nvidia then
    hl.env("LIBVA_DRIVER_NAME", "nvidia")
    hl.env("GBM_BACKEND", "nvidia-drm")
    hl.env("__GLX_VENDOR_LIBRARY_NAME", "nvidia")
end
-- Tema oscuro en apps Qt, solo si qt6ct está instalado.
local qt6ct = io.open("/usr/bin/qt6ct", "r")
if qt6ct then qt6ct:close(); hl.env("QT_QPA_PLATFORMTHEME", "qt6ct") end
hl.env("XCURSOR_SIZE", "24")
hl.env("XCURSOR_THEME", "Bibata-Modern-Ice")

return has_nvidia
