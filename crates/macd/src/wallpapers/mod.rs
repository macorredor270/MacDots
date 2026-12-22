use macdots_proto::message::Event;

/// Dummy: fixed answer until phase 3.
pub fn event() -> Event {
    Event::Wallpapers { paths: Vec::new() }
}
