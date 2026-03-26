pub mod actions;
pub mod conditions;
pub mod rules;
pub mod events;

use std::{sync::{Arc, atomic::{AtomicBool, Ordering}, mpsc::Receiver}, thread::{self, JoinHandle}, time::Duration};

use rules::Rule;
use events::Event;

struct EventManagerShared {
    rules: Vec<Rule>,
    exit: AtomicBool,
}

pub struct EventManager {
    shared: Arc<EventManagerShared>,
    _thrd: JoinHandle<()>,
}

const EVENTMAN_MAX_WAIT: Duration = Duration::new(5, 0);

fn event_handle_loop(shared: Arc<EventManagerShared>, events_rx: Receiver<Event>) {
    loop {
        let res = events_rx.recv_timeout(EVENTMAN_MAX_WAIT);

        if shared.exit.load(Ordering::Relaxed) {
            return;
        }

        if let Ok(event) = res {
            println!("{}", event);
            for rule in shared.rules.iter() {
                if let Err(err) = rule.apply(&event) {
                    println!("{}", err);
                }
            }
        }
    }
}

impl EventManager {
    pub fn new(rules: Vec<Rule>, events_rx: Receiver<Event>) -> Self {
        let shared = EventManagerShared {
            rules: rules,
            exit: AtomicBool::new(false),
        };

        let shared = Arc::new(shared);
        let shared2 = Arc::clone(&shared);

        Self {
            shared: shared,
            _thrd: thread::spawn(move || event_handle_loop(shared2, events_rx))
        }
    }

    pub fn rules(&self) -> &Vec<Rule> {
        &self.shared.rules
    }
}

impl Drop for EventManager {
    fn drop(&mut self) {
        self.shared.exit.store(true, Ordering::Relaxed);
    }
}
