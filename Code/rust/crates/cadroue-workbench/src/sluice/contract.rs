use alloc::{string::String, vec::Vec};

use cadroue_application::wayfinder::WayfinderEntrance;

use crate::imprimatur::contract::ImprimaturState;
use crate::lading::contract::{LadingRack, LadingRelayLevel};
use crate::quire::contract::QuireSession;
use crate::sortie::contract::SortieSession;
use crate::weir::contract::WeirSession;

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum SluiceTraceEvent {
    SluiceTraceFault {
        sluice_event_pattern: String,
        sluice_event_message: String,
    },
    SluiceTraceCycle {
        sluice_event_name: String,
    },
    SluiceTraceDelivery {
        sluice_event_name: String,
        sluice_event_tab: [u8; 16],
    },
    SluiceTraceRemoval {
        sluice_event_count: usize,
        sluice_event_tab: [u8; 16],
    },
    SluiceTraceRemainder {
        sluice_event_count: usize,
    },
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SluiceRelayTrace {
    pub sluice_trace_level: LadingRelayLevel,
    pub sluice_trace_event: SluiceTraceEvent,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SluiceRelayArrival {
    pub sluice_arrival_tab: [u8; 16],
    pub sluice_arrival_batch: [u8; 16],
    pub sluice_arrival_path: String,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct SluiceRelaySummary {
    pub sluice_summary_count: usize,
    pub sluice_summary_remainder: usize,
    pub sluice_summary_total: usize,
    pub sluice_summary_fault: usize,
    pub sluice_summary_cycle: usize,
    pub sluice_summary_trace: Vec<SluiceRelayTrace>,
    pub sluice_summary_arrival: Vec<SluiceRelayArrival>,
}

pub struct SluiceRack<'sluice> {
    pub sluice_quire: &'sluice QuireSession,
    pub sluice_lading: &'sluice mut LadingRack,
    pub sluice_weir: &'sluice WeirSession,
    pub sluice_sortie: &'sluice SortieSession,
    pub sluice_imprimatur: &'sluice mut ImprimaturState,
    pub wayfinder_entrance: &'sluice WayfinderEntrance,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct SluiceIntake {
    pub sluice_intake_emptying: bool,
}

pub trait SluiceContract {
    fn sluice_arrival_run(
        &self,
        sluice_rack: &mut SluiceRack<'_>,
        sluice_arrival: &SluiceRelayArrival,
        sluice_intake: &SluiceIntake,
    ) -> SluiceRelaySummary;

    fn sluice_channel_run(
        &self,
        sluice_rack: &mut SluiceRack<'_>,
        sluice_source: [u8; 16],
        sluice_items: &[(&str, [u8; 16])],
        sluice_intake: &SluiceIntake,
    ) -> SluiceRelaySummary;
}
