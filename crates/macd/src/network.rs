use std::{
    io::Write,
    process::{Command, Stdio},
};

use macdots_proto::message::{Connection, Event, SavedNetwork};

const WIFI: &str = "802-11-wireless";
const WIRED: &str = "802-3-ethernet";
/// Most seconds a network may take to answer.
const CONNECT_TIMEOUT: &str = "30";

pub fn event() -> Event {
    answer(false)
}

pub fn forget(uuid: &str) -> Event {
    if !is_uuid(uuid) {
        return done(Err("not a network uuid".into()));
    }
    done(nmcli(&["connection", "delete", "uuid", uuid]))
}

pub fn set_autoconnect(uuid: &str, on: bool) -> Event {
    if !is_uuid(uuid) {
        return done(Err("not a network uuid".into()));
    }
    let value = if on { "yes" } else { "no" };
    done(nmcli(&[
        "connection",
        "modify",
        "uuid",
        uuid,
        "connection.autoconnect",
        value,
    ]))
}

fn is_uuid(uuid: &str) -> bool {
    !uuid.is_empty()
        && uuid.len() <= 64
        && !uuid.starts_with('-')
        && uuid
            .bytes()
            .all(|byte| byte.is_ascii_hexdigit() || byte == b'-')
}

/// Joins a network that does not say its name. An empty password is an open network.
pub fn join_hidden(name: &str, password: &str) -> Event {
    done(join(name, password))
}

fn done(result: Result<String, String>) -> Event {
    if let Err(message) = &result {
        eprintln!("macd: {message}");
    }
    answer(result.is_err())
}

fn answer(failed: bool) -> Event {
    let read = || {
        Ok(Event::Networks {
            connection: connection()?,
            saved: saved(&nmcli(&[
                "-t",
                "-f",
                "UUID,TYPE,AUTOCONNECT,ACTIVE,NAME",
                "connection",
                "show",
            ])?),
            failed,
        })
    };
    read().unwrap_or_else(|message: String| Event::Error { message })
}

fn join(name: &str, password: &str) -> Result<String, String> {
    if name.is_empty() || name.len() > 32 || name.contains(char::is_control) {
        return Err("not a network name".into());
    }
    let mut add = vec![
        "connection",
        "add",
        "type",
        "wifi",
        "con-name",
        name,
        "autoconnect",
        "no",
        "ssid",
        name,
        "wifi.hidden",
        "yes",
    ];
    if !password.is_empty() {
        if !is_password(password) {
            return Err("not a Wi-Fi password".into());
        }
        add.extend(["wifi-sec.key-mgmt", "wpa-psk"]);
    }
    let known = uuids()?;
    let added = nmcli(&add)?;
    let uuid = parse_added_uuid(&added)
        .or_else(|| uuids().ok()?.into_iter().find(|uuid| !known.contains(uuid)))
        .ok_or("NetworkManager did not add the network")?;
    let connect = || {
        if !password.is_empty() {
            write_password(&uuid, password)?;
        }
        nmcli(&["--wait", CONNECT_TIMEOUT, "connection", "up", "uuid", &uuid])
    };
    let result = connect();
    if result.is_err() {
        // A network that never worked must not stay among the saved ones.
        let _ = nmcli(&["connection", "delete", "uuid", &uuid]);
        return result;
    }
    // Keep the working connection even if enabling autoconnect fails.
    let _ = nmcli(&[
        "connection",
        "modify",
        "uuid",
        &uuid,
        "connection.autoconnect",
        "yes",
    ]);
    result
}

/// Parses the UUID printed by `nmcli connection add`: `Connection 'name' (<uuid>) successfully added.`
fn parse_added_uuid(output: &str) -> Option<String> {
    let trimmed = output.trim();
    if trimmed.len() == 36 && is_uuid(trimmed) {
        return Some(trimmed.to_string());
    }
    let (_, after) = trimmed.rsplit_once('(')?;
    let (candidate, _) = after.split_once(')')?;
    (candidate.len() == 36 && is_uuid(candidate)).then(|| candidate.to_string())
}

/// What WPA accepts. Without control characters it cannot add orders to the editor either.
fn is_password(password: &str) -> bool {
    (8..=63).contains(&password.len()) && password.bytes().all(|byte| (b' '..=b'~').contains(&byte))
        || password.len() == 64 && password.bytes().all(|byte| byte.is_ascii_hexdigit())
}

/// Through the input of the editor: as an argument, any program could read it.
fn write_password(uuid: &str, password: &str) -> Result<(), String> {
    let mut child = command()
        .args(["connection", "edit", "uuid", uuid])
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|error| format!("nmcli: {error}"))?;
    let orders = format!("set 802-11-wireless-security.psk {password}\nsave persistent\nquit\n");
    let written = child
        .stdin
        .take()
        .ok_or("nmcli has no input")?
        .write_all(orders.as_bytes());
    let status = child.wait().map_err(|error| format!("nmcli: {error}"))?;
    if written.is_ok() && status.success() {
        Ok(())
    } else {
        Err("nmcli could not save the password".into())
    }
}

fn uuids() -> Result<Vec<String>, String> {
    let list = nmcli(&["-g", "UUID", "connection", "show"])?;
    Ok(list.lines().map(Into::into).collect())
}

