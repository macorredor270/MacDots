//! Avatars and small versions of the pictures, one by one and kept in the cache.

use std::{
    collections::HashSet,
    fs,
    path::{Path, PathBuf},
    sync::mpsc::Receiver,
};

use macdots_proto::{message::Event, paths};

use super::{
    http::{self, Body},
    keys,
    state::{self, push, push_event},
};
use crate::settings;

const MAX_PICTURE: u64 = 1024 * 1024;
/// The server refuses more.
const MAX_AVATAR: u64 = 2 * 1024 * 1024;

pub struct Picture {
    route: String,
    file: PathBuf,
    of: Owner,
}

enum Owner {
    Person(String),
    Message(u64),
}

pub fn run(wanted: &Receiver<Picture>) {
    let mut failed = HashSet::new();
    for picture in wanted {
        if failed.contains(&picture.file) {
            continue;
        }
        if !picture.file.exists() {
            let temporary = picture.file.with_extension("parcial");
            let done = http::download(&picture.route, &temporary, MAX_PICTURE).is_ok()
                && fs::rename(&temporary, &picture.file).is_ok();
            if !done {
                // There may be nothing to remove.
                let _ = fs::remove_file(&temporary);
                failed.insert(picture.file);
                continue;
            }
        }
        match picture.of {
            Owner::Person(uid) => {
                if show_avatar(&uid, &picture.file) {
                    push();
                }
            }
            Owner::Message(number) => show_thumbnail(number, &picture.file),
        }
    }
}

/// What is missing. What is in the cache is put at once.
pub fn missing() -> Vec<Picture> {
    let Ok(cache) = keys::cache() else {
        return Vec::new();
    };
    let people: Vec<(String, u64)> = state::lock()
        .people
        .values()
        .filter(|known| known.picture > 0 && known.person.avatar.is_empty())
        .map(|known| (known.person.uid.clone(), known.picture))
        .collect();
    let mut missing = Vec::new();
    for (uid, version) in people {
        let file = cache.join(format!("av-{uid}-{version}.png"));
        if file.exists() {
            show_avatar(&uid, &file);
        } else {
            missing.push(Picture {
                route: format!("/avatar/{uid}"),
                file,
                of: Owner::Person(uid),
            });
        }
    }
    let mut state = state::lock();
    for (number, id) in state::thumbnails(&state.messages) {
        let file = cache.join(format!("mini-{id}.png"));
        if file.exists() {
            state.set_thumbnail(number, &file);
        } else {
            missing.push(Picture {
                route: format!("/miniaturas/{id}"),
                file,
                of: Owner::Message(number),
            });
        }
    }
    missing
}

fn show_avatar(uid: &str, file: &Path) -> bool {
    let mut state = state::lock();
    let mine = state.me.as_deref() == Some(uid);
    let Some(known) = state.people.get_mut(uid) else {
        return false;
    };
    known.person.avatar = file.display().to_string();
    drop(state);
    if mine && let Some(face) = face().filter(|face| !face.exists()) {
        // Only the chat had it.
        match fs::copy(file, &face) {
            Ok(_) => push_event(&settings::event()),
            Err(error) => eprintln!("macd: {}: {error}", face.display()),
        }
    }
    true
}

fn show_thumbnail(number: u64, file: &Path) {
    let mut state = state::lock();
    if let Some(message) = state.set_thumbnail(number, file) {
        drop(state);
        push_event(&Event::ChatMessage {
            message,
            new: false,
        });
    }
}

/// The same picture in the chat, the lock screen and the login.
pub fn face() -> Option<PathBuf> {
    Some(paths::home()?.join(".face"))
}

pub fn upload_face() {
    let Some(face) = face() else {
        return;
    };
    if fs::metadata(&face).is_ok_and(|face| face.len() > MAX_AVATAR) {
        eprintln!("macd: chat: {} is too large", face.display());
        return;
    }
    match http::call("PUT", "/avatar", &Body::File(&face, None)) {
        Ok(answer) => super::link::known(&[answer["yo"].clone()]),
        Err(refusal) => eprintln!("macd: chat: avatar: {} {}", refusal.code, refusal.reason),
    }
}
