use std::{
    fs::{self, File},
    io::{self, BufRead, BufReader},
};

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
    let mut line = String::new();
    BufReader::new(File::open("/proc/stat")?).read_line(&mut line)?;
    parse(&line).ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "/proc/stat"))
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
    let line = stat.lines().next()?;
    let rest = line.strip_prefix("cpu")?;
    let mut fields = rest
        .split_whitespace()
        // The number of the core is next to "cpu".
        .skip(usize::from(!line.starts_with("cpu ")));
    let mut times = [0u64; 8];
    let mut count = 0usize;
    for slot in &mut times {
        let Some(token) = fields.next() else {
            break;
        };
        *slot = token.parse().ok()?;
        count += 1;
    }
    if count < 5 {
        return None;
    }
    let total: u64 = times[..count].iter().sum();
    Some(Times {
        busy: total.saturating_sub(times[3]).saturating_sub(times[4]),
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
