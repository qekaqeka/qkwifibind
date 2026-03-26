use super::Condition;
use super::Event;
use std::{error::Error as StdError, fmt::Display};

pub struct NotCondition {
    inner_cond: Box<dyn Condition>,
}

impl NotCondition {
    pub fn new(cond: Box<dyn Condition>) -> Self {
        Self {
            inner_cond: cond,
        }
    }

    pub fn inner_cond(&self) -> &dyn Condition {
        self.inner_cond.as_ref()
    }
}

impl Condition for NotCondition {
    fn check(&self, event: &Event) -> bool {
        !self.inner_cond.check(event)
    }
}

#[derive(Debug)]
pub enum Error {
    EmptyList,
}

impl Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Empty list of conditions")
    }
}

impl StdError for Error {}

pub struct AndCondition {
    inner_conds: Vec<Box<dyn Condition>>,
}

impl AndCondition {
    pub fn try_new(conds: Vec<Box<dyn Condition>>) -> Result<Self, Error> {
        if conds.is_empty() {
            return Err(Error::EmptyList);
        }

        let res= Self {
            inner_conds: conds,
        };

        Ok(res)
    }

    pub fn inner_conds(&self) -> &Vec<Box<dyn Condition>> {
        &self.inner_conds
    }
}

impl Condition for AndCondition {
    fn check(&self, event: &Event) -> bool {
        for cond in self.inner_conds.iter() {
            if !cond.check(event) {
                return false;
            }
        }

        return true;
    }
}

pub struct OrCondition {
    inner_conds: Vec<Box<dyn Condition>>,
}

impl OrCondition {
    pub fn new(conds: Vec<Box<dyn Condition>>) -> Result<Self, Error> {
        if conds.is_empty() {
            return Err(Error::EmptyList);
        }

        let res= Self {
            inner_conds: conds,
        };

        Ok(res)
    }

    pub fn inner_conds(&self) -> &Vec<Box<dyn Condition>> {
        &self.inner_conds
    }
}

impl Condition for OrCondition {
    fn check(&self, event: &Event) -> bool {
        for cond in self.inner_conds.iter() {
            if cond.check(event) {
                return true;
            }
        }

        return false;
    }
}
