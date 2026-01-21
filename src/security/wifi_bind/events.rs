use crate::security::SecuriryEvent;
use crate::security::wifi_bind::WiFiBind;

pub fn create_passive_binding_break_event(bind: &WiFiBind) -> SecuriryEvent {
    SecuriryEvent::new(
        String::from("passive_binding_break"),
        format!("Passive Bind {} was broken", bind)
    )
}

pub fn create_active_binding_break_event(bind: &WiFiBind) -> SecuriryEvent {
    SecuriryEvent::new(
        String::from("active_binding_break"),
        format!("Active bind {} was broken", bind)
    )
}

pub fn create_wifis_get_timeout_event() -> SecuriryEvent {
    SecuriryEvent::new(
        String::from("wifis_get_timeout"),
        format!("Timeout of waiting for Wi-Fis list")
    )
}

pub fn create_binds_satisfied_event() -> SecuriryEvent {
    SecuriryEvent::new(
        String::from("binds_satisfied"),
        format!("All binds were satisfied")
    )
}
