//! Commands that only exist in an agent's own terminal: the chat opens it with the same session
//! and comes back when it closes.
//! Taken on 2026-12-29 from the `/` menu of each installed program and its official reference,
//! without the ones the agent already accepts from the chat.

use super::agents::{Agente, CLAUDE};
use crate::util;

/// One `name description` per line.
const COMANDOS: [(&str, &str); 7] = [
    (
        CLAUDE,
        "permissions reglas de permisos
hooks ver los hooks
diff revisar los cambios
memory editar CLAUDE.md y la memoria
plugin gestionar plugins
skills lista de skills
branch bifurcar la conversación
fork copiar la conversación a otra sesión de fondo
background dejar la sesión trabajando de fondo
sandbox activar o quitar el sandbox
statusline configurar la barra de estado
ide integración con el editor
keybindings editar los atajos
voice dictado por voz
workflows ver los flujos en marcha
chrome Claude en Chrome
cd cambiar de carpeta
add-dir añadir otra carpeta
privacy-settings privacidad
tui cambiar el modo de pantalla
remote-control controlar la sesión desde claude.ai
teleport traer una sesión de la nube
desktop seguir en la app de escritorio
mobile QR de la app móvil
upgrade cambiar de plan
terminal-setup configurar shift+↵
install-github-app instalar la app de GitHub
bug informar de un fallo",
    ),
    (
        "codex-acp",
        "presets prompts y comandos guardados
diff ver los cambios
fork bifurcar la conversación
side conversación aparte
worktree seguir en otro worktree
init crear AGENTS.md
recap resumir la conversación
approve aprobar un reintento denegado
memories configurar la memoria
hooks ver y gestionar los hooks
plugins explorar plugins
apps conectar aplicaciones
agents centro de agentes
subagents cambiar de subagente
import importar de Claude Code o Cursor
ide contexto del editor
fast nivel de servicio rápido
ps terminales de fondo
stop parar las terminales de fondo
archive archivar la sesión
delete borrar la sesión para siempre
cd cambiar de carpeta
pwd ver la carpeta
usage uso de la cuenta
voice conversación por voz
daemon servidor de fondo
rc control remoto
app seguir en la app de escritorio
experimental funciones experimentales
daybreak acceso para ciberseguridad
warnings avisos guardados
debug-config diagnóstico de la configuración
feedback enviar comentarios
keymap cambiar los atajos
statusline configurar la barra de estado
title título de la terminal
pets mascota
raw texto sin formato para copiar
tui modo de pantalla",
    ),
    (
        "grok-build",
        "context uso del contexto
session-info datos de la sesión
compact resumir la conversación
fork bifurcar la conversación
rewind volver a un punto anterior
tree árbol de la sesión
rename renombrar la sesión
delete borrar la sesión
pin fijar la sesión
unpin dejar de fijarla
dashboard panel de sesiones
home pantalla de inicio
plan modo plan
view-plan ver el plan
always-approve aprobar siempre
auto-review revisión automática
context-window tamaño del contexto
goal objetivo autónomo
loop repetir un prompt cada cierto tiempo
deep-research investigación de fondo
workflow lanzar un flujo
workflows flujos guardados
imagine generar una imagen
imagine-video generar un vídeo
memory memoria
flush guardar la memoria ahora
dream ordenar la memoria
remember recordar algo
skills skills instaladas
plugins gestionar plugins
marketplace tienda de plugins
hooks gestionar los hooks
mcps servidores MCP
config-agents definiciones de agentes
personas gestionar personas
btw pregunta aparte
history buscar en los prompts
import-claude importar los ajustes de Claude
remote control remoto
usage uso y facturación
team cambiar de equipo
privacy privacidad
logout cerrar la sesión de la cuenta
settings ajustes
doctor revisar la terminal
docs guías
tutorial tutorial
release-notes novedades
feedback enviar comentarios
multiline entrada de varias líneas
edit-prompt escribir en el editor
compact-mode vista compacta
density detalle de las herramientas
vim-mode teclas de vim
minimal vista mínima
fullscreen pantalla completa
timestamps mostrar la hora",
    ),
    (
        "opencode",
        "diff ver los cambios
undo deshacer el último mensaje
redo rehacer lo deshecho
fork bifurcar la sesión
timeline ir a un mensaje
rename renombrar la sesión
btw pregunta aparte
skills lista de skills
mcps servidores MCP
plugins gestionar plugins
connect conectar un proveedor
status ver el estado
usage uso del plan
stats estadísticas de uso
settings ajustes
cd cambiar de carpeta
open abrir una sesión o proyecto
worktrees gestionar worktrees
editor escribir en el editor
pair emparejar un dispositivo
reload recargar la configuración
restart reiniciar el servicio
update actualizar OpenCode
highlights novedades
debug información de depuración",
    ),
    (
        "github-copilot-cli",
        "diff revisar los cambios
pr pull requests de la rama
delegate mandar la sesión a GitHub
tasks subagentes y tareas de fondo
subagents configurar los subagentes
fork bifurcar la sesión
rewind volver a un punto anterior
worktree seguir en otro worktree
move llevar los cambios a un worktree
ask pregunta aparte
refine mejorar un prompt
search buscar en la conversación
instructions archivos de instrucciones
lsp servidores de lenguaje
ide conectar con el editor
settings ajustes
limits límites de la sesión
environments entornos
ahp servidores de sesiones
computer uso del ordenador
keep-alive evitar la suspensión
voice dictado por voz
statusline configurar la barra de estado
footer configurar la barra de estado
terminal-setup configurar shift+↵
user cuentas
logout cerrar la sesión de la cuenta
diagnose analizar los registros
collect-debug-logs reunir los registros
experimental funciones experimentales
changelog novedades
version versión instalada
update actualizar Copilot
restart reiniciar Copilot
app app de escritorio
feedback enviar comentarios",
    ),
    (
        "antigravity-acp",
        "diff ver los cambios
context uso del contexto
rewind volver a un punto anterior
fork bifurcar la conversación
rename renombrar la conversación
btw pregunta aparte
tasks tareas de fondo
agents agentes y subagentes
artifact revisar los artefactos
skills lista de skills
mcp servidores MCP
plugin gestionar plugins
hooks gestionar los hooks
projects gestionar proyectos
add-dir añadir otra carpeta
open abrir un archivo
credits créditos restantes
upgrade cambiar de plan
thinking ver el razonamiento
voice voz
record dictar un prompt
remote-control control remoto
keybindings editar los atajos
statusline barra de estado
title título de la terminal
detach dejar las sesiones de fondo
changelog novedades
feedback enviar comentarios
logout cerrar la sesión de la cuenta",
    ),
    (
        "kilo",
        "compact resumir la conversación
diff ver los cambios
undo deshacer el último mensaje
redo rehacer lo deshecho
fork bifurcar la sesión
timeline ir a un mensaje
rename renombrar la sesión
move llevar la sesión a otra carpeta
share compartir la sesión
unshare dejar de compartirla
copy-session copiar toda la sesión
skills lista de skills
mcps servidores MCP
memory memoria
indexing índice del código
process procesos de fondo
sandbox activar o quitar el sandbox
auto-approve aprobar todo sin preguntar
connect conectar un proveedor
status ver el estado
usage planes y cuota
cost-alert aviso de gasto
profile perfil de Kilo
teams cambiar de equipo
remote control remoto
editor escribir en el editor
thinking mostrar el razonamiento
timestamps mostrar la hora
privacy ocultar los datos personales
caffeinate evitar la suspensión
reload recargar la configuración
about versión y entorno
debug información de depuración",
    ),
];

