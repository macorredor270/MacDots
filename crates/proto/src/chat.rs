//! What the shell knows about the chat. The channel is the conversation `""`; the others are the `uid` of a person.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

/// Every conversation, for the mutes.
pub const ALL: &str = "*";
pub const MAX_TEXT: usize = 2000;

/// Everything but the messages.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Chat {
    pub status: Status,
    /// `uid` of the user.
    pub me: Option<String>,
    pub people: Vec<Person>,
    pub online: Vec<String>,
    pub blocked: Vec<String>,
    pub announcement: Option<Announcement>,
    /// The server asks for a newer version.
    pub outdated: bool,
    /// Seconds until a new account can send files and direct messages.
    pub wait: u64,
    pub unread: BTreeMap<String, u32>,
    /// When each one ends, in seconds since 1970; 0 is never.
    pub mutes: BTreeMap<String, u64>,
    /// `age` is there, so direct messages work.
    pub encryption: bool,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Status {
    #[default]
    Off,
    NoServer,
    Connecting,
    Connected,
    /// Without internet.
    Offline,
    /// There is internet, but the server does not answer.
    Down,
    Banned,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Person {
    pub uid: String,
    pub nick: String,
    pub phrase: String,
    /// Public key of `age`. Empty: cannot receive direct messages.
    pub key: String,
    /// File with the picture, or empty.
    pub avatar: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Message {
    pub number: u64,
    /// Seconds since 1970.
    pub time: u64,
    pub from: String,
    /// Empty: the channel.
    pub to: String,
    pub text: String,
    /// It was encrypted for another key.
    pub unreadable: bool,
    pub file: Option<Attachment>,
    /// Never: 0.
    pub edited: u64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Attachment {
    pub id: String,
    pub name: String,
    pub size: u64,
    pub image: bool,
    /// Something that could run.
    pub program: bool,
    /// File with a small version, or empty.
    pub thumbnail: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Announcement {
    pub text: String,
    pub level: Level,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Level {
    Info,
    Warning,
    Down,
}

/// The sentence is `chat.notice.TEXT`, with these values.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Notice {
    pub text: String,
    pub values: Vec<String>,
}
