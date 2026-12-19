pub mod contract;

use crate::preference::contract::{PreferenceContract, PreferenceSnapshot};

pub struct PreferenceEntrance;

impl PreferenceContract for PreferenceEntrance {
    fn preference_default_read() -> PreferenceSnapshot {
        PreferenceSnapshot::default()
    }
}
