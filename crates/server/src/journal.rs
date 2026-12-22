//! `comunidad.log`: a line for each thing that happens. Never an address or what is said in private.

use std::{
    fs::{self, File, OpenOptions},
    io::{self, Write},
    path::{Path, PathBuf},
    sync::{Mutex, OnceLock, PoisonError},
    time::{SystemTime, UNIX_EPOCH},
};

use serde_json::Value;

const MAX_BYTES: u64 = 20 * 1024 * 1024;
const OLD_FILES: u32 = 10;

struct Journal {
    path: PathBuf,
    file: File,
    bytes: u64,
}

static JOURNAL: OnceLock<Mutex<Journal>> = OnceLock::new();

pub fn open(dir: &Path) -> io::Result<()> {
    let path = dir.join("comunidad.log");
    let file = append(&path)?;
    let bytes = file.metadata()?.len();
    // Only the first one counts, and there is only one.
    let _ = JOURNAL.set(Mutex::new(Journal { path, file, bytes }));
    Ok(())
}

fn append(path: &Path) -> io::Result<File> {
    OpenOptions::new().create(true).append(true).open(path)
}

/// `event key=value ...`. The values that are nothing are not written.
#[macro_export]
macro_rules! note {
    ($event:expr $(, $key:literal: $value:expr)* $(,)?) => {
        $crate::journal::write("INFO", $event, &[$(($key, serde_json::json!($value))),*])
    };
}

pub fn write(level: &str, event: &str, fields: &[(&str, Value)]) {
    let Some(journal) = JOURNAL.get() else {
        return;
    };
    let mut line = format!("{} {level:<7} {event} ", stamp(SystemTime::now()));
    let fields: Vec<_> = fields
        .iter()
        .filter(|(_, value)| !value.is_null())
        .map(|(key, value)| format!("{key}={value}"))
        .collect();
    line += &fields.join(" ");
    line.push('\n');
    print!("{line}");
    let mut journal = journal.lock().unwrap_or_else(PoisonError::into_inner);
    if let Err(error) = journal.append(&line) {
        eprintln!("comunidad.log: {error}");
    }
}

impl Journal {
    fn append(&mut self, line: &str) -> io::Result<()> {
        if self.bytes + line.len() as u64 > MAX_BYTES {
            let old = |number: u32| self.path.with_extension(format!("log.{number}"));
            for number in (1..OLD_FILES).rev() {
                if old(number).exists() {
                    fs::rename(old(number), old(number + 1))?;
                }
            }
            fs::rename(&self.path, old(1))?;
            self.file = append(&self.path)?;
            self.bytes = 0;
        }
        self.file.write_all(line.as_bytes())?;
        self.bytes += line.len() as u64;
        Ok(())
    }
}

fn stamp(time: SystemTime) -> String {
    let time = time.duration_since(UNIX_EPOCH).unwrap_or_default();
    let seconds = time.as_secs();
    let (hours, minutes) = (seconds / 3600 % 24, seconds / 60 % 60);
    format!(
        "{}T{hours:02}:{minutes:02}:{:02}.{:03}Z",
        day(time.as_secs_f64()),
        seconds % 60,
        time.subsec_millis()
    )
}

/// `2026-12-22`, in UTC. Algorithm of Howard Hinnant (`civil_from_days`).
pub fn day(time: f64) -> String {
    let days = (time / 86400.0) as u64 + 719_468;
    let (era, of_era) = (days / 146_097, days % 146_097);
    let year = (of_era - of_era / 1460 + of_era / 36524 - of_era / 146_096) / 365;
    let of_year = of_era - (365 * year + year / 4 - year / 100);
    let shifted = (5 * of_year + 2) / 153;
    let date = of_year - (153 * shifted + 2) / 5 + 1;
    let month = if shifted < 10 {
        shifted + 3
    } else {
        shifted - 9
    };
    let year = year + era * 400 + u64::from(month <= 2);
    format!("{year:04}-{month:02}-{date:02}")
}

#[cfg(test)]
mod tests {
    use std::time::{Duration, UNIX_EPOCH};

    use super::{day, stamp};

    #[test]
    fn writes_the_date() {
        assert_eq!(day(0.0), "1970-01-01");
        assert_eq!(day(1_709_164_800.0), "2024-02-29");
        assert_eq!(day(1_798_675_199.0), "2026-12-30");
        let time = UNIX_EPOCH + Duration::from_millis(1_709_164_801_005);
        assert_eq!(stamp(time), "2024-02-29T00:00:01.005Z");
    }
}
