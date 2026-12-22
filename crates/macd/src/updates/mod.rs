use macdots_proto::message::Event;

/// Dummy: fixed answer until phase 6.
pub fn event() -> Event {
    Event::Updates {
        latest: None,
        packages: 0,
        crash_reports: 0,
    }
}
