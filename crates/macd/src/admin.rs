//! What needs an administrator. The installer does it, and `sudo` asks for the password in a
//! window of the shell.

use std::{
    collections::BTreeMap,
    path::Path,
    process::{Command, Stdio},
};

use macdots_proto::{
    message::{Event, Layer},
    paths,
};
use serde_json::Value;

const INSTALLER: &str = "macdots-install";
const POWER_SERVICES: [&str; 2] = ["power-profiles-daemon", "tuned-ppd"];
const LAYERS: [(Layer, &str); 5] = [
    (Layer::Firewall, "cortafuegos"),
    (Layer::Ssh, "ssh"),
    (Layer::Kernel, "nucleo"),
    (Layer::Keyring, "llavero"),
    (Layer::Mitigations, "mitigaciones"),
];

pub fn event(failed: bool) -> Event {
    let state = Command::new(INSTALLER)
        .args(["seguridad", "estado"])
        .stdin(Stdio::null())
        .output()
        .ok()
        .and_then(|output| serde_json::from_slice(&output.stdout).ok())
        .unwrap_or(Value::Null);
    Event::Admin {
        layers: layers(&state),
        mitigations_now: state["mitigaciones_ahora"].as_bool(),
        power_profiles: POWER_SERVICES.iter().any(|name| {
            Path::new("/usr/lib/systemd/system")
                .join(format!("{name}.service"))
                .exists()
        }),
        failed,
    }
}

/// One that is missing in the answer is unknown; `null`, not installed.
fn layers(state: &Value) -> BTreeMap<Layer, Option<bool>> {
    LAYERS
        .iter()
        .filter_map(|(layer, name)| Some((*layer, state.get(name)?.as_bool())))
        .collect()
}

pub fn set_security(layer: Layer, on: bool) -> Event {
    let action = if on { "activar" } else { "desactivar" };
    let name = LAYERS.iter().find(|(id, _)| *id == layer);
    run(&["seguridad", action, name.map_or("", |(_, name)| name)])
}

pub fn install_power_profiles() -> Event {
    run(&["energia", "instalar"])
}

pub fn style_login() -> Event {
    run(&["sddm"])
}

fn run(args: &[&str]) -> Event {
    let Some(project) = paths::project_dir() else {
        return Event::Error {
            message: "HOME is not set".into(),
        };
    };
    let output = Command::new(INSTALLER)
        .args(args)
        .env("SUDO_ASKPASS", project.join("scripts/askpass"))
        // No questions in a terminal that does not exist.
        .env("MACDOTS_GUI", "1")
        .stdin(Stdio::null())
        .output();
    let done = match output {
        Ok(output) => output.status.success(),
        Err(error) => {
            eprintln!("macd: {INSTALLER}: {error}");
            false
        }
    };
    event(!done)
}

#[cfg(test)]
mod tests {
    use macdots_proto::message::Layer;
    use serde_json::json;

    #[test]
    fn a_layer_can_be_on_missing_or_unknown() {
        let layers = super::layers(&json!({ "cortafuegos": true, "ssh": null }));
        assert_eq!(layers.get(&Layer::Firewall), Some(&Some(true)));
        assert_eq!(layers.get(&Layer::Ssh), Some(&None));
        assert_eq!(layers.get(&Layer::Kernel), None);
    }
}