/// The one in use: NetworkManager puts first the one with the default route.
fn connection() -> Result<Option<Connection>, String> {
    let active = nmcli(&[
        "-t",
        "-f",
        "TYPE,DEVICE,NAME",
        "connection",
        "show",
        "--active",
    ])?;
    let Some((kind, device, name)) = active.lines().find_map(|line| {
        let mut parts = line.splitn(3, ':');
        let found = (parts.next()?, parts.next()?, parts.next()?);
        [WIFI, WIRED].contains(&found.0).then_some(found)
    }) else {
        return Ok(None);
    };
    let fields = "IP4.ADDRESS,IP4.GATEWAY,IP4.DNS,CAPABILITIES.SPEED";
    let details = nmcli(&["-t", "-f", fields, "device", "show", device])?;
    let wifi = kind == WIFI;
    let link = if wifi {
        let list = nmcli(&[
            "-t",
            "-f",
            "ACTIVE,FREQ,RATE",
            "device",
            "wifi",
            "list",
            "ifname",
            device,
            "--rescan",
            "no",
        ])?;
        wifi_link(&list)
    } else {
        values(&details, "CAPABILITIES.SPEED").next()
    };
    Ok(Some(Connection {
        name: name.into(),
        wifi,
        address: values(&details, "IP4.ADDRESS")
            .next()
            .map(|address| address.split('/').next().unwrap_or_default().into()),
        gateway: values(&details, "IP4.GATEWAY").next(),
        dns: values(&details, "IP4.DNS").collect(),
        link,
    }))
}

/// Lines like `IP4.DNS[1]:1.1.1.1`.
fn values(details: &str, key: &str) -> impl Iterator<Item = String> {
    details
        .lines()
        .filter_map(move |line| {
            let (name, value) = line.split_once(':')?;
            (name.split('[').next() == Some(key) && !["", "--", "unknown"].contains(&value))
                .then(|| value.to_string())
        })
        .collect::<Vec<_>>()
        .into_iter()
}

/// `yes:5500 MHz:65 Mbit/s` as `5 GHz, 65 Mbit/s`.
fn wifi_link(list: &str) -> Option<String> {
    let active = list.lines().find_map(|line| line.strip_prefix("yes:"))?;
    let (frequency, rate) = active.split_once(':')?;
    let band = match frequency.split(' ').next()?.parse::<u32>().ok()? {
        ..3000 => "2.4",
        3000..5925 => "5",
        _ => "6",
    };
    Some(format!("{band} GHz, {rate}"))
}

fn saved(list: &str) -> Vec<SavedNetwork> {
    let mut saved: Vec<_> = list
        .lines()
        .filter_map(|line| {
            let mut parts = line.splitn(5, ':');
            let uuid = parts.next()?.to_string();
            (parts.next()? == WIFI).then_some(())?;
            Some(SavedNetwork {
                uuid,
                autoconnect: parts.next()? == "yes",
                active: parts.next()? == "yes",
                name: parts.next()?.into(),
            })
        })
        .collect();
    saved.sort_by_key(|network| (!network.active, network.name.to_lowercase()));
    saved
}

fn command() -> Command {
    let mut command = Command::new("nmcli");
    // In other languages "yes" is another word. Names keep their accents.
    command
        .env("LC_ALL", "C.UTF-8")
        .args(["--colors", "no", "--escape", "no"]);
    command
}

fn nmcli(arguments: &[&str]) -> Result<String, String> {
    let output = command()
        .args(arguments)
        .stdin(Stdio::null())
        .output()
        .map_err(|error| format!("nmcli: {error}"))?;
    if output.status.success() {
        Ok(String::from_utf8_lossy(&output.stdout).trim().to_string())
    } else {
        let message = String::from_utf8_lossy(&output.stderr);
        Err(format!("nmcli: {}", message.trim()))
    }
}

#[cfg(test)]
mod tests {
    use super::{is_password, is_uuid, parse_added_uuid, saved, values, wifi_link};

    #[test]
    fn validates_and_parses_uuids() {
        assert!(is_uuid("550e8400-e29b-41d4-a716-446655440000"));
        assert!(!is_uuid(""));
        assert!(!is_uuid("--help"));
        assert!(!is_uuid("bad uuid"));
        assert_eq!(
            parse_added_uuid(
                "Connection 'Home (5G)' (550e8400-e29b-41d4-a716-446655440000) successfully added."
            ),
            Some("550e8400-e29b-41d4-a716-446655440000".into())
        );
    }

    #[test]
    fn reads_nmcli() {
        let list = "1:802-11-wireless:no:no:zeta\n2:802-3-ethernet:yes:no:Wired\n\
                    3:802-11-wireless:yes:no:Alfa: 5G\n4:802-11-wireless:yes:yes:Home";
        let names: Vec<_> = saved(list)
            .into_iter()
            .map(|n| (n.name, n.autoconnect))
            .collect();
        let expected = [("Home", true), ("Alfa: 5G", true), ("zeta", false)];
        assert_eq!(names, expected.map(|(name, on)| (name.to_string(), on)));

        let details =
            "IP4.ADDRESS[1]:10.0.0.2/24\nIP4.GATEWAY:--\nIP4.DNS[1]:1.1.1.1\nIP4.DNS[2]:9.9.9.9";
        assert_eq!(
            values(details, "IP4.DNS").collect::<Vec<_>>(),
            ["1.1.1.1", "9.9.9.9"]
        );
        assert_eq!(values(details, "IP4.GATEWAY").next(), None);

        let wifi = "no:2412 MHz:130 Mbit/s\nyes:5500 MHz:65 Mbit/s";
        assert_eq!(wifi_link(wifi).unwrap(), "5 GHz, 65 Mbit/s");
    }

    #[test]
    fn a_password_cannot_carry_orders() {
        assert!(is_password("a b\"c\\d'e $x"));
        assert!(is_password(&"0f".repeat(32)));
        for bad in [
            "",
            "short",
            "12345678\nquit",
            "contraseñas",
            &"x".repeat(64),
        ] {
            assert!(!is_password(bad), "{bad:?}");
        }
    }
}
