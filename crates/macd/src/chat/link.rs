//! The connection that stays open while the community is on, and what arrives through it.

use std::{
    io::{BufRead, BufReader},
    process::{Child, Command, Stdio},
    sync::{
        OnceLock,
        mpsc::{self, Receiver, RecvTimeoutError, Sender},
    },
    thread,
    time::{Duration, Instant},
};

use macdots_proto::{
    chat::{Announcement, Level, Person, Status},
    message::Event,
    server,
};
use serde_json::{Value, json};

use rustix::process::{DumpableBehavior, set_dumpable_behavior};

use super::{
    done,
    http::{self, Body, Refusal},
    keys,
    pictures::{self, Picture},
    refused,
    state::{self, clean, lock, push, push_event, uid},
    vault,
};
use crate::settings;

/// The desktop goes first.
const START: Duration = Duration::from_secs(5);
/// The server beats every 10 s: after this the connection is dead.
const SILENCE: Duration = Duration::from_secs(35);
const RETRIES: [u64; 5] = [2, 5, 10, 30, 60];
const NOTICE_START: Duration = Duration::from_secs(20);
const NOTICE_EVERY: Duration = Duration::from_secs(3600);
/// Off: only an order wakes it up.
const FAR: Duration = Duration::from_secs(86400);
const MAX_ANNOUNCEMENT: usize = 300;
/// It can be changed even with the server down.
const STATUS_FILE: &str =
    "https://raw.githubusercontent.com/macorredor270/MacDots/main/estado.json";

pub enum Order {
    /// On or off, nick or phrase.
    Settings,
    /// Other people blocked: the server sends another list.
    Reconnect,
    Line(u32, String),
    End(u32),
}

static ORDERS: OnceLock<Sender<Order>> = OnceLock::new();
static PICTURES: OnceLock<Sender<Picture>> = OnceLock::new();

pub fn start() {
    // The other programs of the user cannot read the keys in its memory.
    if let Err(error) = set_dumpable_behavior(DumpableBehavior::NotDumpable) {
        eprintln!("macd: prctl: {error}");
    }
    let (sender, orders) = mpsc::channel();
    let (pictures, wanted) = mpsc::channel();
    if ORDERS.set(sender).is_err() || PICTURES.set(pictures).is_err() {
        return;
    }
    thread::spawn(move || pictures::run(&wanted));
    thread::spawn(move || run(&orders));
}

/// Without a connection to look after (the lock screen) there is nobody to tell.
pub fn order(order: Order) {
    if let Some(orders) = ORDERS.get() {
        // The other end lives as long as the program.
        let _ = orders.send(order);
    }
}

/// People that the server has just described.
pub fn known(people: &[Value]) {
    lock().remember(people);
    want_pictures();
    push();
}

fn want_pictures() {
    if let Some(pictures) = PICTURES.get() {
        for picture in pictures::missing() {
            let _ = pictures.send(picture);
        }
    }
}

#[derive(Default)]
struct Link {
    child: Option<Child>,
    generation: u32,
    /// Name of the event whose data comes next.
    event: String,
    code: u32,
    retry: usize,
    server_notice: bool,
}

fn run(orders: &Receiver<Order>) {
    let wanted = || {
        let on = settings::load().is_ok_and(|settings| settings.community);
        let locked = on && vault::locked();
        let status = lock().status;
        if locked {
            set_status(Status::Locked);
        } else if status == Status::Locked {
            set_status(Status::Off);
        }
        on && !locked
    };
    let mut link = Link::default();
    let mut on = wanted();
    let mut connect = Some(Instant::now() + START);
    let mut notice = Instant::now() + NOTICE_START;
    let mut heard = Instant::now();
    loop {
        let now = Instant::now();
        if on && connect.is_some_and(|at| at <= now) {
            connect = None;
            heard = now;
            link.open();
        }
        if on && notice <= now {
            notice = now + NOTICE_EVERY;
            link.read_status_file();
            push();
        }
        let next = if on {
            let silence = link.child.is_some().then(|| heard + SILENCE);
            [connect, silence, Some(notice)]
                .into_iter()
                .flatten()
                .min()
                .unwrap_or(notice)
        } else {
            now + FAR
        };
        match orders.recv_timeout(next.saturating_duration_since(Instant::now())) {
            Ok(Order::Settings) => {
                if on == wanted() {
                    sync_profile();
                    continue;
                }
                on = !on;
                link.retry = 0;
                if on {
                    connect = Some(Instant::now());
                } else {
                    link.close();
                    lock().clear();
                    push();
                }
            }
            Ok(Order::Reconnect) if on => {
                link.close();
                connect = Some(Instant::now());
            }
            Ok(Order::Line(generation, line)) if generation == link.generation => {
                heard = Instant::now();
                link.line(&line);
            }
            Ok(Order::End(generation)) if generation == link.generation => {
                connect = link.ended().map(|wait| Instant::now() + wait);
            }
            // Of a connection that is no longer.
            Ok(_) => {}
            Err(RecvTimeoutError::Timeout) => {
                if link.child.is_some() && heard.elapsed() >= SILENCE {
                    heard = Instant::now();
                    link.kill();
                }
            }
            Err(RecvTimeoutError::Disconnected) => return,
        }
    }
}

