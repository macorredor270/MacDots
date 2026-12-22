use macdots_proto::message::Event;

/// Dummy: fixed answer until phase 4.
pub fn event() -> Event {
    Event::Processes { names: Vec::new() }
}
