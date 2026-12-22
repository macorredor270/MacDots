use std::{fs, io};

pub struct Times {
    busy: u64,
    total: u64,
}

impl Times {
    pub fn percent_since(&self, before: &Self) -> u8 {
        let total = self.total.saturating_sub(before.total);
        let busy = self.busy.saturating_sub(before.busy).min(total);
        (busy * 100).checked_div(total).unwrap_or(0) as u8
    }

    pub fn ticks_since(&self, before: &Self) -> u64 {
        self.total.saturating_sub(before.total)
    }
}

pub fn read() -> io::Result<Times> {
    parse(&fs::read_to_string("/proc/stat")?)
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "/proc/stat"))
}

/// The whole processor and then each core.
pub fn read_all() -> io::Result<Vec<Times>> {
    let stat = fs::read_to_string("/proc/stat")?;
    let times: Vec<Times> = stat.lines().map_while(parse).collect();
    if times.len() < 2 {
        return Err(io::Error::new(io::ErrorKind::InvalidData, "/proc/stat"));
    }
    Ok(times)
}

fn parse(stat: &str) -> Option<Times> {
    // user nice system idle iowait irq softirq steal; guest time is already inside user.
    let times: Vec<u64> = stat
        .lines()
        .next()?
        .strip_prefix("cpu")?
        .split_whitespace()
        // The number of the core is next to "cpu".
        .skip(usize::from(!stat.starts_with("cpu ")))
        .take(8)
        .map(|time| time.parse().ok())
        .collect::<Option<_>>()?;
    let total = times.iter().sum();
    Some(Times {
        busy: total - times.get(3)? - times.get(4)?,
        total,
    })
}

#[cfg(test)]
mod tests {
    use super::parse;

    #[test]
    fn measures_usage_between_two_samples() {
        let before = parse("cpu  100 0 100 700 100 0 0 0 50 0\ncpu0 1").unwrap();
        let after = parse("cpu  150 0 150 850 150 0 0 0 90 0\ncpu0 1").unwrap();
        assert_eq!(after.percent_since(&before), 33);
        assert_eq!(before.percent_since(&before), 0);
        let core = parse("cpu12 100 0 100 700 100 0 0 0 50 0").unwrap();
        assert_eq!(after.percent_since(&core), 33);
        assert!(parse("").is_none());
    }
}
