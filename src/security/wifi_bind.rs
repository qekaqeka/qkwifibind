use std::fmt::Display;
use std::thread::{self, JoinHandle};
use std::time::Duration;
use tokio::runtime;
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Mutex, Arc, Condvar};

use super::SecuriryEvent;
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

struct WiFiBindServiceShared {
    active_binds: Vec<WiFiBind>,
    passive_binds: Vec<WiFiBind>,
    cooldown: Duration,
    mtx: Mutex<()>,
    cond: Condvar,
}

pub struct WiFiBindService {
    shared: Arc<WiFiBindServiceShared>,
    _thrd: JoinHandle<()>,
}

fn wifi_match_wifi_bind(wifi: &WiFi, bind: &WiFiBind) -> bool {
    bind.ssid.as_ref().is_none_or(|s| s == wifi.ssid()) &&
        bind.bssid.as_ref().is_none_or(|b| b == wifi.bssid())
}

fn wifis_match_wifi_binds<'a>(wifis: &[WiFi], binds: &'a [WiFiBind]) -> Option<&'a WiFiBind> {
    for bind in binds {
        let mut wifi_found = false;
        for wifi in wifis {
            if wifi_match_wifi_bind(&wifi, &bind) {
                wifi_found = true;
                break;
            }
        }

        if !wifi_found {
            return Some(&bind);
        }
    }

    return None;
}

fn wifis_check_loop(wbs: Arc<WiFiBindServiceShared>, wifi_service: Box<dyn WiFiService + Send>, tx: Sender<SecuriryEvent>) -> () {
    let rt = runtime::Builder::new_current_thread().build().unwrap();

    loop {
        let data_future = async {
            tokio::try_join!(wifi_service.list_wifis(), wifi_service.list_active_wifis())
        };

        let res =  rt.block_on(data_future);

        if let Ok((passive, active)) = res {
            let mut ok = true;
            if let Some(bad_bind) = wifis_match_wifi_binds(&passive, &wbs.passive_binds) {
                let event = events::create_passive_binding_break_event(bad_bind);
                let _ = tx.send(event);
                ok = false;
            }
            if let Some(bad_bind) = wifis_match_wifi_binds(&active, &wbs.active_binds) {
                let event = events::create_active_binding_break_event(bad_bind);
                let _ = tx.send(event);
                ok = false;
            }
            
            if ok {
                let event = events::create_binds_satisfied_event();
                let _ = tx.send(event);
            }
        } else {
            let event = events::create_wifis_get_timeout_event();
            let _ = tx.send(event); 
        }

        let (_guard, wtr) = wbs.cond.wait_timeout(wbs.mtx.lock().unwrap(), wbs.cooldown).unwrap();

        if !wtr.timed_out() { // We was notified to die
            return;
        }
    }
}

impl WiFiBindService {
    pub fn new(wifi_serivce: Box<dyn WiFiService + Send>,
        cooldown: Duration,
        active_binds: Vec<WiFiBind>,
        passive_binds: Vec<WiFiBind>,
    ) -> (Self, Receiver<SecuriryEvent>) {

        let shared = WiFiBindServiceShared {
            active_binds: active_binds,
            passive_binds: passive_binds,
            cooldown: cooldown,
            cond: Condvar::new(),
            mtx: Mutex::new(()),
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

    pub fn cooldown(&self) -> Duration {
        self.shared.cooldown
    }

    pub fn passive_binds(&self) -> &Vec<WiFiBind> {
        &self.shared.passive_binds
    }

    pub fn active_binds(&self) -> &Vec<WiFiBind> {
        &self.shared.active_binds
    }
}

impl Drop for WiFiBindService {
    fn drop(&mut self) {
        self.shared.cond.notify_all();
    }
}
