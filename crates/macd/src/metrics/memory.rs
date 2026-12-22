use std::{fs, io};

/// Used and total memory, in bytes.
pub fn read() -> io::Result<(u64, u64)> {
    parse(&fs::read_to_string("/proc/meminfo")?)
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "/proc/meminfo"))
}

pub struct Memory {
    pub used: u64,
    pub total: u64,
    pub cached: u64,
    pub swap_used: u64,
    pub swap_total: u64,
}

pub fn read_all() -> io::Result<Memory> {
    let text = fs::read_to_string("/proc/meminfo")?;
    let (used, total) =
        parse(&text).ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "/proc/meminfo"))?;
    let value = |name| bytes(&text, name).unwrap_or(0);
    let swap_total = value("SwapTotal:");
    Ok(Memory {
        used,
        total,
        cached: value("Cached:") + value("Buffers:"),
        swap_used: swap_total.saturating_sub(value("SwapFree:")),
        swap_total,
    })
}

fn parse(meminfo: &str) -> Option<(u64, u64)> {
    let total = bytes(meminfo, "MemTotal:")?;
    Some((
        total.saturating_sub(bytes(meminfo, "MemAvailable:")?),
        total,
    ))
}

fn bytes(meminfo: &str, name: &str) -> Option<u64> {
    let line = meminfo.lines().find_map(|line| line.strip_prefix(name))?;
    Some(line.split_whitespace().next()?.parse::<u64>().ok()? * 1024)
}

#[cfg(test)]
mod tests {
    use super::parse;

    #[test]
    fn used_is_what_is_not_available() {
        let text = "MemTotal:  1000 kB\nMemFree:  100 kB\nMemAvailable:  400 kB\n";
        assert_eq!(parse(text), Some((600 * 1024, 1000 * 1024)));
        assert_eq!(parse("MemTotal: 1000 kB"), None);
    }
}
