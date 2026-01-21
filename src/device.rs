use crate::wifi::{WiFiService, WiFi};
use crate::security::wifi_bind::WiFiBindService;

struct Device {
    wifi_serivce: Box<dyn WiFiService>,
    wifi_bind_seervice: WiFiBindService,
}
