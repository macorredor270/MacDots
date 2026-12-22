use std::{
    io::{self, BufRead, Write},
    process,
    sync::mpsc,
    thread,
    time::Duration,
};

use macdots_proto::message::{Event, Request};

use crate::{
    admin, chat, desktop, diagnostics, equalizer, metrics::Sampler, monitors, network, performance,
    processes, reports, settings, startup, theme, updates, wallpapers, welcome,
};

const FIRST_SAMPLE: Duration = Duration::from_millis(250);
const SAMPLE_INTERVAL: Duration = Duration::from_secs(2);

/// Sends the metrics from another thread, and only when they change.
pub fn start_metrics() -> io::Result<()> {
    let mut sampler = Sampler::new()?;
    thread::spawn(move || {
        let mut last = None;
        let mut wait = FIRST_SAMPLE;
        loop {
            thread::sleep(wait);
            wait = SAMPLE_INTERVAL;
            let event = sampler.sample().unwrap_or_else(|error| Event::Error {
                message: format!("metrics: {error}"),
            });
            if last.as_ref() != Some(&event) {
                if let Err(error) = send(&event) {
                    eprintln!("macd: {error}");
                    process::exit(1);
                }
                last = Some(event);
            }
        }
    });
    Ok(())
}

pub fn answer_requests(input: impl BufRead) -> io::Result<()> {
    thread::scope(|scope| {
        let (writer, written) = mpsc::channel();
        scope.spawn(move || {
            for request in written {
                if let Err(error) = send(&answer(request)) {
                    eprintln!("macd: {error}");
                }
            }
        });
        for line in input.lines() {
            match serde_json::from_str(&line?) {
                // They wait for the network, a password or other programs: the rest cannot wait.
                Ok(
                    request @ (Request::SyncTimezone { .. }
                    | Request::JoinHiddenNetwork { .. }
                    | Request::SetSecurity { .. }
                    | Request::InstallPowerProfiles
                    | Request::StyleLogin
                    | Request::SetFace { .. }
                    | Request::GetDiagnostics
                    | Request::GetMachines
                    | Request::GetUpdates
                    | Request::StartUpdate
                    | Request::SendChatFile { .. }
                    | Request::PasteChat { .. }
                    | Request::DownloadChat { .. }
                    | Request::BlockChat { .. }
                    | Request::ReportChat { .. }
                    | Request::TypingChat { .. }
                    | Request::UnlockChat { .. }
                    | Request::ProtectChat { .. }),
                ) => {
                    scope.spawn(|| {
                        if let Err(error) = send(&answer(request)) {
                            eprintln!("macd: {error}");
                        }
                    });
                }
                // Two messages in a row must arrive in that order.
                Ok(request @ (Request::SendChat { .. } | Request::EditChat { .. })) => {
                    writer.send(request).map_err(io::Error::other)?;
                }
                Ok(request) => {
                    let wallpaper = matches!(
                        request,
                        Request::SetWallpaper { .. }
                            | Request::RandomWallpaper
                            | Request::RestoreWallpapers
                    );
                    send(&answer(request))?;
                    if wallpaper {
                        // One answer per request, and this one has had it.
                        scope.spawn(|| {
                            for result in [theme::greeting(), wallpapers::lock::refresh()] {
                                if let Err(error) = result {
                                    eprintln!("macd: {error}");
                                }
                            }
                        });
                    }
                }
                Err(error) => send(&Event::Error {
                    message: error.to_string(),
                })?,
            }
        }
        Ok(())
    })
}

pub fn send(event: &Event) -> io::Result<()> {
    let mut line = serde_json::to_vec(event)?;
    line.push(b'\n');
    let mut output = io::stdout().lock();
    output.write_all(&line)?;
    output.flush()
}

