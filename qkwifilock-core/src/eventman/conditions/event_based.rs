use super::Condition;
use super::Event;

pub struct EventIdCondition {
    target_id: String,
}

impl EventIdCondition {
    pub fn new(target_id: String) -> Self {
        Self {
            target_id: target_id,
        }
    }
}

impl Condition for EventIdCondition {
    fn check(&self, event: &Event) -> bool {
        self.target_id == *event.id()
    }
}
