pub mod cpu;
mod disk;
pub mod memory;
pub mod network;
pub mod temperature;

use std::{io, path::PathBuf, time::Instant};

use macdots_proto::message::Event;

/// Turns the kernel counters into usage between one sample and the next.
pub struct Sampler {
    cpu: cpu::Times,
    received: u64,
    taken: Instant,
    sensor: Option<PathBuf>,
}

impl Sampler {
    pub fn new() -> io::Result<Self> {
        Ok(Self {
            cpu: cpu::read()?,
            received: network::received()?,
            taken: Instant::now(),
            sensor: temperature::find_sensor("/sys/class".as_ref()),
        })
    }

    pub fn sample(&mut self) -> io::Result<Event> {
        let cpu = cpu::read()?;
        let received = network::received()?;
        let taken = Instant::now();
        let (memory_used, memory_total) = memory::read()?;
        let seconds = taken.duration_since(self.taken).as_secs_f64().max(0.05);
        let event = Event::Metrics {
            cpu_percent: cpu.percent_since(&self.cpu),
            temperature: self.sensor.as_deref().and_then(temperature::read),
            memory_used,
            memory_total,
            disk_percent: disk::percent()?,
            // An interface that disappears makes the total go down.
            download_per_second: (received.saturating_sub(self.received) as f64 / seconds) as u64,
        };
        self.cpu = cpu;
        self.received = received;
        self.taken = taken;
        Ok(event)
    }
}
