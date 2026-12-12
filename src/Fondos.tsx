import Gio from "gi://Gio"
import GLib from "gi://GLib"
import Pango from "gi://Pango"
import { createState, For } from "ags"
import { Astal, Gtk, Gdk } from "ags/gtk4"
import app from "ags/gtk4/app"
import { execAsync } from "ags/process"
import { FONDO_BIN, PROJECT_DIR } from "./state"
import { refreshLockBackdrop } from "./LockScreen"

const SCAN_SCRIPT = `${PROJECT_DIR}/scripts/scan_walls.py`

export interface WallDir {
    path: string
    label: string
    short: string
}

export interface WallpaperItem {
    path: string
    real_path: string
    thumb: string
    name: string
    root: string
}

export type WallpaperRow = [WallpaperItem | null, WallpaperItem | null, WallpaperItem | null]

export const [fondosVisible, setFondosVisible] = createState(false)
const [allWalls, setAllWalls] = createState<WallpaperItem[]>([])
const [wallRows, setWallRows] = createState<WallpaperRow[]>([])
const [wallDirs, setWallDirs] = createState<WallDir[]>([])
const [activeRoot, setActiveRoot] = createState("ALL")
const [manageDirsOpen, setManageDirsOpen] = createState(false)
const [searchQuery, setSearchQuery] = createState("")
const [currentWall, setCurrentWall] = createState({ path: "", real: "" })
const [emptyHint, setEmptyHint] = createState("")

let searchEntryRef: Gtk.Entry | null = null
let fondosWin: Astal.Window | null = null
let activeProc: Gio.Subprocess | null = null
let flushTimer: number | null = null
let scanGeneration = 0

export function setFondosMonitor(monitor: Gdk.Monitor) {
    fondosWin?.set_gdkmonitor(monitor)
}

function isSelectedWall(item: WallpaperItem, cw: { path: string; real: string }): boolean {
    if (!cw.path && !cw.real) return false
    if (cw.path && cw.path === item.path) return true
    if (cw.real && item.real_path && cw.real === item.real_path) return true
    return false
}

function chunkRows(items: WallpaperItem[]): WallpaperRow[] {
    const rows: WallpaperRow[] = []
    for (let i = 0; i < items.length; i += 3) {
        rows.push([
            items[i] ?? null,
            items[i + 1] ?? null,
            items[i + 2] ?? null,
        ])
    }
    return rows
}

function recomputeFiltered(scanning = false) {
    const root = activeRoot.get()
    const q = searchQuery.get().trim().toLowerCase()
    const list = allWalls.get().filter((w) => {
        if (root !== "ALL" && w.root !== root) return false
        if (q && !w.name.toLowerCase().includes(q)) return false
        return true
    })
    setWallRows(chunkRows(list))

    if (list.length > 0 || scanning) {
        setEmptyHint("")
    } else if (wallDirs.get().length === 0) {
        setEmptyHint("No hay carpetas configuradas. Pulsa «Examinar» para añadir una.")
    } else {
        setEmptyHint("Sin fondos en esta vista.")
    }
}

function stopActiveScan() {
    scanGeneration++
    if (flushTimer !== null) {
        GLib.source_remove(flushTimer)
        flushTimer = null
    }
    if (activeProc !== null) {
        try {
            activeProc.force_exit()
        } catch {}
        activeProc = null
    }
}