impl Link {
    fn open(&mut self) {
        self.close();
        if server::url().is_none() {
            set_status(Status::NoServer);
            return;
        }
        {
            let mut state = lock();
            state.encryption = keys::has_age();
            // While it tries again, what it said before stays: it would flicker.
            if !matches!(
                state.status,
                Status::Connected | Status::Down | Status::Offline
            ) {
                state.status = Status::Connecting;
            }
        }
        push();
        let generation = self.generation;
        self.code = 0;
        let Some(mut child) = http::listen() else {
            order(Order::End(generation));
            return;
        };
        let output = child.stdout.take();
        self.child = Some(child);
        thread::spawn(move || {
            let lines = output.map(|output| BufReader::new(output).split(b'\n'));
            for line in lines.into_iter().flatten().map_while(Result::ok) {
                let line = String::from_utf8_lossy(&line).into_owned();
                order(Order::Line(generation, line));
            }
            order(Order::End(generation));
        });
    }

    /// Whatever is still on its way is of another generation.
    fn close(&mut self) {
        self.generation = self.generation.wrapping_add(1);
        self.kill();
        self.reap();
    }

    fn kill(&mut self) {
        if let Some(child) = &mut self.child
            && let Err(error) = child.kill()
        {
            eprintln!("macd: chat: curl: {error}");
        }
    }

    fn reap(&mut self) {
        if let Some(mut child) = self.child.take()
            && let Err(error) = child.wait()
        {
            eprintln!("macd: chat: curl: {error}");
        }
    }

    fn line(&mut self, line: &str) {
        let line = line.trim_end_matches('\r');
        if let Some(event) = line.strip_prefix("event: ") {
            self.event = event.into();
        } else if let Some(data) = line.strip_prefix("data: ") {
            self.retry = 0;
            if let Ok(data) = serde_json::from_str(data) {
                self.handle(&data);
            }
        } else if let Some(code) = line.strip_prefix("HTTP ") {
            self.code = code.trim().parse().unwrap_or(0);
        }
    }

    /// Says how long to wait before trying again.
    fn ended(&mut self) -> Option<Duration> {
        self.reap();
        match self.code {
            401 => match register() {
                Ok(()) => return Some(Duration::from_secs(1)),
                Err(refusal) => push_event(&done("connect", Err(refused(&refusal)))),
            },
            403 => {
                set_status(Status::Banned);
                return None;
            }
            _ => {}
        }
        let was_up = lock().status == Status::Connected;
        self.retry = (self.retry + 1).min(RETRIES.len());
        if was_up && self.retry == 1 {
            // A single cut is fixed without a word.
            return Some(Duration::from_secs(1));
        }
        // If the others answer, it is not the connection of the user.
        let gateway = [502, 503, 504, 520, 521, 522, 523, 530].contains(&self.code);
        let internet = self.read_status_file();
        let mut state = lock();
        state.online.clear();
        state.status = if internet || gateway {
            Status::Down
        } else {
            Status::Offline
        };
        drop(state);
        push();
        Some(Duration::from_secs(RETRIES[self.retry - 1]))
    }

