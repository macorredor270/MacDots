import GLib from "gi://GLib"
import { createState } from "ags"
import { execAsync } from "ags/process"

export type PlaybackStatus = "Playing" | "Paused" | "Stopped"
export type LoopStatus = "None" | "Track" | "Playlist"

export interface MediaState {
  hasPlayer: boolean
  players: string[]
  selectedPlayer: string
  playerName: string
  status: PlaybackStatus
  title: string
  artist: string
  album: string
  artUrl: string
  artPath: string
  positionSec: number
  lengthSec: number
  shuffle: boolean
  loop: LoopStatus
  volume: number
}

const EMPTY_MEDIA: MediaState = {
  hasPlayer: false,
  players: [],
  selectedPlayer: "",
  playerName: "",
  status: "Stopped",
  title: "",
  artist: "",
  album: "",
  artUrl: "",
  artPath: "",
  positionSec: 0,
  lengthSec: 0,
  shuffle: false,
  loop: "None",
  volume: 100,
}

export const [mediaState, setMediaState] = createState<MediaState>(EMPTY_MEDIA)

const ART_CACHE_DIR = `${GLib.get_user_cache_dir()}/typetest-media`
GLib.mkdir_with_parents(ART_CACHE_DIR, 0o700)

let preferredPlayer = ""
let lastArtUrl = ""
let cachedArtPath = ""
let fetchingArtUrl = ""
let pollBusy = false
let seekLockUntil = 0
let volLockUntil = 0

export function prettyPlayerName(raw: string): string {
  const base = raw.split(".")[0] || raw
  if (!base) return "Reproductor"
  const lower = base.toLowerCase()
  if (lower === "spotify") return "Spotify"
  if (lower === "firefox") return "Firefox"
  if (lower === "chromium") return "Chromium"
  if (lower === "chrome" || lower === "google-chrome") return "Chrome"
  if (lower === "mpv") return "mpv"
  if (lower === "vlc") return "VLC"
  return base.charAt(0).toUpperCase() + base.slice(1)
}

export function formatMediaTime(sec: number): string {
  if (!Number.isFinite(sec) || sec < 0) return "0:00"
  const total = Math.floor(sec)
  const m = Math.floor(total / 60)
  const s = total % 60
  return `${m}:${String(s).padStart(2, "0")}`
}

function resolveArtUrl(url: string) {
  if (!url) {
    lastArtUrl = ""
    cachedArtPath = ""
    return
  }
  if (url === lastArtUrl) return
  lastArtUrl = url

  if (url.startsWith("file://")) {
    try {
      const decoded = decodeURIComponent(url.slice("file://".length))
      if (GLib.file_test(decoded, GLib.FileTest.EXISTS)) {
        cachedArtPath = decoded
        setMediaState((curr) => ({ ...curr, artPath: decoded }))
        return
      }
    } catch {}
  }

  if (url.startsWith("http://") || url.startsWith("https://")) {
    const hash =
      GLib.compute_checksum_for_string(GLib.ChecksumType.SHA1, url, -1) ??
      "cover"
    const dst = `${ART_CACHE_DIR}/${hash}.img`
    if (GLib.file_test(dst, GLib.FileTest.EXISTS)) {
      cachedArtPath = dst
      setMediaState((curr) => ({ ...curr, artPath: dst }))
      return
    }
    if (fetchingArtUrl === url) return
    fetchingArtUrl = url
    const tmp = `${dst}.tmp`
    execAsync(["curl", "-sSL", "--max-time", "5", "-o", tmp, url])
      .then(() => {
        if (GLib.file_test(tmp, GLib.FileTest.EXISTS)) {
          GLib.rename(tmp, dst)
          if (lastArtUrl === url) {
            cachedArtPath = dst
            setMediaState((curr) => ({ ...curr, artPath: dst }))
          }
        }
      })
      .catch(() => {})
      .finally(() => {
        if (fetchingArtUrl === url) fetchingArtUrl = ""
      })
    return
  }

  cachedArtPath = ""
}

function playerArgs(): string[] {
  const target = preferredPlayer || mediaState.get().selectedPlayer
  return target ? ["-p", target] : []
}

