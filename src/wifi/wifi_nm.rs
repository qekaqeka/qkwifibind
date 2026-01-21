use std::error::Error as StdError;
use rusty_network_manager::dbus_interface_types::NMDeviceType;
use rusty_network_manager::{NetworkManagerProxy, AccessPointProxy, WirelessProxy, DeviceProxy};
use zbus::Connection;
use crate::wifi::{WiFi, WiFiService};
use futures::{executor, future, StreamExt};
use std::collections::HashMap;
use std::convert::TryFrom;

pub struct NMWiFiService {
    con: Connection,
}

impl TryFrom<AccessPointProxy<'_>> for WiFi {
    type Error = Box<dyn StdError>;

    fn try_from(value: AccessPointProxy) -> Result<Self, Self::Error> { // Not the best
                                                                        // implementation
        Ok(
            WiFi {
                bssid: executor::block_on(value.hw_address())?
                    .as_str()
                    .try_into()?,

                ssid: executor::block_on(value.ssid())?
                    .try_into()?,
            }  
        )
    }
}

impl NMWiFiService {
    async fn list_wifi_devs(&self) -> Result<Vec<WirelessProxy<'_>>, Box<dyn StdError>> {
        let mut res = Vec::new();
        let nm = NetworkManagerProxy::new(&self.con).await?;

        for path in nm.get_devices().await? {
            let dev = DeviceProxy::new_from_path(path.clone(), &self.con).await?;

            let Ok(dev_type) = NMDeviceType::try_from(dev.device_type().await?) else { continue };

            if dev_type == NMDeviceType::WIFI {
                let wifi_dev = WirelessProxy::new_from_path(path, &self.con).await?;

                res.push(wifi_dev);
            }
        }

        Ok(res)
    }

    pub async fn try_new() -> Result<Self, Box<dyn StdError>> {
        let con = Connection::system().await?;

        Ok(
            Self {
               con: con,
            }
        )
    }
}

async fn request_scan(wifi: &WirelessProxy<'_>) -> Result<i64, Box<dyn StdError>> {
    let last_scan_old = wifi.last_scan().await?;
    wifi.request_scan(HashMap::new()).await?;

    let mut last_scan_stream = wifi.receive_last_scan_changed().await;

    while let Some(last_scan_prop) = last_scan_stream.next().await {
        let last_scan = last_scan_prop.get().await?;

        if last_scan_old < last_scan {
            return Ok(last_scan);
        }
    }

    panic!("Last scan stream shouldn't end");
}


#[async_trait::async_trait]
impl WiFiService for NMWiFiService {
    async fn list_wifis(&self) -> Result<Vec<WiFi>, Box<dyn StdError>> {
        let wifi_devs = self.list_wifi_devs().await?;

        let mut res: Vec<WiFi> = Vec::new();

        for wifi_dev in wifi_devs {
            request_scan(&wifi_dev).await?;

            let found_wifis = future::join_all(wifi_dev.get_all_access_points()
                .await?
                .into_iter()
                .map(|p| AccessPointProxy::new_from_path(p, &self.con))
            ).await.into_iter()
                .filter_map( |d| d.ok())
                .filter_map(|app| WiFi::try_from(app).ok());

            res.extend(found_wifis);
        }

        Ok(res)
    }

    async fn list_active_wifis(&self) -> Result<Vec<WiFi>, Box<dyn StdError>> {
        let wifi_devs = self.list_wifi_devs().await?;

        let mut res = Vec::new();

        for wifi_dev in wifi_devs {
            let acp = wifi_dev.active_access_point().await?;

            let acp = AccessPointProxy::new_from_path(acp, &self.con).await?;

            res.push(WiFi::try_from(acp)?);
        }

        Ok(res)
    }
}