    /// Says whether there is internet: any answer proves it.
    fn read_status_file(&self) -> bool {
        let output = Command::new("curl")
            .args([
                "-sS",
                "--max-time",
                "8",
                "-w",
                "\n%{http_code}",
                STATUS_FILE,
            ])
            .stdin(Stdio::null())
            .stderr(Stdio::null())
            .output();
        let text = output.map_or_else(
            |_| String::new(),
            |output| String::from_utf8_lossy(&output.stdout).into_owned(),
        );
        let (body, code) = text.rsplit_once('\n').unwrap_or_default();
        if code == "000" || code.is_empty() {
            return false;
        }
        let file: Value = serde_json::from_str(body).unwrap_or_default();
        if !self.server_notice {
            let level = match file["nivel"].as_str() {
                Some("aviso") => Level::Warning,
                Some("caida") => Level::Down,
                _ => Level::Info,
            };
            lock().announcement = announcement(&file["aviso"], level);
        }
        true
    }

    fn handle(&mut self, data: &Value) {
        let list = |value: &Value| value.as_array().cloned().unwrap_or_default();
        match self.event.as_str() {
            "hola" => {
                self.hello(data);
                return;
            }
            "aviso" => {
                self.announce(&data["aviso"]);
                if !self.server_notice {
                    self.read_status_file();
                }
            }
            "mensaje" | "editado" => {
                let author = data.get("autor").cloned();
                message(author, &data["mensaje"], self.event == "mensaje");
                return;
            }
            "borrado" => {
                let numbers: Vec<u64> = list(&data["n"]).iter().filter_map(Value::as_u64).collect();
                lock()
                    .messages
                    .retain(|message| !numbers.contains(&message.number));
                push_event(&Event::ChatRemoved { numbers });
            }
            "escribiendo" => {
                let me = lock().me.clone();
                if let Some(uid) = uid(&data["uid"]).filter(|uid| me.as_ref() != Some(uid)) {
                    let to = state::uid(&data["para"]).unwrap_or_default();
                    push_event(&Event::ChatTyping { uid, to });
                }
                return;
            }
            "conectados" => {
                let people = list(&data["usuarios"]);
                let mut state = lock();
                state.remember(&people);
                state.online = people.iter().filter_map(|p| uid(&p["uid"])).collect();
            }
            "perfil" => lock().remember(&[data["usuario"].clone()]),
            _ => return,
        }
        want_pictures();
        push();
    }

    fn announce(&mut self, text: &Value) {
        let text = announcement(text, Level::Warning);
        let had = std::mem::replace(&mut self.server_notice, text.is_some());
        let mut state = lock();
        let over = state
            .announcement
            .as_ref()
            .is_some_and(|old| old.level == Level::Down);
        // The one of GitHub stays, unless it says that this is down.
        if text.is_some() || had || over {
            state.announcement = text;
        }
    }

    fn hello(&mut self, data: &Value) {
        self.announce(&data["aviso"]);
        let list = |name: &str| data[name].as_array().cloned().unwrap_or_default();
        let old = std::mem::take(&mut lock().messages);
        let messages: Vec<_> = list("mensajes")
            .iter()
            .filter_map(|value| {
                let same = old.iter().find(|old| {
                    Some(old.number) == value["n"].as_u64()
                        && Some(old.edited) == value["editado"].as_u64()
                });
                // Decrypting costs a program each time.
                same.cloned().or_else(|| state::message(value, keys::open))
            })
            .collect();
        let me = data["yo"].clone();
        let mut state = lock();
        state.status = Status::Connected;
        state.me = uid(&me["uid"]);
        state.remember(&list("usuarios"));
        state.remember(std::slice::from_ref(&me));
        state.online = list("conectados").iter().filter_map(uid).collect();
        state.blocked = list("bloqueados").iter().filter_map(uid).collect();
        state.messages = messages;
        state.outdated = data["cliente_minimo"]
            .as_str()
            .is_some_and(|least| older(env!("CARGO_PKG_VERSION"), least));
        state.wait(data["espera"].as_u64().unwrap_or(0));
        state.mark_read();
        drop(state);
        want_pictures();
        let messages = lock().messages.clone();
        push_event(&Event::ChatMessages { messages });
        push();
        sync_profile();
        if me["avatar"].as_u64() == Some(0) && pictures::face().is_some_and(|face| face.exists()) {
            thread::spawn(pictures::upload_face);
        }
    }
}

