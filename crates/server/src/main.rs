//! Server of the community: people, chat, encrypted direct messages, files and reports.
//!
//! Variables, as in 1.x: `PUERTO` (8787), `DATOS` (folder), `ADMIN_TOKEN` (empty: nobody moderates),
//! `TRAS_CLOUDFLARE=1` (the address is in `CF-Connecting-IP`) and `CLIENTE_MINIMO`.

mod accounts;
mod commands;
mod community;
mod files;
mod journal;
mod limits;
mod messages;
mod moderation;
mod pictures;
mod refusal;
mod remote;
mod reports;
mod routes;
mod text;

use std::{
    env,
    error::Error,
    net::{Ipv4Addr, SocketAddr},
    path::PathBuf,
    process::ExitCode,
    sync::{Arc, Mutex},
};

use tokio::{
    net::TcpListener,
    runtime::Runtime,
    signal::unix::{SignalKind, signal},
    sync::Semaphore,
};

use community::Community;
use routes::App;

fn main() -> ExitCode {
    let arguments: Vec<String> = env::args().skip(1).collect();
    let done = match arguments.first().map(String::as_str) {
        None => Runtime::new()
            .map_err(Into::into)
            .and_then(|runtime| runtime.block_on(serve()))
            .map_err(|error| error.to_string()),
        Some("moderar") => commands::moderate(&arguments[1..]),
        Some("avisador") => commands::notify(),
        // For the container.
        Some("salud") => remote::Remote::community()
            .healthy()
            .map(drop)
            .map_err(|error| error.to_string()),
        Some(_) => Err("uso: macdots-server [moderar … | avisador | salud]".into()),
    };
    match done {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}

async fn serve() -> Result<(), Box<dyn Error>> {
    let variable = |name: &str, default: &str| env::var(name).unwrap_or_else(|_| default.into());
    let dir = PathBuf::from(variable("DATOS", "datos"));
    std::fs::create_dir_all(&dir)?;
    journal::open(&dir)?;
    let community = Community::open(&dir, &variable("CLIENTE_MINIMO", "1.0"))
        .map_err(|refusal| refusal.reason)?;
    let app = App {
        community: Arc::new(Mutex::new(community)),
        admin: variable("ADMIN_TOKEN", "").into(),
        behind_cloudflare: variable("TRAS_CLOUDFLARE", "0") == "1",
        pictures: Arc::new(Semaphore::new(1)),
    };
    let port = variable("PUERTO", "8787").parse()?;
    let listener = TcpListener::bind((Ipv4Addr::UNSPECIFIED, port)).await?;
    note!(
        "arranque",
        "puerto": listener.local_addr()?.port(),
        "cloudflare": app.behind_cloudflare,
        "moderacion": !app.admin.is_empty(),
        "version": env!("CARGO_PKG_VERSION"),
    );
    tokio::spawn(routes::tidy(app.clone()));
    let mut stop = signal(SignalKind::terminate())?;
    let mut interrupt = signal(SignalKind::interrupt())?;
    let router = routes::router(app.clone());
    axum::serve(
        listener,
        router.into_make_service_with_connect_info::<SocketAddr>(),
    )
    .with_graceful_shutdown(async move {
        tokio::select! {
            _ = stop.recv() => {}
            _ = interrupt.recv() => {}
        }
        let mut community = app.lock();
        note!("parada", "conectados": community.flows.len());
        community.hang_up(None);
    })
    .await?;
    Ok(())
}
