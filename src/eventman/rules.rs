use std::error::Error as StdError;

use crate::security::SecuriryEvent;

use super::actions::Action;
use super::conditions::Condition;

pub struct Rule {
    cond: Box<dyn Condition>,
    action: Box<dyn Action>,
}

impl Rule {
    pub fn new(cond: Box<dyn Condition>, action: Box<dyn Action>) -> Self {
        Self {
            cond: cond,
            action: action,
        }
    }

    pub fn apply(&self, event: &SecuriryEvent) -> Result<bool, Box<dyn StdError>> {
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
