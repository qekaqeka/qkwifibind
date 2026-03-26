use std::cell::Cell;
use std::time::Duration;
use std::time::SystemTime;

use super::Condition;
use super::Event;

pub struct ThresholdCondition {
    last_triger: Cell<Option<SystemTime>>,
    threshold: Duration,
}

impl ThresholdCondition {
    pub fn new(threshold: Duration) -> Self {
        Self {
            last_triger: Cell::new(None),
            threshold: threshold,
        }
    }
}

impl Condition for ThresholdCondition {
    fn check(&self, event: &Event) -> bool {
        if let Some(last) = self.last_triger.replace(Some(event.timestamp().to_owned())) { 
            if let Ok(diff) = event.timestamp().duration_since(last) {
                if diff > self.threshold {
                    return true;
                }
            } else {
                // System time could be changed, we simply ignore this situation because it's a
                // user choice to disturb this programm logic
            }
        }

        return false;
    }
}

pub struct CountCondition {
    count: 
}
