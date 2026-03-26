use crate::wifi::WiFiService;
use crate::security::wifi_bind::WiFiBindService;
use crate::eventman::EventManager;

struct Device {
    wifi_serivce: Box<dyn WiFiService>,
    wifi_bind_service: WiFiBindService,
    eventman: EventManager,
}
