use std::time::{Duration, Instant};


pub struct ThresholdHelper {
    threshold: Duration,
    last_check: Option<Instant>,
}

impl ThresholdHelper {
    pub fn new(threshold: Duration) -> Self {
        Self {
            threshold: threshold,
            last_check: None,
        }
    }

    pub fn reset(&mut self) {
        self.last_check = None;
    }

    pub fn check(&mut self) -> bool {
        if let Some(last_check_inst) = &self.last_check {
            if Instant::now() - *last_check_inst >= self.threshold {
                true
            } else {
                false
            }
        } else {
            self.last_check = Some(Instant::now());
            false
        }
    }

    pub fn check_reinstall(&mut self) -> bool {
        if self.check() {
            self.last_check = Some(Instant::now());
            true
        } else {
            false
        }
    }

    pub fn check_reset(&mut self) -> bool {
        if self.check() {
            self.last_check = None;
            true
        } else {
            false
        }
    }
}
