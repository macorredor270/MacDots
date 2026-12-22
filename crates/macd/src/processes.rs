//! What the task manager shows. Nothing is read while it is closed.

use std::{collections::HashMap, fs, path::Path, sync::Mutex};

use macdots_proto::message::{Event, ProcessInfo, Signal};
use rustix::process::{Pid, kill_process};

use crate::metrics::{cpu, memory};

/// The rest use neither processor nor memory worth looking at.
const SHOWN: usize = 120;

struct Sample {
    cpu: Vec<cpu::Times>,
    ticks: HashMap<i32, u64>,
}

/// The counters only grow: usage is the difference with the previous question.
static LAST: Mutex<Option<Sample>> = Mutex::new(None);

struct Stat {
    name: String,
    state: char,
    ticks: u64,
    pages: u64,
}

pub fn event() -> Event {
    sample().unwrap_or_else(|error| Event::Error {
        message: format!("processes: {error}"),
    })
}

/// Refused for the processes of another user.
pub fn signal(pid: i32, signal: Signal) -> Event {
    let name = match signal {
        Signal::Stop => rustix::process::Signal::STOP,
        Signal::Cont => rustix::process::Signal::CONT,
        Signal::Term => rustix::process::Signal::TERM,
        Signal::Kill => rustix::process::Signal::KILL,
    };
    // Zero and negative numbers are whole groups of processes.
    let target = (pid > 1).then(|| Pid::from_raw(pid)).flatten();
    Event::Signalled {
        pid,
        signal,
        sent: target.is_some_and(|pid| kill_process(pid, name).is_ok()),
    }
}

fn sample() -> std::io::Result<Event> {
    let cpu = cpu::read_all()?;
    let memory = memory::read_all()?;
    let users = users(&fs::read_to_string("/etc/passwd").unwrap_or_default());
    let mut last = LAST.lock().unwrap_or_else(|broken| broken.into_inner());
    let elapsed = last
        .as_ref()
        .map_or(0, |last| cpu[0].ticks_since(&last.cpu[0]));
    let page = rustix::param::page_size() as u64;

    let mut ticks = HashMap::new();
    let mut processes = Vec::new();
    for entry in fs::read_dir("/proc")?.flatten() {
        let Some(pid) = entry
            .file_name()
            .to_str()
            .and_then(|name| name.parse().ok())
        else {
            continue;
        };
        // It may have ended since the list was read.
        let Some(stat) = fs::read(entry.path().join("stat"))
            .ok()
            .and_then(|text| parse_stat(&String::from_utf8_lossy(&text)))
        else {
            continue;
        };
        let used = last
            .as_ref()
            .and_then(|last| last.ticks.get(&pid))
            .map_or(0, |before| stat.ticks.saturating_sub(*before));
        ticks.insert(pid, stat.ticks);
        // Kernel threads that are doing nothing.
        if stat.pages == 0 && used == 0 {
            continue;
        }
        let share = used as f64 / elapsed.max(1) as f64;
        processes.push((
            entry.path(),
            ProcessInfo {
                pid,
                name: stat.name,
                command: String::new(),
                user: String::new(),
                state: stat.state,
                // As `top` counts it: 100 is one whole core.
                cpu: (share * (cpu.len() - 1) as f64 * 1000.0).round() / 10.0,
                memory: stat.pages * page,
            },
        ));
    }
    let count = processes.len();
    processes.sort_by(|(_, a), (_, b)| b.cpu.total_cmp(&a.cpu).then(b.memory.cmp(&a.memory)));
    // The busiest, and also the largest: they have to be there when sorting by memory.
    let mut by_memory: Vec<u64> = processes
        .iter()
        .map(|(_, process)| process.memory)
        .collect();
    by_memory.sort_unstable_by(|a, b| b.cmp(a));
    let large = by_memory.get(SHOWN / 2).copied().unwrap_or(0);
    let mut position = 0;
    processes.retain(|(_, process)| {
        position += 1;
        position <= SHOWN / 2 || process.memory > large
    });
    for (path, process) in &mut processes {
        process.user = users_name(path, &users);
        process.command = command(path);
    }
    let cores = cpu[1..]
        .iter()
        .enumerate()
        .map(|(core, now)| {
            last.as_ref()
                .and_then(|last| last.cpu.get(core + 1))
                .map_or(0, |before| now.percent_since(before))
        })
        .collect();
    let cpu_percent = last
        .as_ref()
        .map_or(0, |last| cpu[0].percent_since(&last.cpu[0]));
    *last = Some(Sample { cpu, ticks });
    Ok(Event::Processes {
        cpu_percent,
        cores,
        memory_used: memory.used,
        memory_total: memory.total,
        memory_cached: memory.cached,
        swap_used: memory.swap_used,
        swap_total: memory.swap_total,
        count: count as u32,
        processes: processes.into_iter().map(|(_, process)| process).collect(),
    })
}

