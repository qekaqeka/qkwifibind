use std::fmt::Display;
use std::thread::{self, JoinHandle};
use std::time::{Instant, Duration};
use tokio::runtime;
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Mutex, Arc, Condvar};
use std::error::Error as StdError;

use crate::security::SecuriryEvent;
use crate::wifi::{MACAddr, WiFiService, WiFi};

mod events;

#[derive(PartialEq, Eq, Debug, Clone)]
pub struct WiFiBind {
    pub ssid: Option<String>,
    pub bssid: Option<MACAddr>,
}

impl Display for WiFiBind {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if let Some(ssid) = &self.ssid {
             write!(f, "{} ", ssid)?;
        } else {
             write!(f, "<Any SSID> ")?;
        }

        if let Some(bssid) = &self.bssid {
            write!(f, "{}", bssid)
        } else {
            write!(f, "<Any MAC address (BSSID)>")
        }
    }
}

struct WiFiBindServiceBinds {
    active_binds: Vec<WiFiBind>,
    passive_binds: Vec<WiFiBind>,
}
struct WiFiBindServiceShared {
    binds: Mutex<WiFiBindServiceBinds>,
    cooldown: Duration,
    alarm_threshold: Duration,
    cond: Condvar,
}

pub struct WiFiBindService {
    shared: Arc<WiFiBindServiceShared>,
    _thrd: JoinHandle<()>,
}

#[derive(Debug)]
pub enum WiFiBindServiceError {
    AlreadyBinded(WiFiBind),
    NotBinded(WiFiBind),
}

impl Display for WiFiBindServiceError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::AlreadyBinded(w) => write!(f, "WiFi {w} already binded"),
            Self::NotBinded(w) => write!(f, "WiFi {w} not binded"),
        }
    }
}

impl StdError for WiFiBindServiceError {}

fn wifi_match_wifi_bind(wifi: &WiFi, bind: &WiFiBind) -> bool {
    bind.ssid.as_ref().is_none_or(|s| s == wifi.ssid()) &&
        bind.bssid.as_ref().is_none_or(|b| b == wifi.bssid())
}

fn wifis_match_wifi_binds<'a>(wifis: &[WiFi], binds: &'a [WiFiBind]) -> Option<&'a WiFiBind> {
    for bind in binds {
        let mut comp_found = false;
        for wifi in wifis {
            if wifi_match_wifi_bind(&wifi, &bind) {
                comp_found = true;
                break;
            }
        }

        if !comp_found {
            return Some(&bind);
        }
    }

    return None;
}

fn wifis_check_loop(wbs: Arc<WiFiBindServiceShared>, wifi_service: Box<dyn WiFiService + Send>, tx: Sender<SecuriryEvent>) -> () {
    let rt = runtime::Builder::new_current_thread().build().unwrap();
    let mut last_alarm: Option<Instant> = None;

    loop {
        let (passive, active) = rt.block_on(async {
                return (
                    wifi_service.list_wifis().await,
                    wifi_service.list_active_wifis().await
                )
            }
        );

        let binds = wbs.binds.lock().unwrap();

        if let (Ok(passive), Ok(active)) = (passive, active) {
            let mut alarm = false;
            if let Some(bind) = wifis_match_wifi_binds(&passive, &binds.passive_binds) {
                alarm = true;
                if last_alarm.is_none() {
                    last_alarm = Some(Instant::now());
                } else if Instant::now() - last_alarm.unwrap() > wbs.alarm_threshold {
                    let event = events::create_passive_binding_break_event(bind);
                    let _ = tx.send(event);
                    last_alarm = Some(Instant::now());
                }
            }
            if let Some(bind) = wifis_match_wifi_binds(&active, &binds.active_binds) {
                alarm = true;
                if last_alarm.is_none() {
                    last_alarm = Some(Instant::now());
                } else if Instant::now() - last_alarm.unwrap() > wbs.alarm_threshold {
                    let event = events::create_active_binding_break_event(bind);
                    let _ = tx.send(event);
                    last_alarm = Some(Instant::now());
                }
            }

            if !alarm {
                let event = events::create_binds_satisfied_event();
                let _ = tx.send(event);
            }
        } else {
            if last_alarm.is_none() {
                last_alarm = Some(Instant::now());
            } else if Instant::now() - last_alarm.unwrap() > wbs.alarm_threshold {
                let event = events::create_wifis_get_timeout_event();
                let _ = tx.send(event);
                last_alarm = Some(Instant::now());
            }
        }

        let (_guard, wtr) = wbs.cond.wait_timeout(binds, wbs.cooldown).unwrap();

        if !wtr.timed_out() { // We was notified to die
            return;
        }
    }
}

