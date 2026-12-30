use std::{fs, io};

/// Their traffic also goes through a real interface: counting them would double it.
const VIRTUAL: [&str; 15] = [
    "lo",
    "docker",
    "veth",
    "br-",
    "virbr",
    "vmnet",
    "vboxnet",
    "tun",
    "tap",
    "wg",
    "tailscale",
    "podman",
    "cni",
    "lxc",
    "lxd",
];

/// Bytes received and sent since boot.
pub fn traffic() -> io::Result<(u64, u64)> {
    Ok(parse(&fs::read_to_string("/proc/net/dev")?))
}

fn parse(dev: &str) -> (u64, u64) {
    dev.lines()
        .filter_map(|line| line.split_once(':'))
        .filter(|(name, _)| !VIRTUAL.iter().any(|prefix| name.trim().starts_with(prefix)))
        .fold((0, 0), |(rx, tx), (_, counters)| {
            let mut fields = counters.split_whitespace();
            let r = fields
                .next()
                .and_then(|v| v.parse::<u64>().ok())
                .unwrap_or(0);
            let t = fields
                .nth(7)
                .and_then(|v| v.parse::<u64>().ok())
                .unwrap_or(0);
            (rx + r, tx + t)
        })
}

#[cfg(test)]
mod tests {
    use super::parse;

    #[test]
    fn adds_only_real_interfaces() {
        let dev = "Inter-| Receive\n face |bytes\n    lo: 5 0 0 0 0 0 0 0 7\nenp4s0: 10 0 0 0 0 0 0 0 11\n wlan0:20 0 0 0 0 0 0 0 22\ndocker0: 40 0 0 0 0 0 0 0 44\n   wg0: 80 0 0 0 0 0 0 0 88\n";
        assert_eq!(parse(dev), (30, 33));
    }
}
