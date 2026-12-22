use std::{fs, io};

/// Their traffic also goes through a real interface: counting them would double it.
const VIRTUAL: [&str; 7] = ["lo", "docker", "veth", "br-", "virbr", "vmnet", "vboxnet"];

/// Bytes received since boot.
pub fn received() -> io::Result<u64> {
    Ok(parse(&fs::read_to_string("/proc/net/dev")?, 0))
}

pub fn sent() -> io::Result<u64> {
    Ok(parse(&fs::read_to_string("/proc/net/dev")?, 8))
}

fn parse(dev: &str, column: usize) -> u64 {
    dev.lines()
        .filter_map(|line| line.split_once(':'))
        .filter(|(name, _)| !VIRTUAL.iter().any(|prefix| name.trim().starts_with(prefix)))
        .filter_map(|(_, counters)| counters.split_whitespace().nth(column)?.parse::<u64>().ok())
        .sum()
}

#[cfg(test)]
mod tests {
    use super::parse;

    #[test]
    fn adds_only_real_interfaces() {
        let dev = "Inter-| Receive\n face |bytes\n    lo: 5 1\nenp4s0: 10 1\n wlan0:20 1\ndocker0: 40 1\n";
        assert_eq!(parse(dev, 0), 30);
    }
}
