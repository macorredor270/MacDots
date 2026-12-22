//! What is known of the chat at each moment.

use std::{
    cmp::Reverse,
    collections::{BTreeMap, HashMap},
    path::{Path, PathBuf},
    sync::{LazyLock, Mutex, MutexGuard, PoisonError},
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

use macdots_proto::{
    chat::{Announcement, Attachment, Chat, MAX_TEXT, Message, Person, Status},
    message::Event,
};
use serde::{Serialize, de::DeserializeOwned};
use serde_json::Value;

use super::{markdown, vault};
use crate::bus;

const MAX_MESSAGES: usize = 400;

#[derive(Default)]
pub struct State {
    pub status: Status,
    pub me: Option<String>,
    pub people: BTreeMap<String, Known>,
    pub online: Vec<String>,
    pub blocked: Vec<String>,
    pub messages: Vec<Message>,
    pub announcement: Option<Announcement>,
    pub outdated: bool,
    pub encryption: bool,
    /// Until when a new account waits.
    pub waiting: Option<Instant>,
    pub viewing: Option<String>,
    /// The last one read of each conversation.
    read: BTreeMap<String, u64>,
    mutes: BTreeMap<String, u64>,
    /// Where each file was downloaded.
    pub saved: HashMap<String, PathBuf>,
}

pub struct Known {
    pub person: Person,
    /// Version of the picture; 0 is none.
    pub picture: u64,
}

pub fn lock() -> MutexGuard<'static, State> {
    static STATE: LazyLock<Mutex<State>> = LazyLock::new(|| {
        Mutex::new(State {
            read: load("leido.json"),
            mutes: load("silencio.json"),
            ..State::default()
        })
    });
    STATE.lock().unwrap_or_else(PoisonError::into_inner)
}

/// The shell learns everything but the messages.
pub fn push() {
    let event = lock().event();
    push_event(&event);
}

pub fn push_event(event: &Event) {
    if let Err(error) = bus::send(event) {
        eprintln!("macd: {error}");
    }
}

fn load<T: DeserializeOwned + Default>(name: &str) -> T {
    vault::read(name)
        .ok()
        .flatten()
        .and_then(|text| serde_json::from_str(&text).ok())
        .unwrap_or_default()
}

fn save(name: &str, value: &impl Serialize) {
    // What it holds then is not what there was.
    if vault::locked() {
        return;
    }
    let saved = serde_json::to_string(value)
        .map_err(|error| error.to_string())
        .and_then(|text| vault::write(name, &text));
    if let Err(error) = saved {
        eprintln!("macd: chat: {error}");
    }
}

impl State {
    pub fn event(&self) -> Event {
        Event::Chat(Chat {
            status: self.status,
            me: self.me.clone(),
            people: self
                .people
                .values()
                .map(|known| known.person.clone())
                .collect(),
            online: self.online.clone(),
            blocked: self.blocked.clone(),
            announcement: self.announcement.clone(),
            outdated: self.outdated,
            wait: self.waiting.map_or(0, |end| {
                end.saturating_duration_since(Instant::now())
                    .as_secs_f64()
                    .ceil() as u64
            }),
            unread: self.unread(),
            mutes: self.mutes.clone(),
            encryption: self.encryption,
            protected: vault::protected(),
        })
    }

    pub fn wait(&mut self, seconds: u64) {
        self.waiting = (seconds > 0).then(|| Instant::now() + Duration::from_secs(seconds));
    }

    /// Now that it can be read.
    pub fn reload(&mut self) {
        self.read = load("leido.json");
        self.mutes = load("silencio.json");
    }

    /// Without the account, nothing of it stays.
    pub fn clear(&mut self) {
        self.status = Status::Off;
        self.me = None;
        self.online.clear();
        self.messages.clear();
    }

    fn unread(&self) -> BTreeMap<String, u32> {
        let mut unread = BTreeMap::new();
        let Some(me) = &self.me else {
            return unread;
        };
        for message in self.messages.iter().filter(|message| message.from != *me) {
            let conversation = conversation(message, me);
            let read = self.read.get(conversation).copied().unwrap_or(0);
            if self.viewing.as_deref() != Some(conversation) && message.number > read {
                *unread.entry(conversation.to_string()).or_insert(0) += 1;
            }
        }
        unread
    }