async function pollMedia() {
  if (pollBusy) return
  pollBusy = true
  try {
    const listOut = await execAsync(["playerctl", "-l"]).catch(() => "")
    const players = listOut
      .split("\n")
      .map((s) => s.trim())
      .filter((s) => s.length > 0)

    if (players.length === 0) {
      preferredPlayer = ""
      lastArtUrl = ""
      cachedArtPath = ""
      if (mediaState.get().hasPlayer) setMediaState(EMPTY_MEDIA)
      return
    }

    const selected =
      preferredPlayer && players.includes(preferredPlayer)
        ? preferredPlayer
        : players[0]
    preferredPlayer = selected

    const sep = "\u001f"
    const fmt = [
      "{{status}}",
      "{{title}}",
      "{{artist}}",
      "{{album}}",
      "{{mpris:artUrl}}",
      "{{mpris:length}}",
      "{{position}}",
      "{{volume}}",
      "{{shuffle}}",
      "{{loop}}",
    ].join(sep)

    const metaOut = await execAsync([
      "playerctl",
      "-p",
      selected,
      "metadata",
      "--format",
      fmt,
    ]).catch(() => "")
    if (!metaOut.trim()) {
      setMediaState((curr) => ({
        ...EMPTY_MEDIA,
        hasPlayer: true,
        players,
        selectedPlayer: selected,
        playerName: prettyPlayerName(selected),
        artPath: curr.artPath,
      }))
      return
    }

    const parts = metaOut.split(sep)
    const rawStatus = (parts[0] ?? "Stopped").trim()
    const status: PlaybackStatus =
      rawStatus === "Playing"
        ? "Playing"
        : rawStatus === "Paused"
          ? "Paused"
          : "Stopped"
    const title = (parts[1] ?? "").trim()
    const artist = (parts[2] ?? "").trim()
    const album = (parts[3] ?? "").trim()
    const artUrl = (parts[4] ?? "").trim()
    const lengthUs = Number.parseFloat(parts[5] ?? "0") || 0
    const posUs = Number.parseFloat(parts[6] ?? "0") || 0
    const volRaw = Number.parseFloat(parts[7] ?? "1")
    const shuffleRaw = (parts[8] ?? "").trim().toLowerCase()
    const loopRaw = (parts[9] ?? "None").trim()

    const lengthSec = Math.max(0, lengthUs / 1_000_000)
    const positionSec = Math.max(
      0,
      Math.min(lengthSec || Number.MAX_SAFE_INTEGER, posUs / 1_000_000),
    )
    const volume = Number.isFinite(volRaw)
      ? Math.max(0, Math.min(100, Math.round(volRaw * 100)))
      : 100
    const shuffle = shuffleRaw === "true" || shuffleRaw === "on"
    const loop: LoopStatus =
      loopRaw === "Track"
        ? "Track"
        : loopRaw === "Playlist"
          ? "Playlist"
          : "None"

    resolveArtUrl(artUrl)
    const now = Date.now()
    const prev = mediaState.get()

    setMediaState({
      hasPlayer: true,
      players,
      selectedPlayer: selected,
      playerName: prettyPlayerName(selected),
      status,
      title: title || prettyPlayerName(selected),
      artist,
      album,
      artUrl,
      artPath: artUrl === lastArtUrl ? cachedArtPath : "",
      positionSec: now < seekLockUntil ? prev.positionSec : positionSec,
      lengthSec,
      shuffle,
      loop,
      volume: now < volLockUntil ? prev.volume : volume,
    })
  } finally {
    pollBusy = false
  }
}

// Poll cada 1 s: ligero (~3 ms) y mantiene sincronizados posición, estado y reproductores.
void pollMedia()
GLib.timeout_add(GLib.PRIORITY_DEFAULT, 1000, () => {
  void pollMedia()
  return GLib.SOURCE_CONTINUE
})

export function mediaSelectPlayer(player: string) {
  preferredPlayer = player
  lastArtUrl = ""
  cachedArtPath = ""
  void pollMedia()
}

export function mediaPlayPause() {
  setMediaState((curr) => ({
    ...curr,
    status: curr.status === "Playing" ? "Paused" : "Playing",
  }))
  execAsync(["playerctl", ...playerArgs(), "play-pause"])
    .catch(() => {})
    .finally(() => void pollMedia())
}

export function mediaNext() {
  execAsync(["playerctl", ...playerArgs(), "next"])
    .catch(() => {})
    .finally(() => {
      GLib.timeout_add(GLib.PRIORITY_DEFAULT, 180, () => {
        void pollMedia()
        return GLib.SOURCE_REMOVE
      })
    })
}

export function mediaPrev() {
  execAsync(["playerctl", ...playerArgs(), "previous"])
    .catch(() => {})
    .finally(() => {
      GLib.timeout_add(GLib.PRIORITY_DEFAULT, 180, () => {
        void pollMedia()
        return GLib.SOURCE_REMOVE
      })
    })
}

export function mediaSeekTo(seconds: number) {
  const clamped = Math.max(0, Math.round(seconds))
  seekLockUntil = Date.now() + 900
  setMediaState((curr) => ({ ...curr, positionSec: clamped }))
  execAsync(["playerctl", ...playerArgs(), "position", String(clamped)]).catch(
    () => {},
  )
}

export function mediaToggleShuffle() {
  const next = !mediaState.get().shuffle
  setMediaState((curr) => ({ ...curr, shuffle: next }))
  execAsync(["playerctl", ...playerArgs(), "shuffle", next ? "On" : "Off"])
    .catch(() => {})
    .finally(() => void pollMedia())
}

export function mediaCycleLoop() {
  const curr = mediaState.get().loop
  const next: LoopStatus =
    curr === "None" ? "Playlist" : curr === "Playlist" ? "Track" : "None"
  setMediaState((s) => ({ ...s, loop: next }))
  execAsync(["playerctl", ...playerArgs(), "loop", next])
    .catch(() => {})
    .finally(() => void pollMedia())
}

export function mediaSetVolume(pct: number) {
  const clamped = Math.max(0, Math.min(100, Math.round(pct)))
  volLockUntil = Date.now() + 700
  setMediaState((curr) => ({ ...curr, volume: clamped }))
  execAsync([
    "playerctl",
    ...playerArgs(),
    "volume",
    (clamped / 100).toFixed(2),
  ]).catch(() => {})
}
