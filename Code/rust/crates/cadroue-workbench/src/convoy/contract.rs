use alloc::{collections::BTreeMap, string::String, vec::Vec};

use cadroue_application::mintage::MintageEntrance;
use cadroue_application::wayfinder::WayfinderEntrance;

use crate::covey::contract::{CoveyEvaluation, CoveySession};
use crate::formulary::contract::FormularySession;
use crate::lading::contract::{LadingRack, LadingRelayLevel};
use crate::quire::contract::QuireSession;
use crate::sortie::contract::{
    SortieGesture, SortieRefusal, SortieSession, SortieStartState, SortieWakePort,
    SortieWorkReceipt,
};

#[derive(Default)]
pub struct ConvoyPlan {
    pub convoy_plan_tabs: Vec<[u8; 16]>,
    pub convoy_plan_map: BTreeMap<([u8; 16], [u8; 16]), Result<CoveyEvaluation, SortieRefusal>>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ConvoyTraceEvent {
    ConvoyTraceSkip {
        convoy_event_name: String,
        convoy_event_count: usize,
        convoy_event_total: usize,
    },
    ConvoyTraceRefusal {
        convoy_event_tab: [u8; 16],
        convoy_event_detail: String,
    },
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ConvoyRelayTrace {
    pub convoy_trace_level: LadingRelayLevel,
    pub convoy_trace_event: ConvoyTraceEvent,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct ConvoyRunResult {
    pub convoy_run_count: usize,
    pub convoy_run_trace: Vec<ConvoyRelayTrace>,
}

pub struct ConvoyRack<'convoy> {
    pub convoy_quire: &'convoy QuireSession,
    pub convoy_lading: &'convoy LadingRack,
    pub convoy_covey: &'convoy CoveySession,
    pub convoy_sortie: &'convoy SortieSession,
    pub convoy_formulary: Option<&'convoy FormularySession>,
}

pub trait ConvoyContract {
    fn convoy_cohort_run(
        &self,
        convoy_rack: &ConvoyRack<'_>,
        convoy_anchor: ([u8; 16], [u8; 16]),
        convoy_evaluation: Result<CoveyEvaluation, SortieRefusal>,
    ) -> ConvoyRunResult;

    fn convoy_action_start(
        &self,
        convoy_rack: &ConvoyRack<'_>,
        wayfinder_entrance: &WayfinderEntrance,
        mintage_entrance: &MintageEntrance,
        convoy_tab: [u8; 16],
        convoy_title: &str,
        convoy_gesture: SortieGesture,
    ) -> Result<SortieWorkReceipt, SortieRefusal>;

    fn convoy_totality_start(
        &self,
        convoy_context: (
            &QuireSession,
            &LadingRack,
            &CoveySession,
            &FormularySession,
            &WayfinderEntrance,
            &MintageEntrance,
        ),
        sortie_session: &mut SortieSession,
        convoy_tab: [u8; 16],
        convoy_title: &str,
        sortie_wake: Option<SortieWakePort>,
    ) -> Result<SortieStartState, SortieRefusal>;

    fn convoy_tabs_sync(
        &self,
        quire_session: &QuireSession,
        lading_rack: &LadingRack,
        covey_session: &mut CoveySession,
        sortie_session: &SortieSession,
    ) -> ConvoyPlan;

    fn convoy_drain_clear(
        &self,
        quire_session: &QuireSession,
        lading_rack: &LadingRack,
        covey_session: &mut CoveySession,
        wayfinder_entrance: &WayfinderEntrance,
        convoy_drain: &[([u8; 16], Vec<String>)],
    ) -> Vec<[u8; 16]>;
}
