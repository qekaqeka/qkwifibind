use std::fmt::Display;
use std::error::Error as StdError;

use super::Action;

pub struct GroupAction {
    inner_actions: Vec<Box<dyn Action>>,
}

impl GroupAction {
    pub fn new(actions: Vec<Box<dyn Action>>) -> Self {
        Self {
            inner_actions: actions,
        }
    }

    pub fn inner_actions(&self) -> &Vec<Box<dyn Action>> {
        &self.inner_actions
    }
}

#[derive(Debug)]
pub enum Error {
    InnerActionError(usize, Box<dyn StdError>),
}

impl Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InnerActionError(index, err) => 
                write!(f, "Action with index {} returned an error: {}", index, err)
        }
    }
}

impl StdError for Error{}

impl Action for GroupAction {
    fn run(&self) -> Result<(), Box<dyn StdError>> {
        for action in self.inner_actions.iter() {
            if let Err(err) = action.run() {
                return Err(err);
            }
        }

        Ok(())
    }
}