export function loadWallpapersProgressive() {
    stopActiveScan()
    const gen = scanGeneration

    const collected: WallpaperItem[] = []
    let committedCount = 0
    let streamDone = false

    setAllWalls([])
    setWallRows([])
    setEmptyHint("")

    const commitBatch = (final = false) => {
        if (gen !== scanGeneration) return
        if (committedCount < collected.length) {
            committedCount = final ? collected.length : Math.min(collected.length, committedCount + 24)
            setAllWalls(collected.slice(0, committedCount))
            recomputeFiltered(!final)
        } else if (final) {
            recomputeFiltered(false)
        }
    }

    let lastActivityAt = Date.now()
    flushTimer = GLib.timeout_add(GLib.PRIORITY_DEFAULT, 120, () => {
        if (gen !== scanGeneration) {
            flushTimer = null
            return GLib.SOURCE_REMOVE
        }
        if (activeProc !== null && Date.now() - lastActivityAt > 15_000) {
            stopActiveScan()
            recomputeFiltered(false)
            return GLib.SOURCE_REMOVE
        }
        if (committedCount < collected.length) {
            commitBatch(false)
        } else if (streamDone) {
            commitBatch(true)
            flushTimer = null
            return GLib.SOURCE_REMOVE
        }
        return GLib.SOURCE_CONTINUE
    })

    try {
        const proc = Gio.Subprocess.new(
            ["python3", SCAN_SCRIPT],
            Gio.SubprocessFlags.STDOUT_PIPE | Gio.SubprocessFlags.STDERR_SILENCE
        )
        activeProc = proc
        const stdout = proc.get_stdout_pipe()
        if (!stdout) return
        const stream = new Gio.DataInputStream({ base_stream: stdout })

        const readNext = () => {
            stream.read_line_async(GLib.PRIORITY_DEFAULT, null, (s, res) => {
                if (gen !== scanGeneration) return
                lastActivityAt = Date.now()
                try {
                    const [line] = s!.read_line_finish_utf8(res)
                    if (line === null) {
                        streamDone = true
                        activeProc = null
                        return
                    }
                    const trimmed = line.trim()
                    if (trimmed) {
                        const msg = JSON.parse(trimmed)
                        if (msg.type === "meta") {
                            if (msg.current || msg.current_real) {
                                setCurrentWall({
                                    path: msg.current || "",
                                    real: msg.current_real || msg.current || "",
                                })
                            }
                            if (Array.isArray(msg.dirs)) {
                                setWallDirs(msg.dirs)
                                if (activeRoot.get() !== "ALL" && !msg.dirs.some((d: WallDir) => d.path === activeRoot.get())) {
                                    setActiveRoot("ALL")
                                }
                            }
                        } else if (msg.type === "item") {
                            collected.push(msg as WallpaperItem)
                        } else if (msg.type === "done") {
                            streamDone = true
                        }
                    }
                    readNext()
                } catch {
                    streamDone = true
                    activeProc = null
                }
            })
        }
        readNext()
    } catch {}
}

async function addFolderPath(folderPath: string) {
    try {
        const out = await execAsync([
            "python3", SCAN_SCRIPT, "--add", folderPath,
        ])
        const dirs = JSON.parse(out) as WallDir[]
        setWallDirs(dirs)
        setActiveRoot(folderPath)
    } catch (e) {
        console.error("[typetest] addFolderPath:", String(e))
    }
}

async function removeFolderPath(folderPath: string) {
    try {
        const out = await execAsync([
            "python3", SCAN_SCRIPT, "--remove", folderPath,
        ])
        const dirs = JSON.parse(out) as WallDir[]
        setWallDirs(dirs)
        if (activeRoot.get() === folderPath) setActiveRoot("ALL")
        loadWallpapersProgressive()
    } catch (e) {
        console.error("[typetest] removeFolderPath:", String(e))
    }
}

let addFolderBtn: Gtk.Button | null = null

function browseAndAddFolder() {
    stopActiveScan()
    // El overlay queda visible; el diálogo se abre con la ventana de
    // Fondos como padre (select_folder(parent)), así aparece enfocado y
    // modal sobre ella en Wayland en vez de perderse en otro workspace.

    GLib.timeout_add(GLib.PRIORITY_DEFAULT, 80, () => {
        try {
            const dialog = new Gtk.FileDialog({
                title: "Seleccionar carpeta de fondos",
                modal: true,
            })
            const parent = addFolderBtn?.get_root() as Gtk.Window | null | undefined
            dialog.select_folder(parent ?? null, null, (_, res) => {
                let picked: string | null = null
                try {
                    const folder = dialog.select_folder_finish(res)
                    picked = folder?.get_path() ?? null
                } catch {}

                setFondosVisible(true)
                if (picked) {
                    addFolderPath(picked).then(() => loadWallpapersProgressive())
                } else {
                    loadWallpapersProgressive()
                }
            })
        } catch {
            setFondosVisible(true)
            loadWallpapersProgressive()
        }
        return GLib.SOURCE_REMOVE
    })
}

export function openFondosModal() {
    setSearchQuery("")
    setManageDirsOpen(false)
    setFondosVisible(true)
    loadWallpapersProgressive()
    GLib.idle_add(GLib.PRIORITY_DEFAULT, () => {
        searchEntryRef?.grab_focus()
        return GLib.SOURCE_REMOVE
    })
}

export function closeFondosModal() {
    stopActiveScan()
    setFondosVisible(false)
}

export function toggleFondosModal() {
    if (fondosVisible.get()) {
        closeFondosModal()
    } else {
        openFondosModal()
    }
}

