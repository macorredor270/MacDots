//! How much each person can send and how long it is kept. The same as in 1.x.

use std::time::Duration;

pub const MIB: u64 = 1024 * 1024;

/// Cloudflare cuts the requests over 100 MB.
pub const FILE: u64 = 90 * MIB;
/// What the encryption can add.
pub const SEALED_EXTRA: u64 = 64 * 1024;
pub const AVATAR: u64 = 2 * MIB;
/// Uploaded by a person, and from an address, in 24 h.
pub const DAILY: u64 = 1024 * MIB;
pub const DAILY_ADDRESS: u64 = 3072 * MIB;
/// Only files: messages do not count.
pub const TOTAL: u64 = 10 * 1024 * MIB;
/// Files on their way at the same time: of a person and of everyone.
pub const UPLOADS: u32 = 3;
pub const ALL_UPLOADS: u32 = 24;
/// An upload that sends nothing for this long is dropped.
pub const STALLED: Duration = Duration::from_secs(30);

pub const DAY: f64 = 86400.0;
pub const EXPIRY: f64 = 30.0 * DAY;
/// A new account cannot send files or direct messages.
pub const NEW_ACCOUNT: f64 = 60.0;
/// Two hours to edit a message, as in other applications.
pub const EDITION: f64 = 7200.0;

/// Messages in a row, and then one every so many seconds.
pub const BURST: f64 = 8.0;
pub const PACE: f64 = 2.0;
/// Difficulty of the proof of work to register.
pub const BITS: u32 = 20;
pub const REGISTRATIONS: usize = 5;

pub const JSON: usize = 16384;
pub const TEXT: usize = 2000;
pub const SEALED: usize = 8000;
pub const MESSAGES: i64 = 500_000;
pub const REPORTS: i64 = 3;

pub const HEARTBEAT: Duration = Duration::from_secs(10);
/// Events waiting for someone who does not read them.
pub const QUEUE: usize = 200;
pub const FLOWS_PERSON: usize = 3;
pub const FLOWS_ADDRESS: usize = 20;
pub const FLOWS: usize = 1000;
