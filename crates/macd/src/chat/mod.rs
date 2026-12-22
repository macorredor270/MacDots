use macdots_proto::message::Event;

/// Dummy: fixed answer until phase 5.
pub fn event() -> Event {
    Event::Chat { enabled: false }
}