pub fn comandos(id: &str) -> impl Iterator<Item = (&'static str, &'static str)> {
    let lista = COMANDOS.iter().find(|c| c.0 == id).map_or("", |c| c.1);
    lista.lines().filter_map(|l| l.split_once(' '))
}

/// How to open the agent's own terminal, with this session and with `comando` already typed
/// where the program allows it. None when that terminal is not known.
pub fn orden(a: &Agente, sesion: &str, comando: &str) -> Option<Vec<String>> {
    let mut o = a.programa.clone();
    let con = |bandera: &str| -> Vec<String> {
        if sesion.is_empty() {
            return vec![];
        }
        vec![bandera.into(), sesion.into()]
    };
    let mut escrito: Vec<String> = vec![];
    match a.id.as_str() {
        CLAUDE => {
            o.extend(con("--resume"));
            escrito.push(comando.into());
        }
        // the adapter is another program; its package brings the real one along
        "codex-acp" => {
            if util::has("codex") {
                o = vec!["codex".into()];
            } else if o.first().is_some_and(|p| p == "npx") {
                o.insert(o.len() - 1, "-p".into());
                o.push("codex".into());
            } else {
                return None;
            }
            // its background server would keep the session and the chat could not take it back
            o.push("--no-daemon".into());
            o.extend(con("resume"));
        }
        "grok-build" => o.extend(con("--resume")),
        "opencode" => {
            o.extend(con("-s"));
            escrito.extend(["--prompt".into(), comando.into()]);
        }
        "kilo" => o.extend(con("-s")),
        "github-copilot-cli" => {
            o.extend(con("--resume").first().map(|b| format!("{b}={sesion}")));
            escrito.extend(["-i".into(), comando.into()]);
        }
        "antigravity-acp" => o.extend(con("--conversation")),
        _ => return None,
    }
    if !comando.is_empty() {
        o.extend(escrito);
    }
    Some(o)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::claude::agents::Origen;

    fn agente(id: &str, programa: &[&str]) -> Agente {
        Agente {
            id: id.into(),
            nombre: id.into(),
            programa: programa.iter().map(|p| p.to_string()).collect(),
            args: vec!["acp".into()],
            origen: Origen::Listo,
            version: String::new(),
        }
    }

    #[test]
    fn every_line_is_a_command_and_none_repeats() {
        for (id, lista) in COMANDOS {
            let mut nombres: Vec<&str> = comandos(id).map(|c| c.0).collect();
            assert_eq!(nombres.len(), lista.lines().count(), "{id}");
            nombres.sort_unstable();
            nombres.dedup();
            assert_eq!(nombres.len(), lista.lines().count(), "{id}");
        }
    }

    #[test]
    fn opens_the_same_session() {
        let o = orden(&agente("opencode", &["opencode"]), "s1", "/diff").unwrap();
        assert_eq!(o, ["opencode", "-s", "s1", "--prompt", "/diff"]);
        let o = orden(&agente("github-copilot-cli", &["copilot"]), "s1", "/diff").unwrap();
        assert_eq!(o, ["copilot", "--resume=s1", "-i", "/diff"]);
        let o = orden(&agente("github-copilot-cli", &["copilot"]), "", "").unwrap();
        assert_eq!(o, ["copilot"]);
        assert!(orden(&agente("x", &["x"]), "s1", "/diff").is_none());
        if !util::has("codex") {
            let o = orden(&agente("codex-acp", &["npx", "-y", "p@1"]), "s1", "/diff").unwrap();
            assert_eq!(
                o,
                [
                    "npx",
                    "-y",
                    "-p",
                    "p@1",
                    "codex",
                    "--no-daemon",
                    "resume",
                    "s1"
                ]
            );
        }
    }
}