    /// What is on screen has been read.
    pub fn mark_read(&mut self) {
        let (Some(viewing), Some(me)) = (&self.viewing, &self.me) else {
            return;
        };
        let last = self
            .messages
            .iter()
            .filter(|message| conversation(message, me) == viewing)
            .map(|message| message.number)
            .max();
        if let Some(last) = last
            && self.read.get(viewing) != Some(&last)
        {
            self.read.insert(viewing.clone(), last);
            save("leido.json", &self.read);
        }
    }

    pub fn mute(&mut self, conversation: String, until: Option<u64>) {
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |time| time.as_secs());
        self.mutes.retain(|_, until| *until == 0 || *until > now);
        match until {
            Some(until) => self.mutes.insert(conversation, until),
            None => self.mutes.remove(&conversation),
        };
        save("silencio.json", &self.mutes);
    }

    pub fn find(&self, number: u64) -> Option<&Message> {
        self.messages
            .iter()
            .find(|message| message.number == number)
    }

    pub fn set_thumbnail(&mut self, number: u64, file: &Path) -> Option<Message> {
        let message = self
            .messages
            .iter_mut()
            .find(|message| message.number == number)?;
        message.file.as_mut()?.thumbnail = file.display().to_string();
        Some(message.clone())
    }

    /// Puts it where it goes; says whether it is a new one.
    pub fn insert(&mut self, message: Message) -> bool {
        match self
            .messages
            .iter_mut()
            .find(|other| other.number == message.number)
        {
            Some(old) => {
                *old = message;
                false
            }
            None => {
                self.messages.push(message);
                let extra = self.messages.len().saturating_sub(MAX_MESSAGES);
                self.messages.drain(..extra);
                true
            }
        }
    }

    /// Whoever the server talks about.
    pub fn remember(&mut self, list: &[Value]) {
        for value in list {
            let Some(uid) = uid(&value["uid"]) else {
                continue;
            };
            let picture = value["avatar"].as_u64().unwrap_or(0);
            let avatar = self
                .people
                .get(&uid)
                .filter(|known| known.picture == picture)
                .map(|known| known.person.avatar.clone())
                .unwrap_or_default();
            let nick = clean(&value["apodo"], 16);
            let key = value["publica"].as_str().filter(|key| {
                key.len() == 62
                    && key.starts_with("age1")
                    && key
                        .bytes()
                        .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit())
            });
            let person = Person {
                nick: if nick.is_empty() { "anon".into() } else { nick },
                phrase: clean(&value["frase"], 80),
                key: key.unwrap_or_default().into(),
                avatar,
                uid: uid.clone(),
            };
            self.people.insert(uid, Known { person, picture });
        }
    }
}

/// Reads one of the server; `open` decrypts.
pub fn message(value: &Value, open: impl Fn(&str) -> Option<String>) -> Option<Message> {
    let from = uid(&value["de"])?;
    let to = uid(&value["para"]).unwrap_or_default();
    let mut text = clean(&value["texto"], MAX_TEXT);
    let mut file = attachment(&value["archivo"]);
    let mut unreadable = false;
    let sealed = value["cifrado"]
        .as_str()
        .filter(|sealed| !sealed.is_empty());
    if let Some(sealed) = sealed.filter(|_| !to.is_empty()) {
        match (open(sealed), &mut file) {
            // Of a file, the name is what is encrypted.
            (Some(name), Some(file)) => file.rename(&clean(&name.into(), 120)),
            (Some(plain), None) => text = clean(&plain.into(), MAX_TEXT),
            (None, _) => unreadable = true,
        }
    }
    let blocks = if file.is_some() || unreadable {
        Vec::new()
    } else {
        markdown::blocks(&text)
    };
    Some(Message {
        blocks,
        number: value["n"].as_u64()?,
        time: value["t"].as_u64().unwrap_or(0),
        from,
        to,
        text,
        unreadable,
        file,
        edited: value["editado"].as_u64().unwrap_or(0),
    })
}

