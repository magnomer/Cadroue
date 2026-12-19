mod contract;
mod effect;

use crate::waybill::contract::{ColoristEffects, ColoristIntent};

pub(super) use self::contract::ColoristContract;

pub(super) struct ColoristEntrance;

impl ColoristContract for ColoristEntrance {
    fn colorist_intent_resolve(colorist_intent: &ColoristIntent) -> ColoristEffects {
        effect::colorist_intent_resolve(colorist_intent)
    }
}
