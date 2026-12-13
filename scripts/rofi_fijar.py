# Deja las apps de MacDots arriba del menú (rofi ordena por veces usadas).
# Se vuelve a hacer en cada arranque de la barra.
import os
from pathlib import Path

NUESTRAS = ["macdots-chat.desktop", "macdots-monitor.desktop", "macdots-fondos.desktop"]


def fijar(cache: Path) -> None:
    try:
        lineas = cache.read_text(encoding="utf-8").splitlines()
    except FileNotFoundError:
        lineas = []
    otras, maximo = [], 0
    for linea in lineas:
        veces, _, nombre = linea.partition(" ")
        if nombre in NUESTRAS or not veces.isdigit():
            continue
        otras.append(linea)
        maximo = max(maximo, int(veces))
    arriba = [f"{maximo + 1000 - i} {nombre}" for i, nombre in enumerate(NUESTRAS)]
    cache.parent.mkdir(parents=True, exist_ok=True)
    temporal = cache.with_name(cache.name + ".macdots")
    temporal.write_text("\n".join(arriba + otras) + "\n", encoding="utf-8")
    os.replace(temporal, cache)


# Buscador y pie del menú: (buscar, abrir, navegar, cerrar).
TEXTOS = {
    "es": ("Buscar aplicación...", "abrir", "navegar", "cerrar"),
    "en": ("Search applications...", "open", "navigate", "close"),
    "pt": ("Procurar aplicação...", "abrir", "navegar", "fechar"),
    "fr": ("Rechercher une application...", "ouvrir", "naviguer", "fermer"),
    "de": ("Anwendung suchen...", "öffnen", "auswählen", "schließen"),
    "it": ("Cerca applicazione...", "apri", "naviga", "chiudi"),
    "ru": ("Поиск приложения...", "открыть", "выбор", "закрыть"),
    "pl": ("Szukaj aplikacji...", "otwórz", "nawiguj", "zamknij"),
    "tr": ("Uygulama ara...", "aç", "gezin", "kapat"),
    "zh": ("搜索应用…", "打开", "选择", "关闭"),
    "ja": ("アプリを検索…", "開く", "移動", "閉じる"),
    "ko": ("앱 검색…", "열기", "이동", "닫기"),
}


def idioma(config: Path) -> str:
    # El mismo orden que la barra: lo elegido en Ajustes y, si no, el sistema.
    try:
        elegido = (config / "macdots" / "idioma").read_text(encoding="utf-8").strip()
    except OSError:
        elegido = ""
    if elegido in TEXTOS:
        return elegido
    sistema = (os.environ.get("LC_ALL") or os.environ.get("LC_MESSAGES") or os.environ.get("LANG") or "")[:2]
    return sistema if sistema in TEXTOS else "en"


def traducir(config: Path) -> None:
    buscar, abrir, navegar, cerrar = TEXTOS[idioma(config)]
    destino = config / "rofi" / "macdots-idioma.rasi"
    destino.parent.mkdir(parents=True, exist_ok=True)
    destino.write_text(
        f'entry {{ placeholder: "{buscar}"; }}\n'
        f'textbox-hints {{ str: "↵ {abrir}   ·   ↑↓ {navegar}   ·   Esc {cerrar}"; }}\n',
        encoding="utf-8",
    )


if __name__ == "__main__":
    base = os.environ.get("XDG_CACHE_HOME") or str(Path.home() / ".cache")
    fijar(Path(base) / "rofi3.druncache")
    traducir(Path(os.environ.get("XDG_CONFIG_HOME") or Path.home() / ".config"))