fn answer(request: Request) -> Event {
    match request {
        Request::Ping => Event::Pong {
            version: env!("CARGO_PKG_VERSION").into(),
        },
        Request::GetProcesses => processes::event(),
        Request::GetPerformance => performance::event(),
        Request::GetStartup => startup::event(),
        Request::SetStartup { id, enabled } => startup::set(&id, enabled),
        Request::SignalProcess { pid, signal } => processes::signal(pid, signal),
        Request::GetSettings => settings::event(),
        Request::SetSettings { settings } => settings::set(&settings),
        Request::ResetSettings { keys } => settings::reset(&keys),
        Request::SetLanguage { language } => settings::set_language(&language),
        Request::GetKeyboardLayouts => settings::keyboard::event(),
        Request::GetPalette => theme::event(),
        Request::GetWallpapers => wallpapers::event(),
        Request::SetWallpaper { path, screen } => wallpapers::set(&path, screen.as_deref()),
        Request::RandomWallpaper => wallpapers::random(),
        Request::GetLockPicture => wallpapers::lock::event(),
        Request::RestoreWallpapers => wallpapers::restore(),
        Request::SetWallpaperFit { fit } => wallpapers::set_fit(fit),
        Request::SetWallpaperSubfolders { on } => wallpapers::set_subfolders(on),
        Request::SetWallpaperFolders { folders } => wallpapers::set_folders(&folders),
        Request::GetMonitors => monitors::event(),
        Request::SetMonitor { name, mode, scale } => monitors::set(&name, &mode, scale),
        Request::SaveMonitor { name } => monitors::save(&name),
        Request::ResetMonitors => monitors::reset(),
        Request::GetNetworks => network::event(),
        Request::ForgetNetwork { uuid } => network::forget(&uuid),
        Request::SetNetworkAutoconnect { uuid, on } => network::set_autoconnect(&uuid, on),
        Request::JoinHiddenNetwork { name, password } => network::join_hidden(&name, &password),
        Request::GetTimezone => desktop::timezone::event(),
        Request::SyncTimezone { manual } => desktop::timezone::sync(manual),
        Request::GetBrightness => desktop::brightness::event(),
        Request::GetEqualizer => equalizer::event(),
        Request::SetEqualizer { on } => equalizer::set_enabled(on),
        Request::SetEqualizerProfile { profile } => equalizer::set_profile(profile),
        Request::SetEqualizerGains { gains, keep } => equalizer::set_gains(gains, keep),
        Request::SetFace { path, x, y, side } => settings::set_face(&path, x, y, side),
        Request::GetAdmin => admin::event(false),
        Request::SetSecurity { layer, on } => admin::set_security(layer, on),
        Request::InstallPowerProfiles => admin::install_power_profiles(),
        Request::StyleLogin => admin::style_login(),
        Request::GetDiagnostics => diagnostics::event(),
        Request::GetReports => reports::event(),
        Request::SetReports { on } => reports::set(on),
        Request::GetMachines => reports::machines(),
        Request::DimForSaving { on } => desktop::brightness::dim(on),
        Request::GetChat => chat::event(),
        Request::ViewChat { conversation } => chat::view(conversation),
        Request::SendChat { to, text } => chat::send(&to, &text),
        Request::EditChat { number, text } => chat::edit(number, &text),
        Request::SendChatFile { to, path } => chat::send_file(&to, &path),
        Request::PasteChat { to } => chat::paste(&to),
        Request::DownloadChat { number } => chat::download(number),
        Request::BlockChat { uid, on } => chat::block(&uid, on),
        Request::ReportChat { number } => chat::report(number),
        Request::TypingChat { to } => chat::typing(&to),
        Request::UnlockChat { password } => chat::unlock(&password),
        Request::ProtectChat { current, password } => chat::protect(&current, &password),
        Request::MuteChat {
            conversation,
            until,
        } => chat::mute(conversation, until),
        Request::GetUpdates => updates::event(),
        Request::StartUpdate => updates::run(),
        Request::GetWelcome => welcome::event(),
        Request::MarkWelcome { setup } => welcome::seen(setup),
        Request::GetSystem => welcome::system(),
    }
}
