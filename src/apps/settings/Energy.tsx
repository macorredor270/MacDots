// Modo de energía: silencioso, equilibrado o máximo (power-profiles-daemon).
import { Gtk } from "ags/gtk4"
import { tx } from "../../i18n"
import { applyPowerProfile, powerProfile, powerProfiles, refreshPowerProfile } from "../../services/settings"
import { AdminPasswordBox, INSTALLER, adminBusy, runAdmin } from "./Security"

const MODES = [
  { id: "power-saver", lbl: () => tx("Silencioso"), desc: () => tx("Menos consumo y menos ruido. En portátiles baja el brillo al 50 %.") },
  { id: "balanced", lbl: () => tx("Equilibrado"), desc: () => tx("La CPU sube y baja según la carga.") },
  { id: "performance", lbl: () => tx("Máximo"), desc: () => tx("La CPU va siempre a fondo. Más consumo y más ruido.") },
]

async function install() {
  await runAdmin("energia", [INSTALLER, "energia", "instalar"])
  await refreshPowerProfile()
}

export function EnergyRow() {
  return (
    <box orientation={Gtk.Orientation.VERTICAL} cssClasses={["set-row"]} spacing={10}>
      <label cssClasses={["set-row-title"]} xalign={0} label={tx("Modo de energía")} />
      <box cssClasses={["set-segmented"]} homogeneous visible={powerProfile((p) => p !== null)}>
        {MODES.map((m) => (
          <button
            cssClasses={powerProfile((cur) => (cur === m.id ? ["set-seg", "active"] : ["set-seg"]))}
            sensitive={powerProfiles((l) => l.includes(m.id))}
            tooltipText={powerProfiles((l) => (l.includes(m.id) ? "" : tx("Este equipo no lo admite")))}
            onClicked={() => applyPowerProfile(m.id)}
          >
            <label label={m.lbl()} />
          </button>
        ))}
      </box>
      <label
        cssClasses={["set-row-desc"]}
        xalign={0}
        wrap
        visible={powerProfile((p) => p !== null)}
        label={powerProfile((p) => MODES.find((m) => m.id === p)?.desc() ?? "")}
      />
      <box spacing={12} visible={powerProfile((p) => p === null)}>
        <label
          cssClasses={["set-row-desc"]}
          xalign={0}
          wrap
          hexpand
          maxWidthChars={60}
          label={tx("Para elegir entre silencioso, equilibrado y máximo hace falta el servicio de perfiles de energía.")}
        />
        <button
          cssClasses={["set-btn"]}
          valign={Gtk.Align.CENTER}
          sensitive={adminBusy((b) => !b)}
          onClicked={() => void install()}
        >
          <label label={adminBusy((b) => (b === "energia" ? tx("Instalando…") : tx("Instalar")))} />
        </button>
      </box>
      <AdminPasswordBox />
    </box>
  )
}
