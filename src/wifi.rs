use std::error::Error as StdError;
use std::fmt::{Debug, Display};
use std::convert::TryFrom;

#[derive(Debug, PartialEq, Eq, Clone, PartialOrd, Ord)]
pub struct MACAddr {
    pub bytes: [u8; 6],
}

#[derive(Debug)]
pub enum MACAddrError { //TODO implement ORD
    WrongFormat,
}

impl Display for MACAddrError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::WrongFormat => write!(f, "Wrong format")
        }
    }
}

impl StdError for MACAddrError {}

impl TryFrom<&str> for MACAddr {
    type Error = MACAddrError;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        const MACADDR_NO_DELIM_LEN: usize = 12;
        const MACADDR_DELIM_LEN: usize = 17; //MACADDR_DELIM_LEN should be bigger than
                                             //MACADDR_NO_DELIM_LEN

        if value.len() > MACADDR_DELIM_LEN { return Err(Self::Error::WrongFormat); }

        let mut res: Self = Self { bytes: [0; 6] };

        if value.len() == MACADDR_NO_DELIM_LEN {
            for i in 0..6 {
                match u8::from_str_radix(&value[2*i..2*i+2], 16) {
                    Ok(b) => res.bytes[i] = b,
                    _ => return Err(Self::Error::WrongFormat),
                }
            }

            Ok(res)
        } else if value.len() == MACADDR_DELIM_LEN {
            let delim = value.bytes()
                .nth(2)
                .expect("MACADDR_DELIM_LEN should be bigger than 3");

            for i in 0..5 {
                if delim != value.bytes().nth(3*i + 2)
                    .expect("MACADDR_DELIM_LEN should be bigger than 14") {
                        return Err(Self::Error::WrongFormat);
                }

                match u8::from_str_radix(&value[3*i..3*i+2], 16) {
                    Ok(b) => res.bytes[i] = b,
                    _ => return Err(Self::Error::WrongFormat),
                }
            }

            match u8::from_str_radix(&value[15..17], 16) {
                Ok(b) => res.bytes[5] = b,
                Err(_) => return Err(Self::Error::WrongFormat),
            }

            Ok(res)
        } else {
            Err(
                Self::Error::WrongFormat
            )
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

#[async_trait::async_trait]
pub trait WiFiService {
    async fn list_wifis(&self) -> Result<Vec<WiFi>, Box<dyn StdError>>;
    async fn list_active_wifis(&self) -> Result<Vec<WiFi>, Box<dyn StdError>>;
}

macro_rules! multiline_attr {
    { #!$attr:tt $($its:item)+ } => {
        $(
            #$attr
            $its
        )+
    };
}

multiline_attr! {
    #![cfg(feature = "network-manager")]
    mod wifi_nm;
    pub use wifi_nm::NMWiFiService;
}
