mod contract;
mod intent;

use alloc::vec::Vec;
use core::num::NonZeroU32;

use crate::waybill::contract::{AcousticianEntry, AcousticianIntent};

pub(super) use self::contract::AcousticianContract;

pub(super) struct AcousticianEntrance;

impl AcousticianContract for AcousticianEntrance {
    fn acoustician_intent_resolve(
        acoustician_intent: &AcousticianIntent,
        acoustician_sample_rate: Option<NonZeroU32>,
    ) -> Vec<AcousticianEntry> {
        intent::acoustician_intent_resolve(acoustician_intent, acoustician_sample_rate)
    }
}
