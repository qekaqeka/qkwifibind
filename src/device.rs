use crate::wifi::WiFiService;
use crate::security::wifi_bind::WiFiBindService;

struct Device {
    wifi_serivce: Box<dyn WiFiService>,
    wifi_bind_service: WiFiBindService,
}