/// The name goes in parentheses and may contain spaces and more parentheses.
fn parse_stat(text: &str) -> Option<Stat> {
    let (start, rest) = text.rsplit_once(')')?;
    let (_, name) = start.split_once('(')?;
    let fields: Vec<&str> = rest.split_whitespace().collect();
    let number = |index: usize| fields.get(index)?.parse::<u64>().ok();
    Some(Stat {
        name: name.into(),
        state: fields.first()?.chars().next()?,
        ticks: number(11)? + number(12)?,
        pages: number(21)?,
    })
}

fn users(passwd: &str) -> HashMap<String, String> {
    passwd
        .lines()
        .filter_map(|line| {
            let mut fields = line.split(':');
            let name = fields.next()?;
            Some((fields.nth(1)?.into(), name.into()))
        })
        .collect()
}

fn users_name(process: &Path, users: &HashMap<String, String>) -> String {
    let status = fs::read_to_string(process.join("status")).unwrap_or_default();
    let id = status
        .lines()
        .find_map(|line| line.strip_prefix("Uid:")?.split_whitespace().next())
        .unwrap_or_default();
    users.get(id).cloned().unwrap_or_else(|| id.into())
}

fn command(process: &Path) -> String {
    let line = fs::read(process.join("cmdline")).unwrap_or_default();
    let words: Vec<_> = line
        .split(|byte| *byte == 0)
        .filter(|word| !word.is_empty())
        .map(String::from_utf8_lossy)
        .collect();
    // Some browsers pass thousands of characters.
    words.join(" ").chars().take(300).collect()
}

#[cfg(test)]
mod tests {
    use std::process::Command;

    use macdots_proto::message::{Event, Signal};

    #[test]
    fn reads_names_with_parentheses() {
        let stat = "42 (a (b) c) S 1 2 3 4 5 6 7 8 9 10 30 12 0 0 20 0 5 0 99 1000 77 1";
        let stat = super::parse_stat(stat).unwrap();
        assert_eq!((stat.name.as_str(), stat.state), ("a (b) c", 'S'));
        assert_eq!((stat.ticks, stat.pages), (42, 77));
        assert!(super::parse_stat("42 (short) S 1").is_none());
    }

    #[test]
    fn lists_a_process_and_ends_it() {
        let mut child = Command::new("sleep").arg("30").spawn().unwrap();
        let pid = child.id() as i32;
        let Event::Processes {
            processes, cores, ..
        } = super::event()
        else {
            panic!("no processes")
        };
        assert!(!processes.is_empty() && !cores.is_empty());
        let sent = |event| matches!(event, Event::Signalled { sent: true, .. });
        assert!(sent(super::signal(pid, Signal::Kill)));
        assert!(!child.wait().unwrap().success());
        for group in [0, -1, 1] {
            assert!(!sent(super::signal(group, Signal::Cont)));
        }
    }
}
