pub mod cpu;
mod disk;
pub mod memory;
mod network;
pub mod temperature;

use std::{io, path::PathBuf, time::Instant};

use macdots_proto::message::Event;

fn totals() -> io::Result<[u64; 4]> {
    let (read, written) = disk::traffic()?;
    let (received, sent) = network::traffic()?;
    Ok([read, written, received, sent])
}

/// Turns the kernel counters into usage between one sample and the next.
pub struct Sampler {
    cpu: cpu::Times,
    /// Read, written, received and sent bytes since boot.
    totals: [u64; 4],
    taken: Instant,
    sensor: Option<PathBuf>,
}

impl Sampler {
    pub fn new() -> io::Result<Self> {
        Ok(Self {
            cpu: cpu::read()?,
            totals: totals()?,
            taken: Instant::now(),
            sensor: temperature::find_sensor("/sys/class".as_ref()),
        })
    }

    pub fn sample(&mut self) -> io::Result<Event> {
        let cpu = cpu::read()?;
        let totals = totals()?;
        let taken = Instant::now();
        let (memory_used, memory_total) = memory::read()?;
        let seconds = taken.duration_since(self.taken).as_secs_f64().max(0.05);
        // A disk or an interface that disappears makes its total go down.
        let [read, written, received, sent] = std::array::from_fn(|index| {
            (totals[index].saturating_sub(self.totals[index]) as f64 / seconds) as u64
        });
        let event = Event::Metrics {
            cpu_percent: cpu.percent_since(&self.cpu),
            temperature: self.sensor.as_deref().and_then(temperature::read),
            memory_used,
            memory_total,
            disk_percent: disk::percent()?,
            download_per_second: received,
            upload_per_second: sent,
            disk_read_per_second: read,
            disk_write_per_second: written,
        };
        self.cpu = cpu;
        self.totals = totals;
        self.taken = taken;
        Ok(event)
    }
}