impl WiFiBindService {
    pub fn new(wifi_serivce: Box<dyn WiFiService + Send>, cooldown: Duration, alarm_threshold: Duration) -> (Self, Receiver<SecuriryEvent>) {
        let binds = WiFiBindServiceBinds {
            active_binds: Vec::new(),
            passive_binds: Vec::new(),
        };

        let shared = WiFiBindServiceShared {
            binds: Mutex::new(binds),
            cooldown: cooldown,
            alarm_threshold: alarm_threshold,
            cond: Condvar::new(),
        };

        let shared = Arc::new(shared);
        let shared_clone = Arc::clone(&shared);
    
        let (tx, rx) = mpsc::channel();
        let this = Self {
            shared: shared,
            _thrd: thread::spawn(move || wifis_check_loop(shared_clone, wifi_serivce, tx)),
        };

        return (this, rx);
    }

    fn bind(binds: &mut Vec<WiFiBind>, wifi: WiFiBind) -> Result<(), WiFiBindServiceError> {
        for w in binds.iter() {
            if *w == wifi {
                return Err(WiFiBindServiceError::AlreadyBinded(wifi));
            }
        }

        binds.push(wifi);

        Ok(())
    }

    fn unbind(binds: &mut Vec<WiFiBind>, wifi: WiFiBind) -> Result<(), WiFiBindServiceError> {
        for (i, w) in binds.iter().enumerate() {
            if *w == wifi {
                binds.swap_remove(i);

                if binds.len() <= binds.capacity() / 2 {
                    binds.shrink_to_fit();
                }

                return Ok(());
            }
        }

        Err(WiFiBindServiceError::NotBinded(wifi))
    }

    pub fn passive_bind(&self) -> Vec<WiFiBind> {
        self.shared.binds.lock().unwrap().passive_binds.clone()
    }

    pub fn bind_passive(&mut self, wifi: WiFiBind) -> Result<(), WiFiBindServiceError> {
        Self::bind(&mut self.shared.binds.lock().unwrap().passive_binds, wifi)
    }

    pub fn unbind_passive(&mut self, wifi: WiFiBind) -> Result<(), WiFiBindServiceError> {
        Self::unbind(&mut self.shared.binds.lock().unwrap().passive_binds, wifi)
    }

    pub fn active_binds(&self) -> Vec<WiFiBind> {
        self.shared.binds.lock().unwrap().active_binds.clone()
    }

    pub fn bind_active(&mut self, wifi: WiFiBind) -> Result<(), WiFiBindServiceError> {
        Self::bind(&mut self.shared.binds.lock().unwrap().active_binds, wifi)
    }

    pub fn unbind_active(&mut self, wifi: WiFiBind) -> Result<(), WiFiBindServiceError> {
        Self::unbind(&mut self.shared.binds.lock().unwrap().active_binds, wifi)
    }

    pub fn cooldown(&self) -> Duration {
        self.shared.cooldown
    }

    pub fn alarm_threshold(&self) -> Duration {
        self.shared.alarm_threshold
    }
}

impl Drop for WiFiBindService {
    fn drop(&mut self) {
        self.shared.cond.notify_all();
    }
}
