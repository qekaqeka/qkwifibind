use std::{fmt::Display, time::SystemTime};
use std::fmt::Debug;

use chrono::{DateTime, Local};

pub struct Event {
    id: String,
    description: String,
    timestamp: SystemTime,
}

impl Event {
    pub fn new(id: String, description: String) -> Self {
        Self {
            id: id,
            description: description,
            timestamp: SystemTime::now()
        }
    }

    pub fn id(&self) -> &String {
        &self.id
    }
    pub fn description(&self) -> &String {
        &self.description
    }
    pub fn timestamp(&self) -> &SystemTime {
        &self.timestamp
    }
}

impl Display for Event {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let dt: DateTime<Local> = (*self.timestamp()).into();
        write!(f, "[{}] {}: {}", dt.format("%F %T"), self.id(), self.description())
    }
}

impl Debug for Event {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self)
    }
}
