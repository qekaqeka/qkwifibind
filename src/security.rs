use std::{fmt::Display, time::SystemTime};
use std::fmt::Debug;

use chrono::{DateTime, offset::Utc};

pub struct SecuriryEvent {
    id: String,
    description: String,
    timestamp: SystemTime,
}

impl SecuriryEvent {
    fn new(id: String, description: String) -> Self {
        Self {
            id: id,
            description: description,
            timestamp: SystemTime::now()
        }
    }

    fn id(&self) -> &String {
        &self.id
    }
    fn description(&self) -> &String {
        &self.description
    }
    fn timestamp(&self) -> &SystemTime {
        &self.timestamp
    }
}

impl Display for SecuriryEvent {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let dt: DateTime<Utc> = (*self.timestamp()).into();
        write!(f, "[{}] {}: {}", dt.format("%F %T"), self.id(), self.description())
    }
}

impl Debug for SecuriryEvent {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self)
    }
}

pub mod wifi_bind;
