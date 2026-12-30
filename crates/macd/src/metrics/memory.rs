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
    parse_all(&text).ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "/proc/meminfo"))
}

fn parse(meminfo: &str) -> Option<(u64, u64)> {
    let mut total = None;
    let mut available = None;
    for line in meminfo.lines() {
        if let Some(rest) = line.strip_prefix("MemTotal:") {
            total = parse_kb(rest);
        } else if let Some(rest) = line.strip_prefix("MemAvailable:") {
            available = parse_kb(rest);
        }
        if total.is_some() && available.is_some() {
            break;
        }
    }
    let total = total?;
    Some((total.saturating_sub(available?), total))
}

fn parse_all(meminfo: &str) -> Option<Memory> {
    let mut total = None;
    let mut available = None;
    let mut cached = 0u64;
    let mut buffers = 0u64;
    let mut swap_total = 0u64;
    let mut swap_free = 0u64;
    for line in meminfo.lines() {
        if let Some(rest) = line.strip_prefix("MemTotal:") {
            total = parse_kb(rest);
        } else if let Some(rest) = line.strip_prefix("MemAvailable:") {
            available = parse_kb(rest);
        } else if let Some(rest) = line.strip_prefix("Cached:") {
            cached = parse_kb(rest).unwrap_or(0);
        } else if let Some(rest) = line.strip_prefix("Buffers:") {
            buffers = parse_kb(rest).unwrap_or(0);
        } else if let Some(rest) = line.strip_prefix("SwapTotal:") {
            swap_total = parse_kb(rest).unwrap_or(0);
        } else if let Some(rest) = line.strip_prefix("SwapFree:") {
            swap_free = parse_kb(rest).unwrap_or(0);
        }
    }
    let total = total?;
    Some(Memory {
        used: total.saturating_sub(available?),
        total,
        cached: cached + buffers,
        swap_used: swap_total.saturating_sub(swap_free),
        swap_total,
    })
}

fn parse_kb(rest: &str) -> Option<u64> {
    Some(rest.split_whitespace().next()?.parse::<u64>().ok()? * 1024)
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
