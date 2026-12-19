use crate::waybill::contract::{ColoristEffects, ColoristIntent};

pub(in crate::waybill) trait ColoristContract {
    fn colorist_intent_resolve(colorist_intent: &ColoristIntent) -> ColoristEffects;
}
