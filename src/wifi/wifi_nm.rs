use rusty_network_manager::dbus_interface_types::NMDeviceType;
use rusty_network_manager::{NetworkManagerProxy, AccessPointProxy, WirelessProxy, DeviceProxy};
use zbus::Connection;
use crate::wifi::{WiFi, WiFiService, Error as WiFiServiceError};
use futures::{executor, future, StreamExt};
use std::collections::HashMap;
use std::convert::TryFrom;

pub struct NMWiFiService {
    con: Connection,
}

impl TryFrom<&AccessPointProxy<'_>> for WiFi {
    type Error = WiFiServiceError;

    fn try_from(value: &AccessPointProxy) -> Result<Self, Self::Error> {
        let data_future = async {
            tokio::try_join!(value.hw_address(), value.ssid())
        };

        if let Ok((bssid, ssid)) = executor::block_on( data_future ) {
            Ok(
                WiFi {
                    bssid: bssid.as_str().try_into().expect("NM should give us a correct MAC"),
                    ssid: ssid.try_into().expect("NM should give us a correct SSID"),
                }  
            )
        } else {
            Err(WiFiServiceError::WiFiAPIIsNotAvailable)
        }
    }
}

macro_rules! nm_api_call (
    ($ex:expr) => {
        match $ex {
            Ok(v) => v,
            Err(_) => return Err(WiFiServiceError::WiFiAPIIsNotAvailable),
        }
    };
);

impl NMWiFiService {
    async fn list_wifi_devs(&self) -> Result<Vec<WirelessProxy<'_>>, WiFiServiceError> {
        let mut res = Vec::new();
        let nm = nm_api_call!(NetworkManagerProxy::new(&self.con).await);

        for path in nm_api_call!(nm.get_devices().await) {
            let dev = nm_api_call!(DeviceProxy::new_from_path(path.clone(), &self.con).await);

            let Ok(dev_type) = NMDeviceType::try_from(nm_api_call!(dev.device_type().await)) else { continue };

            if dev_type == NMDeviceType::WIFI {
                let wifi_dev = nm_api_call!(WirelessProxy::new_from_path(path, &self.con).await);

                res.push(wifi_dev);
            }
        }

        Ok(res)
    }

    pub async fn try_new() -> Result<Self, WiFiServiceError> {
        let con = nm_api_call!(Connection::system().await);

        Ok(
            Self {
               con: con,
            }
        )
    }
}

async fn request_scan(wifi: &WirelessProxy<'_>) -> Result<i64, WiFiServiceError> {
    let last_scan_old = nm_api_call!(wifi.last_scan().await);
    nm_api_call!(wifi.request_scan(HashMap::new()).await);

    let mut last_scan_stream = wifi.receive_last_scan_changed().await;

    while let Some(last_scan_prop) = last_scan_stream.next().await {
        let last_scan = nm_api_call!(last_scan_prop.get().await);

        if last_scan_old < last_scan {
            return Ok(last_scan);
        }
    }

    panic!("Last scan stream shouldn't end");
}


#[async_trait::async_trait]
impl WiFiService for NMWiFiService {
    async fn list_wifis(&self) -> Result<Vec<WiFi>, WiFiServiceError> {
        let wifi_devs = self.list_wifi_devs().await?;

        let mut res: Vec<WiFi> = Vec::new();

        for wifi_dev in wifi_devs {
            request_scan(&wifi_dev).await?; //We aren't interested in the result, because we need
                                            //only to force NetworkManager to rescan WiFis around
                                            //the device

            let found_apps = future::try_join_all(
                nm_api_call!(wifi_dev.get_all_access_points().await)
                .into_iter()
                .map(|p| AccessPointProxy::new_from_path(p, &self.con))
            );

            let found_wifis = nm_api_call!(found_apps.await)
                .iter()
                .map(WiFi::try_from)
                .collect::<Result<Vec<WiFi>, WiFiServiceError>>()?;


            res.extend(found_wifis);
        }

        Ok(res)
    }

    async fn list_active_wifis(&self) -> Result<Vec<WiFi>, WiFiServiceError> {
        let wifi_devs = self.list_wifi_devs().await?;

        let mut res = Vec::new();

        for wifi_dev in wifi_devs {
            let acp = nm_api_call!(wifi_dev.active_access_point().await);

            let acp = nm_api_call!(AccessPointProxy::new_from_path(acp, &self.con).await);

            res.push(WiFi::try_from(&acp)?);
        }

        Ok(res)
    }
}
