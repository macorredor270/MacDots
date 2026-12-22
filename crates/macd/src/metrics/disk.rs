use std::io;

/// Used space of the root file system. Reserved blocks count as used, as in `df`.
pub fn percent() -> io::Result<u8> {
    let stat = rustix::fs::statvfs("/")?;
    let used = stat.f_blocks.saturating_sub(stat.f_bavail);
    Ok((used * 100).checked_div(stat.f_blocks).unwrap_or(0) as u8)
}