export async function applyWallpaper(item: WallpaperItem) {
    setCurrentWall({ path: item.path, real: item.real_path || item.path })
    closeFondosModal()

    // Un solo aplicador en cadena (nunca dos daemons en paralelo):
    // 1) `fondo poner` (guarda estado y fondo de bloqueo), 2) awww, 3) swww.
    let applied = false
    if (GLib.file_test(FONDO_BIN, GLib.FileTest.IS_EXECUTABLE)) {
        try {
            await execAsync([FONDO_BIN, "poner", item.path])
            applied = true
        } catch {}
    }
    if (!applied) {
        try {
            await execAsync(["awww", "img", item.path, "--transition-type", "fade", "--transition-duration", "0.35"])
            applied = true
        } catch {}
    }
    if (!applied) {
        try {
            await execAsync(["swww", "img", item.path, "--transition-type", "fade", "--transition-duration", "0.35"])
            applied = true
        } catch (e) {
            console.error("[typetest] applyWallpaper sin daemon de fondo:", String(e))
        }
    }

    // La caché con el fondo ORIGINAL se escribe solo tras aplicar con éxito;
    // la consume el backdrop del bloqueo (blur_lock_wall.py).
    if (applied) {
        GLib.file_set_contents(`${GLib.get_home_dir()}/.cache/fondo_current`, item.path)
    }

    GLib.timeout_add(GLib.PRIORITY_DEFAULT, 450, () => {
        refreshLockBackdrop()
        return GLib.SOURCE_REMOVE
    })
}

export async function applyRandomWallpaper(): Promise<string> {
    try {
        const out = await execAsync(["python3", SCAN_SCRIPT, "--random"])
        const pick = JSON.parse(out) as { path?: string; real_path?: string }
        if (!pick.path) return "sin-fondos"
        await applyWallpaper({
            path: pick.path,
            real_path: pick.real_path || pick.path,
            thumb: "",
            name: "",
            root: "",
        })
        return "fondo-aleatorio"
    } catch (e) {
        console.error("[typetest] applyRandomWallpaper:", String(e))
        return "sin-fondos"
    }
}

function WallpaperCell(item: WallpaperItem | null) {
    if (!item) {
        return <box hexpand />
    }
    const gfile = Gio.File.new_for_path(item.thumb)

    return (
        <button
            hexpand
            cssClasses={currentWall((cw) =>
                isSelectedWall(item, cw) ? ["wall-item", "selected"] : ["wall-item"]
            )}
            onClicked={() => applyWallpaper(item)}
        >
            <box orientation={Gtk.Orientation.VERTICAL} spacing={8}>
                <box cssClasses={["wall-frame"]} overflow={Gtk.Overflow.HIDDEN}>
                    <Gtk.Picture
                        file={gfile}
                        canShrink={true}
                        contentFit={Gtk.ContentFit.COVER}
                        widthRequest={260}
                        heightRequest={162}
                        hexpand
                    />
                </box>
                <box spacing={6}>
                    <label
                        cssClasses={["wall-lbl"]}
                        ellipsize={Pango.EllipsizeMode.END}
                        maxWidthChars={24}
                        xalign={0}
                        hexpand
                        label={item.name}
                    />
                    <label
                        cssClasses={["wall-active-badge"]}
                        visible={currentWall((cw) => isSelectedWall(item, cw))}
                        label="Activo"
                    />
                </box>
            </box>
        </button>
    )
}

