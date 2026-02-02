use crate::security::SecuriryEvent;

pub trait Condition {
    fn check(&self, event: &SecuriryEvent) -> bool;
}

pub mod logical;
pub use logical::NotCondition;
pub use logical::AndCondition;
pub use logical::OrCondition;
