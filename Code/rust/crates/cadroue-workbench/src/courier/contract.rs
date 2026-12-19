use alloc::{
    collections::{BTreeMap, BTreeSet},
    string::String,
    vec::Vec,
};

use cadroue_application::wayfinder::WayfinderEntrance;

use crate::convoy::contract::ConvoyTraceEvent;
use crate::covey::contract::CoveySession;
use crate::formulary::contract::FormularySession;
use crate::imprimatur::contract::ImprimaturState;
use crate::itinerary::contract::ItinerarySession;
use crate::lading::contract::{LadingRack, LadingRelayEvent, LadingRelayLevel};
use crate::quire::contract::QuireSession;
use crate::sluice::contract::SluiceTraceEvent;
use crate::sortie::contract::{SortieChain, SortieRelayItem, SortieSession};
use crate::weir::contract::WeirSession;

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CourierRelayArrival {
    pub courier_arrival_tab: [u8; 16],
    pub courier_arrival_batch: [u8; 16],
    pub courier_arrival_path: String,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum CourierTraceEvent {
    CourierTraceFault {
        courier_event_pattern: String,
        courier_event_message: String,
    },
    CourierTraceAddition {
        courier_event_name: String,
        courier_event_tab: [u8; 16],
    },
    CourierTraceTakeover {
        courier_event_name: String,
        courier_event_tab: [u8; 16],
    },
    CourierTraceConflict {
        courier_event_name: String,
        courier_event_tab: [u8; 16],
    },
    CourierTraceRejection {
        courier_event_name: String,
    },
    CourierTraceAbsence {
        courier_event_name: String,
    },
    CourierTraceCycle {
        courier_event_tab: [u8; 16],
    },
    CourierTraceRespite {
        courier_event_tab: [u8; 16],
    },
    CourierTraceHold {
        courier_event_name: String,
        courier_event_tab: [u8; 16],
    },
    CourierTraceDrop {
        courier_event_name: String,
        courier_event_tab: [u8; 16],
    },
    CourierTraceOmission {
        courier_event_name: String,
    },
    CourierTraceStorage {
        courier_event_detail: String,
    },
    CourierTraceStage {
        courier_event_detail: String,
    },
    CourierTraceChannel(SluiceTraceEvent),
    CourierTraceCombination(ConvoyTraceEvent),
    CourierTraceIntake(LadingRelayEvent),
    CourierTraceDeletion {
        courier_event_detail: String,
    },
    CourierTraceReading {
        courier_event_detail: String,
    },
    CourierTraceCompletion {
        courier_event_name: String,
    },
    CourierTraceUnavailability {
        courier_event_name: String,
    },
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CourierRelayTrace {
    pub courier_trace_level: LadingRelayLevel,
    pub courier_trace_event: CourierTraceEvent,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct CourierRelaySummary {
    pub courier_summary_count: usize,
    pub courier_summary_addition: usize,
    pub courier_summary_trace: Vec<CourierRelayTrace>,
    pub courier_summary_arrival: Vec<CourierRelayArrival>,
    pub courier_summary_tabs: Vec<[u8; 16]>,
}

pub struct CourierRack<'courier> {
    pub courier_quire: &'courier QuireSession,
    pub courier_lading: &'courier mut LadingRack,
    pub courier_weir: &'courier WeirSession,
    pub courier_sortie: &'courier SortieSession,
    pub courier_covey: &'courier mut CoveySession,
    pub courier_itinerary: &'courier ItinerarySession,
    pub courier_imprimatur: &'courier mut ImprimaturState,
    pub courier_formulary: Option<&'courier FormularySession>,
}

pub struct CourierRelayComposition<'courier> {
    pub courier_relay_host: i32,
    pub courier_relay_stamp: i64,
    pub courier_relay_emptying: bool,
    pub courier_relay_path: &'courier WayfinderEntrance,
}

pub trait CourierContract {
    fn courier_arrival_run(
        &self,
        courier_rack: &mut CourierRack<'_>,
        courier_arrival: &CourierRelayArrival,
        courier_relay: &CourierRelayComposition<'_>,
    ) -> CourierRelaySummary;

    #[expect(
        clippy::too_many_arguments,
        reason = "advances one tracked stage with the loaded chains and visited set"
    )]
    fn courier_stage_run(
        &self,
        courier_rack: &mut CourierRack<'_>,
        courier_item: &SortieRelayItem,
        courier_source: (&[SortieRelayItem], &CourierRelayComposition<'_>),
        courier_chains: &mut BTreeMap<[u8; 16], Option<SortieChain>>,
        courier_table: &mut BTreeSet<[u8; 16]>,
        courier_summary: &mut CourierRelaySummary,
    ) -> bool;

    fn courier_deferred_run(
        &self,
        courier_context: (&ItinerarySession, &LadingRack, &SortieSession),
        courier_source: (&[SortieRelayItem], &CourierRelayComposition<'_>),
        courier_chains: &mut BTreeMap<[u8; 16], Option<SortieChain>>,
        courier_summary: &mut CourierRelaySummary,
    );

    fn courier_seal_run(
        &self,
        courier_rack: &mut CourierRack<'_>,
        courier_source: (&[SortieRelayItem], &CourierRelayComposition<'_>),
        courier_chains: &BTreeMap<[u8; 16], Option<SortieChain>>,
        courier_summary: &mut CourierRelaySummary,
    );
}