export function Fondos(monitor: Gdk.Monitor) {
    return (
        <window
            name="typetest-fondos"
            namespace="typetest-fondos"
            cssClasses={["TransparentWindow"]}
            gdkmonitor={monitor}
            exclusivity={Astal.Exclusivity.IGNORE}
            layer={Astal.Layer.OVERLAY}
            anchor={Astal.WindowAnchor.TOP | Astal.WindowAnchor.BOTTOM | Astal.WindowAnchor.LEFT | Astal.WindowAnchor.RIGHT}
            keymode={Astal.Keymode.ON_DEMAND}
            visible={fondosVisible}
            $={(self: Astal.Window) => {
                fondosWin = self
                app.add_window(self)
                self.connect("destroy", () => {
                    if (fondosWin === self) fondosWin = null
                })
            }}
        >
            <Gtk.EventControllerKey
                onKeyPressed={(_, keyval) => {
                    if (keyval === Gdk.KEY_Escape) {
                        closeFondosModal()
                    }
                }}
            />
            <Gtk.Overlay hexpand vexpand>
                <button cssClasses={["backdrop"]} hexpand vexpand onClicked={() => closeFondosModal()} />

                <box
                    $type="overlay"
                    orientation={Gtk.Orientation.VERTICAL}
                    cssClasses={["fondos-card"]}
                    widthRequest={868}
                    heightRequest={556}
                    halign={Gtk.Align.CENTER}
                    valign={Gtk.Align.CENTER}
                    spacing={12}
                >
                    {/* Barra superior: búsqueda + gestionar carpetas + examinar */}
                    <box spacing={8}>
                        <box cssClasses={["fondos-search-wrap"]} hexpand>
                            <Gtk.Entry
                                cssClasses={["fondos-search"]}
                                hexpand
                                placeholderText="Buscar fondo..."
                                $={(self: Gtk.Entry) => {
                                    searchEntryRef = self
                                    self.connect("notify::text", () => {
                                        setSearchQuery(self.text)
                                        recomputeFiltered(false)
                                    })
                                    const unsub = searchQuery.subscribe(() => {
                                        if (self.text !== searchQuery.get()) self.text = searchQuery.get()
                                    })
                                    self.connect("destroy", () => {
                                        unsub()
                                        if (searchEntryRef === self) searchEntryRef = null
                                    })
                                }}
                                onActivate={() => {
                                    const first = wallRows.get()[0]?.[0]
                                    if (first) applyWallpaper(first)
                                }}
                            />
                        </box>

                        <button
                            cssClasses={manageDirsOpen((o) => (o ? ["toolbar-btn", "active"] : ["toolbar-btn"]))}
                            onClicked={() => setManageDirsOpen(!manageDirsOpen.get())}
                        >
                            <box spacing={6}>
                                <label cssClasses={["nf"]} label={"\uf07b"} />
                                <label label={wallDirs((d) => `Carpetas (${d.length})`)} />
                            </box>
                        </button>

                        <button $={(b: Gtk.Button) => { addFolderBtn = b }} cssClasses={["toolbar-btn", "primary"]} onClicked={() => browseAndAddFolder()}>
                            <box spacing={6}>
                                <label cssClasses={["nf"]} label={"\uf067"} />
                                <label label="Examinar" />
                            </box>
                        </button>
                    </box>

                    {/* Panel desplegable de carpetas configuradas */}
                    <box
                        orientation={Gtk.Orientation.VERTICAL}
                        cssClasses={["dirs-panel"]}
                        spacing={6}
                        visible={manageDirsOpen}
                    >
                        <For each={wallDirs}>
                            {(dir) => (
                                <centerbox cssClasses={["dir-row"]}>
                                    <box $type="start" spacing={8}>
                                        <label cssClasses={["nf", "dir-icon"]} label={"\uf07c"} />
                                        <label cssClasses={["dir-path"]} label={dir.short} />
                                    </box>
                                    <button
                                        $type="end"
                                        cssClasses={["dir-del-btn"]}
                                        tooltipText="Quitar carpeta"
                                        onClicked={() => removeFolderPath(dir.path)}
                                    >
                                        <label cssClasses={["nf"]} label={"\uf00d"} />
                                    </button>
                                </centerbox>
                            )}
                        </For>
                        <label
                            cssClasses={["dir-empty"]}
                            xalign={0}
                            visible={wallDirs((d) => d.length === 0)}
                            label="Sin carpetas configuradas."
                        />
                    </box>

                    {/* Filtros rápidos por carpeta */}
                    <box spacing={8} visible={wallDirs((d) => d.length > 0)}>
                        <button
                            cssClasses={activeRoot((ar) => (ar === "ALL" ? ["chip-btn", "active"] : ["chip-btn"]))}
                            onClicked={() => {
                                setActiveRoot("ALL")
                                recomputeFiltered(false)
                            }}
                        >
                            <label label="Todas" />
                        </button>
                        <For each={wallDirs}>
                            {(dir) => (
                                <box
                                    cssClasses={activeRoot((ar) => (ar === dir.path ? ["chip-group", "active"] : ["chip-group"]))}
                                >
                                    <button
                                        focusable={false}
                                        cssClasses={["chip-main"]}
                                        onClicked={() => {
                                            setActiveRoot(dir.path)
                                            recomputeFiltered(false)
                                        }}
                                    >
                                        <label label={dir.label} />
                                    </button>
                                    <button
                                        focusable={false}
                                        cssClasses={["chip-del"]}
                                        tooltipText={`Quitar ${dir.short}`}
                                        onClicked={() => removeFolderPath(dir.path)}
                                    >
                                        <label cssClasses={["nf"]} label={"\uf00d"} />
                                    </button>
                                </box>
                            )}
                        </For>
                    </box>

                    {/* Estado vacío */}
                    <box vexpand hexpand halign={Gtk.Align.CENTER} valign={Gtk.Align.CENTER} visible={emptyHint((h) => h.length > 0)}>
                        <label cssClasses={["empty-hint"]} label={emptyHint} />
                    </box>

                    {/* Rejilla de 3 columnas */}
                    <Gtk.ScrolledWindow
                        hscrollbarPolicy={Gtk.PolicyType.NEVER}
                        vexpand
                        hexpand
                        visible={emptyHint((h) => h.length === 0)}
                    >
                        <box orientation={Gtk.Orientation.VERTICAL} spacing={12} valign={Gtk.Align.START}>
                            <For each={wallRows}>
                                {(row) => (
                                    <box homogeneous spacing={12}>
                                        {WallpaperCell(row[0])}
                                        {WallpaperCell(row[1])}
                                        {WallpaperCell(row[2])}
                                    </box>
                                )}
                            </For>
                        </box>
                    </Gtk.ScrolledWindow>
                </box>
            </Gtk.Overlay>
        </window>
    )
}
