import { tx } from "../i18n"
import GLib from "gi://GLib"
import { createState } from "ags"
import { execAsync } from "ags/process"

export interface WifiNetwork {
    ssid: string
    signal: number
    security: string
    inUse: boolean
    hidden: boolean
}

// Centinela para wifiPassSsid cuando se conecta a una red oculta: el SSID
// lo teclea el usuario en el formulario (wifiManualSsid).
export const HIDDEN_SSID = "__hidden__"

export interface BtDevice {
    mac: string
    name: string
    connected: boolean
    paired: boolean
}

export const [wifiEnabled, setWifiEnabled] = createState(true)
export const [wifiNetworks, setWifiNetworks] = createState<WifiNetwork[]>([])
export const [wifiActiveSsid, setWifiActiveSsid] = createState<string>("")
export const [wifiExpanded, setWifiExpanded] = createState(false)
export const [wifiScanning, setWifiScanning] = createState(false)
export const [wifiPassSsid, setWifiPassSsid] = createState<string | null>(null)
export const [wifiError, setWifiError] = createState<string>("")
export const [wifiBusySsid, setWifiBusySsid] = createState<string | null>(null)
export const [wifiManualSsid, setWifiManualSsid] = createState("")

export const [btEnabled, setBtEnabled] = createState(false)
export const [btDevices, setBtDevices] = createState<BtDevice[]>([])
export const [btExpanded, setBtExpanded] = createState(false)
export const [btScanning, setBtScanning] = createState(false)
export const [btBusyMac, setBtBusyMac] = createState<string | null>(null)

export const [wifiHeaderLabel, setWifiHeaderLabel] = createState("Wi-Fi")
export const [wifiListVisible, setWifiListVisible] = createState(false)
export const [btHeaderLabel, setBtHeaderLabel] = createState("Bluetooth")
export const [btListVisible, setBtListVisible] = createState(false)

function logErr(op: string, e: unknown) {
    const msg = (e as { message?: string })?.message || String(e)
    console.error(`[typetest] ${op}:`, msg)
}

function syncDerivedUi() {
    setWifiHeaderLabel(!wifiEnabled.get() ? tx("Wi-Fi apagado") : (wifiActiveSsid.get() || "Wi-Fi"))
    setWifiListVisible(wifiEnabled.get() && wifiExpanded.get())
    const activeBt = btDevices.get().find((d) => d.connected)
    setBtHeaderLabel(!btEnabled.get() ? tx("Bluetooth apagado") : (activeBt ? activeBt.name : "Bluetooth"))
    setBtListVisible(btEnabled.get() && btExpanded.get())
}

wifiEnabled.subscribe(syncDerivedUi)
wifiActiveSsid.subscribe(syncDerivedUi)
wifiExpanded.subscribe(syncDerivedUi)
btEnabled.subscribe(syncDerivedUi)
btDevices.subscribe(syncDerivedUi)
btExpanded.subscribe(syncDerivedUi)

export async function refreshWifi(rescan = false) {
    try {
        const radio = (await execAsync(["nmcli", "-t", "-f", "WIFI", "g"])).trim()
        const isOn = radio === "enabled"
        setWifiEnabled(isOn)

        if (!isOn) {
            setWifiNetworks([])
            setWifiActiveSsid("")
            setWifiPassSsid(null)
            return
        }

        if (rescan) {
            setWifiScanning(true)
            await execAsync(["nmcli", "device", "wifi", "rescan"]).catch(() => {})
        }

        const raw = await execAsync([
            "nmcli", "-t", "-f", "IN-USE,SSID,SIGNAL,SECURITY", "device", "wifi", "list",
        ])

        const map = new Map<string, WifiNetwork>()
        let connected = ""

        for (const line of raw.split("\n")) {
            if (!line.trim()) continue
            const parts = line.split(":")
            if (parts.length < 4) continue
            const security = parts.pop() ?? ""
            const signal = parseInt(parts.pop() ?? "0", 10) || 0
            const inUse = parts[0] === "*"
            const ssid = parts.slice(1).join(":").replace(/\\:/g, ":").trim()
            // Red oculta: SSID vacío en nmcli. Se conserva como fila
            // "Red oculta" (clave por seguridad, señal más fuerte) para
            // poder introducir el SSID a mano en el formulario.
            const hidden = ssid === ""
            const key = hidden ? `${HIDDEN_SSID}:${security}` : ssid

            if (inUse && !hidden) connected = ssid
            const prev = map.get(key)
            if (!prev || inUse || signal > prev.signal) {
                map.set(key, { ssid, signal, security, inUse: hidden ? false : inUse, hidden })
            }
        }

        const list = Array.from(map.values()).sort((a, b) => {
            if (a.inUse !== b.inUse) return a.inUse ? -1 : 1
            return b.signal - a.signal
        })

        setWifiActiveSsid(connected)
        setWifiNetworks(list)
    } catch (e) {
        logErr("refreshWifi", e)
    } finally {
        if (rescan) setWifiScanning(false)
    }
}

