//! The community: a channel, encrypted direct messages and files. Off, nothing is sent.

mod files;
mod http;
mod keys;
mod link;
mod markdown;
mod pictures;
mod state;
mod vault;

use std::{path::Path, thread};

use macdots_proto::{
    chat::{MAX_TEXT, Notice, Status},
    message::Event,
};
use serde_json::{Value, json};

pub use link::start;

use http::{Body, Refusal, notice};
use link::Order;
use state::{lock, push};

pub fn settings_changed() {
    link::order(Order::Settings);
}

/// The new picture of the user, also there.
pub fn face_changed() {
    if lock().status == Status::Connected {
        thread::spawn(pictures::upload_face);
    }
}

pub fn event() -> Event {
    lock().event()
}

pub fn view(conversation: Option<String>) -> Event {
    let mut state = lock();
    state.viewing = conversation;
    state.mark_read();
    state.event()
}

pub fn mute(conversation: String, until: Option<u64>) -> Event {
    let mut state = lock();
    state.mute(conversation, until);
    state.event()
}

pub fn send(to: &str, text: &str) -> Event {
    let send = || {
        connected()?;
        let body = if to.is_empty() {
            json!({ "texto": plain(text)? })
        } else {
            json!({ "para": to, "cifrado": sealed(to, text)? })
        };
        post("/mensajes", &Body::Json(&body))
    };
    done("send", send().map(|_| None))
}

pub fn edit(number: u64, text: &str) -> Event {
    let edit = || {
        connected()?;
        let to = lock()
            .find(number)
            .map(|message| message.to.clone())
            .ok_or_else(|| Some(notice("gone", &[])))?;
        let body = if to.is_empty() {
            json!({ "texto": plain(text)? })
        } else {
            json!({ "cifrado": sealed(&to, text)? })
        };
        ask("PUT", &format!("/mensajes/{number}"), &Body::Json(&body))
    };
    done("edit", edit().map(|_| None))
}

pub fn send_file(to: &str, path: &str) -> Event {
    let sent = connected().and_then(|()| files::send(to, Path::new(path)));
    done("file", sent.map(|()| None))
}

/// It goes wrong without a word when there was nothing to paste.
pub fn paste(to: &str) -> Event {
    let pasted = connected().and_then(|()| match files::paste(to)? {
        true => Ok(None),
        false => Err(None),
    });
    done("paste", pasted)
}

pub fn download(number: u64) -> Event {
    let path = files::download(number).map(|path| Some(path.display().to_string()));
    done("download", path)
}

pub fn block(uid: &str, on: bool) -> Event {
    let body = json!({ "uid": uid, "bloquear": on });
    let blocked = connected().and_then(|()| post("/bloqueos", &Body::Json(&body)));
    if let Ok(answer) = &blocked {
        let list = answer["bloqueados"].as_array().cloned().unwrap_or_default();
        lock().blocked = list.iter().filter_map(state::uid).collect();
        push();
        link::order(Order::Reconnect);
    }
    done("block", blocked.map(|_| None))
}

pub fn report(number: u64) -> Event {
    let body = json!({ "n": number });
    let reported = connected().and_then(|()| post("/denuncias", &Body::Json(&body)));
    done("report", reported.map(|_| None))
}

pub fn typing(to: &str) -> Event {
    let body = if to.is_empty() {
        json!({})
    } else {
        json!({ "para": to })
    };
    let told = connected().and_then(|()| post("/escribiendo", &Body::Json(&body)));
    // Nobody needs to know that this failed.
    done("typing", told.map(|_| None).map_err(|_| None))
}

pub fn unlock(password: &str) -> Event {
    done(
        "unlock",
        vault::unlock(password)
            .map_err(saving)
            .and_then(right)
            .map(opened),
    )
}

pub fn protect(current: &str, password: &str) -> Event {
    let protect = || {
        if vault::protected() {
            right(vault::is_password(current).map_err(saving)?)?;
            if vault::locked() {
                vault::unlock(current).map_err(saving)?;
            }
        }
        if password.is_empty() {
            return vault::unprotect().map_err(saving);
        }
        if password.chars().count() < vault::SHORTEST {
            return Err(Some(notice("short", &[&vault::SHORTEST.to_string()])));
        }
        vault::protect(password).map_err(saving)
    };
    done("protect", protect().map(opened))
}

fn right(password: bool) -> Answer<()> {
    if password {
        Ok(())
    } else {
        Err(Some(notice("password", &[])))
    }
}

fn saving(error: String) -> Option<Notice> {
    eprintln!("macd: chat: {error}");
    Some(notice("save", &[]))
}

fn opened((): ()) -> Option<String> {
    lock().reload();
    push();
    link::order(Order::Settings);
    None
}

type Answer<T> = Result<T, Option<Notice>>;

fn done(action: &str, result: Answer<Option<String>>) -> Event {
    let ok = result.is_ok();
    let (path, notice) = match result {
        Ok(path) => (path, None),
        Err(notice) => (None, notice),
    };
    Event::ChatDone {
        action: action.into(),
        ok,
        notice,
        path,
    }
}

fn connected() -> Answer<()> {
    if lock().status == Status::Connected {
        Ok(())
    } else {
        Err(Some(notice("offline", &[])))
    }
}

fn post(route: &str, body: &Body) -> Answer<Value> {
    ask("POST", route, body)
}

fn ask(method: &str, route: &str, body: &Body) -> Answer<Value> {
    http::call(method, route, body).map_err(|refusal| refused(&refusal))
}

fn refused(refusal: &Refusal) -> Option<Notice> {
    if refusal.is_new_account() {
        lock().wait(refusal.wait.max(1));
        push();
        return None;
    }
    Some(refusal.notice())
}

fn plain(text: &str) -> Answer<String> {
    let text: String = text.trim().chars().take(MAX_TEXT).collect();
    if text.is_empty() {
        return Err(None);
    }
    Ok(text)
}

fn sealed(to: &str, text: &str) -> Answer<String> {
    keys::seal(&plain(text)?, &recipients(to)?).ok_or_else(|| Some(notice("no_age", &[])))
}

/// The other person and the user, who also wants to read it later.
fn recipients(to: &str) -> Answer<Vec<String>> {
    let mine = keys::public().ok_or_else(|| Some(notice("no_age", &[])))?;
    let theirs = lock()
        .people
        .get(to)
        .map(|known| known.person.key.clone())
        .filter(|key| !key.is_empty())
        .ok_or_else(|| Some(notice("no_key", &[])))?;
    Ok(vec![theirs, mine])
}
