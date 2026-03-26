use super::events::Event;

pub trait Condition {
    fn check(&self, event: &Event) -> bool;
}

pub mod logical;
pub use logical::NotCondition;
pub use logical::AndCondition;
pub use logical::OrCondition;

pub mod event_based;
pub use event_based::EventIdCondition;

pub mod misc;