export async function toggleWifiPower() {
    const next = !wifiEnabled.get()
    setWifiEnabled(next)
    setWifiPassSsid(null)
    setWifiError("")
    await execAsync(["nmcli", "radio", "wifi", next ? "on" : "off"]).catch((e) => logErr("radio wifi", e))
    await refreshWifi(false)
}

export async function handleWifiClick(net: WifiNetwork) {
    if (wifiBusySsid.get()) return
    setWifiError("")

    if (net.hidden) {
        setWifiManualSsid("")
        setWifiPassSsid(HIDDEN_SSID)
        return
    }

    if (net.inUse) {
        setWifiBusySsid(net.ssid)
        let activeConName = net.ssid
        try {
            const active = await execAsync(["nmcli", "-t", "-f", "NAME,TYPE", "connection", "show", "--active"])
            for (const line of active.split("\n")) {
                const idx = line.lastIndexOf(":")
                if (idx > 0 && line.slice(idx + 1) === "802-11-wireless") {
                    activeConName = line.slice(0, idx).replace(/\\:/g, ":")
                    break
                }
            }
        } catch {}
        await execAsync(["nmcli", "connection", "down", "id", activeConName]).catch(() => {})
        await refreshWifi(false)
        setWifiBusySsid(null)
        return
    }

    let hasSaved = false
    try {
        const conns = await execAsync(["nmcli", "-t", "-f", "NAME,TYPE", "connection", "show"])
        for (const line of conns.split("\n")) {
            const idx = line.lastIndexOf(":")
            if (idx > 0) {
                const name = line.slice(0, idx).replace(/\\:/g, ":")
                const type = line.slice(idx + 1)
                if (name === net.ssid && type === "802-11-wireless") {
                    hasSaved = true
                    break
                }
            }
        }
    } catch {}

    const isOpen = !net.security || net.security === "--"
    if (hasSaved || isOpen) {
        setWifiBusySsid(net.ssid)
        setWifiPassSsid(null)
        try {
            if (hasSaved) {
                await execAsync(["nmcli", "connection", "up", "id", net.ssid])
            } else {
                await execAsync(["nmcli", "device", "wifi", "connect", net.ssid])
            }
        } catch {
            setWifiError(tx("No se pudo conectar"))
            if (!isOpen) setWifiPassSsid(net.ssid)
        }
        await refreshWifi(false)
        setWifiBusySsid(null)
    } else {
        setWifiPassSsid(net.ssid)
    }
}

export async function submitWifiPassword(ssid: string, password: string) {
    // Red oculta: el SSID lo aporta el usuario; se crea un perfil con
    // wifi.hidden=yes (nmcli device wifi connect no encuentra APs ocultos
    // en el escaneo). La contraseña va en argv igual que en el flujo
    // normal: nmcli no ofrece stdin para el secreto (exposición en /proc
    // durante la conexión, documentada en la auditoría M7).
    if (ssid === HIDDEN_SSID) {
        if (wifiBusySsid.get()) return
        const manual = wifiManualSsid.get().trim()
        if (!manual) {
            setWifiError(tx("Escribe el nombre (SSID) de la red oculta"))
            return
        }
        setWifiBusySsid(manual)
        setWifiError("")
        const conName = `typetest-hidden-${manual}`
        try {
            await execAsync(["nmcli", "connection", "delete", "id", conName]).catch(() => {})
            const add = ["nmcli", "connection", "add", "type", "wifi", "con-name", conName, "ssid", manual, "wifi.hidden", "yes"]
            if (password.trim()) add.push("wifi-sec.key-mgmt", "wpa-psk", "wifi-sec.psk", password)
            await execAsync(add)
            await execAsync(["nmcli", "connection", "up", "id", conName])
            setWifiPassSsid(null)
            setWifiManualSsid("")
        } catch {
            setWifiError(tx("No se pudo conectar a la red oculta (revisa SSID y contraseña)"))
        }
        await refreshWifi(false)
        setWifiBusySsid(null)
        return
    }

    if (!password.trim() || wifiBusySsid.get()) return
    setWifiBusySsid(ssid)
    setWifiError("")
    try {
        try {
            await execAsync(["nmcli", "device", "wifi", "connect", ssid, "password", password])
        } catch {
            // Solo si el intento con perfil existente falla se recrea el perfil.
            await execAsync(["nmcli", "connection", "delete", "id", ssid]).catch(() => {})
            await execAsync(["nmcli", "device", "wifi", "connect", ssid, "password", password])
        }
        setWifiPassSsid(null)
    } catch {
        setWifiError(tx("Contraseña incorrecta o tiempo agotado"))
    }
    await refreshWifi(false)
    setWifiBusySsid(null)
}

