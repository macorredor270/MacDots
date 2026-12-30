use std::{fs, io, path::Path};

/// Used space of the root file system. Reserved blocks count as used, as in `df`.
pub fn percent() -> io::Result<u8> {
    let stat = rustix::fs::statvfs("/")?;
    let used = stat.f_blocks.saturating_sub(stat.f_bavail);
    Ok((used * 100).checked_div(stat.f_blocks).unwrap_or(0) as u8)
}

const VIRTUAL_BLOCK: [&str; 6] = ["loop", "ram", "zram", "dm-", "sr", "fd"];

/// Bytes read and written since boot.
pub fn traffic() -> io::Result<(u64, u64)> {
    Ok(parse(&fs::read_to_string("/proc/diskstats")?, |name| {
        if VIRTUAL_BLOCK.iter().any(|prefix| name.starts_with(prefix)) {
            return false;
        }
        // Partitions are not there, and virtual disks would count the same bytes twice.
        Path::new("/sys/block").join(name).join("device").exists()
    }))
}

fn parse(diskstats: &str, physical: impl Fn(&str) -> bool) -> (u64, u64) {
    diskstats.lines().fold((0, 0), |(read, written), line| {
        let mut fields = line.split_whitespace();
        let Some(name) = fields.nth(2) else {
            return (read, written);
        };
        if !physical(name) {
            return (read, written);
        }
        // Sectors of 512 bytes, whatever the disk uses.
        let read_sectors = fields
            .nth(2)
            .and_then(|v| v.parse::<u64>().ok())
            .unwrap_or(0);
        let write_sectors = fields
            .nth(3)
            .and_then(|v| v.parse::<u64>().ok())
            .unwrap_or(0);
        (read + read_sectors * 512, written + write_sectors * 512)
    })
}

#[cfg(test)]
mod tests {
    #[test]
    fn counts_only_physical_disks() {
        let stats = "259 0 nvme0n1 1 0 10 0 1 0 20 0 0\n259 1 nvme0n1p1 1 0 10 0 1 0 20 0 0\n";
        assert_eq!(super::parse(stats, |name| name == "nvme0n1"), (5120, 10240));
    }
}