fn message(author: Option<Value>, value: &Value, new: bool) {
    let Some(message) = state::message(value, keys::open) else {
        return;
    };
    let number = message.number;
    let mut state = lock();
    // An edition of something that is no longer here.
    if !new && state.find(number).is_none() {
        return;
    }
    if let Some(author) = author {
        state.remember(&[author]);
    }
    let new = state.insert(message);
    state.mark_read();
    drop(state);
    want_pictures();
    let message = lock().find(number).cloned();
    if let Some(message) = message {
        push_event(&Event::ChatMessage { message, new });
    }
    push();
}

fn announcement(text: &Value, level: Level) -> Option<Announcement> {
    let text = clean(text, MAX_ANNOUNCEMENT).trim().to_string();
    (!text.is_empty()).then_some(Announcement { text, level })
}

fn set_status(status: Status) {
    lock().status = status;
    push();
}

fn register() -> Result<(), Refusal> {
    let challenge = http::call("GET", "/reto", &Body::Empty)?;
    let text = challenge["reto"].as_str().unwrap_or_default();
    let bits = challenge["bits"].as_u64().unwrap_or(0);
    let solution = u32::try_from(bits)
        .ok()
        .and_then(|bits| keys::solve(text, bits))
        .ok_or_else(Refusal::default)?;
    let settings = settings::load().unwrap_or_default();
    let body = json!({
        "reto": text,
        "solucion": solution,
        "apodo": settings.nick,
        "frase": settings.frase,
        "publica": keys::public().unwrap_or_default(),
    });
    http::call("POST", "/registro", &Body::Json(&body)).map(drop)
}

/// The server has what Settings says.
fn sync_profile() {
    let changes = {
        let state = lock();
        if state.status != Status::Connected {
            return;
        }
        let Some(known) = state.me.as_ref().and_then(|me| state.people.get(me)) else {
            return;
        };
        let settings = settings::load().unwrap_or_default();
        changes(
            &known.person,
            (settings.nick.trim(), settings.frase.trim()),
            keys::public().as_deref(),
        )
    };
    if changes.as_object().is_none_or(serde_json::Map::is_empty) {
        return;
    }
    match http::call("PUT", "/perfil", &Body::Json(&changes)) {
        Ok(answer) => known(&[answer["yo"].clone()]),
        Err(refusal) => push_event(&done("profile", Err(refused(&refusal)))),
    }
}

fn changes(server: &Person, here: (&str, &str), key: Option<&str>) -> Value {
    let nick = if here.0.is_empty() { "anon" } else { here.0 };
    let mut changes = json!({});
    if server.nick != nick {
        changes["apodo"] = nick.into();
    }
    if server.phrase != here.1 {
        changes["frase"] = here.1.into();
    }
    if let Some(key) = key.filter(|key| server.key != *key) {
        changes["publica"] = key.into();
    }
    changes
}

/// `1.2` < `1.10`: numbers, not text.
fn older(version: &str, least: &str) -> bool {
    let numbers = |text: &str| -> Vec<u32> {
        text.trim_start_matches('v')
            .split(['.', '-'])
            .map(|part| part.parse().unwrap_or(0))
            .collect()
    };
    let (mut version, mut least) = (numbers(version), numbers(least));
    let length = version.len().max(least.len());
    version.resize(length, 0);
    least.resize(length, 0);
    version < least
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::{Person, changes, older};

    #[test]
    fn compares_versions() {
        assert!(older("1.2", "1.10") && older("2.0.0-dev", "2.1"));
        assert!(!older("2.0.0-dev", "1.0") && !older("v2.0", "2"));
    }

    #[test]
    fn sends_only_what_changed() {
        let server = Person {
            uid: String::new(),
            nick: "Ana".into(),
            phrase: String::new(),
            key: "age1".into(),
            avatar: String::new(),
        };
        assert_eq!(changes(&server, ("Ana", ""), Some("age1")), json!({}));
        assert_eq!(
            changes(&server, ("", "hola"), None),
            json!({ "apodo": "anon", "frase": "hola" })
        );
    }
}