fn attachment(value: &Value) -> Option<Attachment> {
    let id = value["id"].as_str().filter(|id| hexadecimal(id, 32))?;
    let mut file = Attachment {
        id: id.into(),
        name: String::new(),
        size: value["bytes"].as_u64().unwrap_or(0),
        image: value["imagen"].as_bool().unwrap_or(false),
        program: false,
        thumbnail: String::new(),
    };
    file.rename(&clean(&value["nombre"], 120));
    Some(file)
}

trait Rename {
    fn rename(&mut self, name: &str);
}

impl Rename for Attachment {
    fn rename(&mut self, name: &str) {
        self.name = if name.is_empty() { "archivo" } else { name }.into();
        self.program = super::files::is_program(&self.name);
    }
}

pub fn conversation<'a>(message: &'a Message, me: &str) -> &'a str {
    if message.to.is_empty() {
        ""
    } else if message.from == me {
        &message.to
    } else {
        &message.from
    }
}

pub fn uid(value: &Value) -> Option<String> {
    value
        .as_str()
        .filter(|uid| hexadecimal(uid, 16))
        .map(Into::into)
}

fn hexadecimal(text: &str, length: usize) -> bool {
    text.len() == length
        && text
            .bytes()
            .all(|c| c.is_ascii_digit() || (b'a'..=b'f').contains(&c))
}

/// Of someone else: without what hides characters or changes the direction of the text.
pub fn clean(value: &Value, most: usize) -> String {
    let hides = |c: char| {
        (c.is_control() && c != '\n' && c != '\t')
            || matches!(c, '\u{200b}' | '\u{200e}' | '\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}' | '\u{feff}')
    };
    value
        .as_str()
        .unwrap_or_default()
        .chars()
        .filter(|c| !hides(*c))
        .take(most)
        .collect()
}

/// Pictures in the order they are wanted: the last messages first.
pub fn thumbnails(messages: &[Message]) -> Vec<(u64, String)> {
    let mut wanted: Vec<_> = messages
        .iter()
        .filter(|message| message.to.is_empty())
        .filter_map(|message| {
            let file = message.file.as_ref()?;
            (file.image && file.thumbnail.is_empty()).then(|| (message.number, file.id.clone()))
        })
        .collect();
    wanted.sort_by_key(|(number, _)| Reverse(*number));
    wanted
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    const ANA: &str = "00000000000000aa";
    const BEA: &str = "00000000000000bb";

    #[test]
    fn reads_public_and_direct_messages() {
        let open = |sealed: &str| (sealed == "ok").then(|| "hola".to_string());
        let public = message(
            &json!({ "n": 1, "t": 2, "de": ANA, "para": null, "texto": "a\u{202e}b\u{7}" }),
            open,
        );
        assert_eq!(public.unwrap().text, "ab");
        let direct = |sealed: &str| {
            message(
                &json!({ "n": 1, "t": 2, "de": ANA, "para": BEA, "cifrado": sealed }),
                open,
            )
            .unwrap()
        };
        assert_eq!(direct("ok").text, "hola");
        assert!(direct("no").unreadable);
        assert_eq!(conversation(&direct("ok"), BEA), ANA);
        assert_eq!(conversation(&direct("ok"), ANA), BEA);
        assert!(message(&json!({ "n": 1, "de": "../../x" }), open).is_none());
    }

    #[test]
    fn counts_what_is_not_on_screen() {
        let message = |number, from: &str, to: &str| {
            message(
                &json!({ "n": number, "de": from, "para": to, "texto": "x" }),
                |_| None,
            )
            .unwrap()
        };
        let mut state = State {
            me: Some(ANA.into()),
            messages: vec![
                message(1, BEA, ""),
                message(2, BEA, ANA),
                message(3, ANA, ""),
            ],
            ..State::default()
        };
        assert_eq!(state.unread(), [(String::new(), 1), (BEA.into(), 1)].into());
        state.viewing = Some(String::new());
        assert_eq!(state.unread(), [(BEA.into(), 1)].into());
        state.read.insert(BEA.into(), 2);
        assert_eq!(state.unread(), BTreeMap::new());
        assert!(!state.insert(message(2, BEA, ANA)));
        assert!(state.insert(message(4, BEA, "")));
    }
}
