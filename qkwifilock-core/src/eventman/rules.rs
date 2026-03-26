use std::error::Error as StdError;

use super::actions::Action;
use super::events::Event;
use super::conditions::Condition;

pub struct Rule {
    cond: Box<dyn Condition + Sync + Send>,
    action: Box<dyn Action + Sync + Send>,
}

impl Rule {
    pub fn new(cond: Box<dyn Condition + Sync + Send>, action: Box<dyn Action + Sync + Send>) -> Self {
        Self {
            cond: cond,
            action: action,
        }
    }

    pub fn apply(&self, event: &Event) -> Result<bool, Box<dyn StdError>> {
        if self.cond.check(event) {
            if let Err(err) = self.action.run() {
                Err(err)
            } else {
                Ok(true)
            }
        } else {
            Ok(false)
        }
    }
}
