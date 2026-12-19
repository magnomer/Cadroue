use alloc::vec::Vec;
use core::num::NonZeroU32;

use crate::waybill::contract::{AcousticianEntry, AcousticianIntent};

pub(in crate::waybill) trait AcousticianContract {
    fn acoustician_intent_resolve(
        acoustician_intent: &AcousticianIntent,
        acoustician_sample_rate: Option<NonZeroU32>,
    ) -> Vec<AcousticianEntry>;
}
