//! `moderar`: orders for the server that is running. `avisador`: takes repeated failures to GitHub.

use std::{env, io::Result, thread, time::Duration};

use serde_json::{Value, json};

use crate::{remote::Remote, reports::numbers};

const USAGE: &str =
    "moderar listar|estado|resumen [reiniciar]|fallos|borrar N|vetar N|aviso [TEXTO]";

pub fn moderate(arguments: &[String]) -> std::result::Result<(), String> {
    let action = arguments.first().map_or("listar", String::as_str);
    let rest = arguments.get(1..).unwrap_or_default();
    let (mut number, mut text) = (Value::Null, Value::Null);
    match action {
        "borrar" | "vetar" => match rest {
            [only] if only.parse::<u64>().is_ok() => number = json!(only.parse::<u64>().ok()),
            _ => return Err(format!("uso: moderar {action} NÚMERO")),
        },
        // Without a text, it takes away the one there is.
        "aviso" => text = rest.join(" ").into(),
        "resumen" => text = json!(rest.first().filter(|word| *word == "reiniciar")),
        "listar" | "estado" | "fallos" => {}
        _ => return Err(format!("uso: {USAGE}")),
    }
    let answer = Remote::community()
        .admin(action, &number, &text)
        .map_err(|error| error.to_string())?;
    match action {
        "listar" => list(&answer),
        "resumen" => summary(&answer),
        "fallos" => failures(&answer),
        _ => println!("{answer:#}"),
    }
    Ok(())
}

fn rows(value: &Value) -> &[Value] {
    value.as_array().map_or(&[], Vec::as_slice)
}

fn text(value: &Value) -> &str {
    value.as_str().unwrap_or_default()
}

fn list(answer: &Value) {
    for message in rows(&answer["mensajes"]) {
        let file = message["archivo"]["nombre"].as_str();
        let file = file.map_or_else(String::new, |name| format!("[{name}] "));
        let reports = match message["denuncias"].as_i64() {
            None | Some(0) => String::new(),
            Some(times) => format!("  ({times} denuncias)"),
        };
        println!(
            "{:>6}  {}#{}: {file}{}{reports}",
            message["n"].to_string(),
            text(&message["apodo"]),
            text(&message["de"]).get(..4).unwrap_or_default(),
            text(&message["texto"]),
        );
    }
}

fn summary(answer: &Value) {
    let current = match text(&answer["version_actual"]) {
        "" => "-",
        version => version,
    };
    println!(
        "Versión actual {current}: {} equipos ({} en las últimas 24 h)",
        answer["equipos_version_actual"], answer["ultimas_24h"]
    );
    let mut versions: Vec<_> = answer["por_version"]
        .as_object()
        .into_iter()
        .flatten()
        .collect();
    versions.sort_by_key(|(version, _)| std::cmp::Reverse(numbers(version)));
    for (version, computers) in versions {
        println!("  {version:<10} {computers} equipos");
    }
    println!(
        "Equipos distintos: {} · modelos: {}",
        answer["equipos_total"], answer["modelos"]
    );
    println!(
        "Conectados ahora: {} · pico: {} {} · cuentas de chat: {}",
        answer["conectados"],
        answer["pico"],
        text(&answer["pico_cuando"]),
        answer["usuarios"]
    );
    println!(
        "Fallos: {} ({} con incidencia en GitHub)",
        answer["fallos"], answer["fallos_con_incidencia"]
    );
}

fn failures(answer: &Value) {
    for failure in rows(&answer["fallos"]) {
        let message: String = text(&failure["mensaje"]).chars().take(70).collect();
        println!(
            "{:>5}x {:>3} eq  {:<10} {:<7} {message}  {}",
            failure["veces"].to_string(),
            failure["equipos"].to_string(),
            text(&failure["origen"]),
            text(&failure["version"]),
            text(&failure["issue"]),
        );
    }
}

/// The only one with the GitHub token and a way out to the internet; the community stays closed.
pub fn notify() -> std::result::Result<(), String> {
    let variable = |name: &str, default: &str| env::var(name).unwrap_or_else(|_| default.into());
    let mut community = Remote::community();
    community.base = variable("COMUNIDAD", "http://comunidad:8787");
    let api = variable("GITHUB_API", "https://api.github.com");
    let repository = variable("GITHUB_REPO", "macorredor270/MacDots");
    let github = Remote {
        base: format!("{}/repos/{repository}", api.trim_end_matches('/')),
        token: variable("GITHUB_TOKEN", ""),
        headers: &[
            "Accept: application/vnd.github+json",
            "X-GitHub-Api-Version: 2022-11-28",
        ],
    };
    if community.token.is_empty() || github.token.is_empty() {
        return Err("faltan ADMIN_TOKEN o GITHUB_TOKEN: no hago nada".into());
    }
    let every = variable("CADA", "300").parse().unwrap_or(300);
    loop {
        if let Err(error) = round(&community, &github) {
            println!("ronda fallida: {error}");
        }
        thread::sleep(Duration::from_secs(every));
    }
}

fn round(community: &Remote, github: &Remote) -> Result<()> {
    let pending = community.admin("pendientes", &Value::Null, &Value::Null)?;
    for failure in rows(&pending["nuevos"]) {
        let issue = json!({ "title": failure["titulo"], "body": failure["cuerpo"] });
        let issue = github.post("/issues", &issue)?;
        community.admin("issue", &failure["firma"], &issue["html_url"])?;
        println!(
            "incidencia {} ({})",
            text(&issue["html_url"]),
            text(&failure["firma"])
        );
    }
    for failure in rows(&pending["comentar"]) {
        let url = text(&failure["issue"]).trim_end_matches('/');
        let number = url.rsplit('/').next().unwrap_or_default();
        let body = format!(
            "Visto {} veces en {} equipos (última versión: {}).",
            failure["veces"],
            failure["equipos"],
            text(&failure["version"])
        );
        github.post(
            &format!("/issues/{number}/comments"),
            &json!({ "body": body }),
        )?;
        community.admin("comentado", &failure["firma"], &failure["veces"])?;
    }
    Ok(())
}
