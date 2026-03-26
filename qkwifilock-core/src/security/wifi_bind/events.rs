use super::WiFiBind;
use crate::eventman::events::Event;

pub const PASSIVE_BINDING_BREAK_EVENT_ID: &str = "passive_binding_break";
pub const ACTIVE_BINDING_BREAK_EVENT_ID: &str = "active_binding_break";
pub const WIFIS_GET_TIMEOUT_EVENT_ID: &str = "wifis_get_timeout";
pub const BINDS_SATISFIED_EVENT_ID: &str = "binds_satisfied";

pub fn create_passive_binding_break_event(bind: &WiFiBind) -> Event {
    Event::new(
        String::from(PASSIVE_BINDING_BREAK_EVENT_ID),
        format!("Passive Bind {} was broken", bind)
    )
}

pub fn create_active_binding_break_event(bind: &WiFiBind) -> Event {
    Event::new(
        String::from(ACTIVE_BINDING_BREAK_EVENT_ID),
        format!("Active bind {} was broken", bind)
    )
}

pub fn create_wifis_get_timeout_event() -> Event {
    Event::new(
        String::from(WIFIS_GET_TIMEOUT_EVENT_ID),
        format!("Timeout of waiting for Wi-Fis list")
    )
}

pub fn create_binds_satisfied_event() -> Event {
    Event::new(
        String::from(BINDS_SATISFIED_EVENT_ID),
        format!("All binds were satisfied")
    )
}
