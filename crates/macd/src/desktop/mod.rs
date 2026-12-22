pub mod brightness;
pub mod idle;

use macdots_proto::message::Event;

/// Dummy: fixed answer until phase 3.
pub fn event() -> Event {
    Event::Desktop {
        night_light: false,
        idle: false,
        timezone: "UTC".into(),
        battery: None,
    }
}