export async function refreshBluetooth() {
    try {
        // Sin controlador ("No default controller available", exit 1) no
        // es un error: se trata como Bluetooth apagado sin ruido en el log.
        const info = await execAsync(["bluetoothctl", "show"]).catch(() => "")
        const powered = info.includes("Powered: yes")
        setBtEnabled(powered)

        if (!powered) {
            setBtDevices([])
            return
        }

        const [allRaw, connRaw, pairRaw] = await Promise.all([
            execAsync(["bluetoothctl", "devices"]).catch(() => ""),
            execAsync(["bluetoothctl", "devices", "Connected"]).catch(() => ""),
            execAsync(["bluetoothctl", "devices", "Paired"]).catch(() => ""),
        ])

        const connSet = new Set<string>()
        for (const l of connRaw.split("\n")) {
            const m = l.match(/^Device\s+([0-9A-Fa-f:]{17})/)
            if (m) connSet.add(m[1])
        }

        const pairSet = new Set<string>()
        for (const l of pairRaw.split("\n")) {
            const m = l.match(/^Device\s+([0-9A-Fa-f:]{17})/)
            if (m) pairSet.add(m[1])
        }

        const list: BtDevice[] = []
        for (const l of allRaw.split("\n")) {
            const m = l.match(/^Device\s+([0-9A-Fa-f:]{17})\s+(.+)$/)
            if (!m) continue
            const mac = m[1]
            const name = m[2].trim()
            const connected = connSet.has(mac)
            const paired = pairSet.has(mac)
            if (!paired && !connected && /^[0-9A-Fa-f]{2}([-:][0-9A-Fa-f]{2}){5}$/.test(name)) {
                continue
            }
            list.push({ mac, name, connected, paired })
        }

        list.sort((a, b) => {
            if (a.connected !== b.connected) return a.connected ? -1 : 1
            if (a.paired !== b.paired) return a.paired ? -1 : 1
            return a.name.localeCompare(b.name)
        })

        setBtDevices(list)
    } catch (e) {
        logErr("refreshBluetooth", e)
    }
}

export async function toggleBtPower() {
    const next = !btEnabled.get()
    setBtEnabled(next)
    if (next) {
        await execAsync(["rfkill", "unblock", "bluetooth"]).catch(() => {})
    }
    await execAsync(["bluetoothctl", "power", next ? "on" : "off"]).catch((e) => logErr("power bluetooth", e))
    await refreshBluetooth()
}

export function scanBluetooth() {
    if (!btEnabled.get() || btScanning.get()) return
    setBtScanning(true)
    execAsync(["bluetoothctl", "--timeout", "6", "scan", "on"])
        .catch(() => {})
        .finally(() => {
            setBtScanning(false)
            refreshBluetooth()
        })
    GLib.timeout_add(GLib.PRIORITY_DEFAULT, 2500, () => {
        refreshBluetooth()
        return GLib.SOURCE_REMOVE
    })
}

export async function toggleBtDevice(dev: BtDevice) {
    if (btBusyMac.get()) return
    setBtBusyMac(dev.mac)
    try {
        if (dev.connected) {
            await execAsync(["bluetoothctl", "disconnect", dev.mac])
        } else if (dev.paired) {
            await execAsync(["bluetoothctl", "connect", dev.mac])
        } else {
            // Sin emparejar, `connect` solo falla: pair + trust primero.
            await execAsync(["bluetoothctl", "pair", dev.mac])
            await execAsync(["bluetoothctl", "trust", dev.mac]).catch(() => {})
            await execAsync(["bluetoothctl", "connect", dev.mac])
        }
    } catch (e) {
        logErr(`bluetooth ${dev.mac}`, e)
    }
    await refreshBluetooth()
    setBtBusyMac(null)
}

export function refreshConnectivity() {
    refreshWifi(false)
    refreshBluetooth()
}
