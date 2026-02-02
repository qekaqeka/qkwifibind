use std::error::Error as StdError;
use std::fmt::{Debug, Display};
use std::convert::TryFrom;
use crate::macro_utils::multiline_attr;

#[derive(Debug, PartialEq, Eq, Clone, PartialOrd, Ord)]
pub struct MACAddr {
    pub bytes: [u8; 6],
}

#[derive(Debug)]
pub enum MACAddrError {
    WrongFormat,
}

impl Display for MACAddrError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::WrongFormat => write!(f, "Wrong format. Use XX:XX:XX:XX:XX:XX")
        }
    }
}

impl StdError for MACAddrError {}

impl TryFrom<&str> for MACAddr {
    type Error = MACAddrError;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        const MACADDR_PARTS_NR: usize = 6;
        const MACADDR_FULL_LEN: usize = 2 * MACADDR_PARTS_NR + (MACADDR_PARTS_NR - 1);

        if value.len() != MACADDR_FULL_LEN { return Err(Self::Error::WrongFormat); }

        let mut res= Self { bytes: [0; 6] };

        let parts: Vec<&str> = value.split(':').collect();
        
        if parts.len() == MACADDR_PARTS_NR {
            for (part, byte) in parts.into_iter().zip(res.bytes.iter_mut()) {
                if let Ok(b) = u8::from_str_radix(part, 16) {
                    *byte = b;
                } else {
                    return Err(Self::Error::WrongFormat);
                }
            }

            Ok(res)
        }
        else {
            Err(Self::Error::WrongFormat)
        }

    }
}

impl Display for MACAddr {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:X}:{:X}:{:X}:{:X}:{:X}:{:X}",
            self.bytes[0],
            self.bytes[1],
            self.bytes[2],
            self.bytes[3],
            self.bytes[4],
            self.bytes[5],
        )
    }
}

#[derive(Debug, PartialEq, Eq, Clone)]
pub struct WiFi {
    bssid: MACAddr,
    ssid: String,
}

impl WiFi {
    pub fn new(bssid: MACAddr, ssid: String) -> Self {
        Self {
            bssid: bssid,
            ssid: ssid,
        }
    }

    pub fn bssid(&self) -> &MACAddr {
        &self.bssid
    }

    pub fn ssid(&self) -> &String {
        &self.ssid
    }
}

impl Display for WiFi {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if self.ssid.is_empty() {
            write!(f, "<No SSID> {}", self.bssid)
        } else {
            write!(f, "{} {}", self.ssid, self.bssid)
        }
    }
}

#[derive(Debug)]
pub enum Error {
    WiFiAPIIsNotAvailable,
}

impl Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::WiFiAPIIsNotAvailable => write!(f, "WiFi API isn't available"),
        }
    }
}

impl StdError for Error {}

#[async_trait::async_trait]
pub trait WiFiService {
    async fn list_wifis(&self) -> Result<Vec<WiFi>, Error>;
    async fn list_active_wifis(&self) -> Result<Vec<WiFi>, Error>;
}

multiline_attr! {
    #![cfg(feature = "network-manager")]
    pub mod wifi_nm;
    pub use wifi_nm::NMWiFiService;
}
