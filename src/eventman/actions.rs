use std::error::Error as StdError;
use crate::macro_utils::multiline_attr;

pub trait Action {
    fn run(&self) -> Result<(), Box<dyn StdError>>;
}

pub mod group;
pub use group::GroupAction;

multiline_attr! {
    #![cfg(feature = "sound_alarm")]
    pub mod sound_alarm;
    pub use sound_alarm::SoundAlarmAction;
}
