mod sortie_chain;
mod sortie_work;

use alloc::{string::String, sync::Arc, vec::Vec};

use cadroue_application::supply::ApplicationSupply;

use crate::cantle::contract::CantleHistory;
use crate::formulary::contract::FormularySession;
use crate::itinerary::contract::{ItineraryAudioRetention, ItinerarySession};
use crate::lading::contract::LadingSnapshot;
use crate::quire::contract::{QuireKind, QuireSession};
use crate::regimen::contract::RegimenSession;
use crate::salve::contract::SalveSession;

pub use self::sortie_chain::{
    SortieChain, SortieChainInput, SortieChainKind, SortieChainNaming, SortieChainRule,
    SortieChainStage, SortieRelayItem, SortieRelayOrder, SortieRelayRoutes, SortieStageResult,
};

pub use self::sortie_work::{
    SortieCohortOrder, SortiePendingNotice, SortieReceiptState, SortieRowStatus,
    SortieStartRefusal, SortieStartState, SortieTrack, SortieWakePort, SortieWorkEnding,
    SortieWorkPage, SortieWorkReceipt, SortieWorkRow, SortieWorkSummary,
};
pub use crate::sortie::session::{SortieDrain, SortieSession};

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum SortieKind {
    #[default]
    SortieKindDivision,
    SortieKindEdit,
    SortieKindFix,
    SortieKindAudio,
    SortieKindConversion,
    SortieKindCombination,
}

pub const SORTIE_FINISH_TARGET: [u8; 16] = [
    0x00, 0x00, 0xed, 0xfe, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x0f, 0xff, 0xf0,
];

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum SortieTarget {
    #[default]
    SortieTargetAbsence,
    SortieTargetEnding,
    SortieTargetTab([u8; 16]),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SortieGesture {
    SortieGestureList,
    SortieGestureTotality,
    SortieGestureExecution,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct SortieView {
    pub sortie_view_target: SortieTarget,
    pub sortie_view_automation: bool,
    pub sortie_view_ending: bool,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SortieOption {
    pub sortie_option_target: SortieTarget,
    pub sortie_option_kind: Option<QuireKind>,
    pub sortie_option_ordinal: Option<u32>,
    pub sortie_option_name: Option<String>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SortieFace {
    pub sortie_face_options: Vec<SortieOption>,
    pub sortie_face_target: SortieTarget,
    pub sortie_face_automation: bool,
    pub sortie_face_visibility: bool,
    pub sortie_auto_visibility: bool,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SortieReason {
    SortieReasonAbsence,
    SortieReasonIncompatibility,
    SortieReasonIdentifier,
    SortieReasonCycle,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SortieRefusal {
    SortieRefusalIdentifier,
    SortieRefusalSource,
    SortieRefusalVacancy,
    SortieRefusalAbsence,
    SortieRefusalIncompatibility,
    SortieRefusalDestination,
    SortieRefusalEmptiness,
    SortieRefusalRestriction,
    SortieRefusalUnavailability,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SortieCohortMember {
    pub sortie_member_path: String,
    pub sortie_member_batch: [u8; 16],
    pub sortie_member_seal: bool,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SortieCohortGroup {
    pub sortie_group_name: String,
    pub sortie_group_batch: [u8; 16],
    pub sortie_group_members: Vec<SortieCohortMember>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SortieSkip {
    SortieSkipSeal,
    SortieSkipAbsence,
    SortieSkipSibling,
}

pub struct SortieAction<'sortie> {
    pub sortie_tab: [u8; 16],
    pub sortie_kind: Option<QuireKind>,
    pub sortie_title: &'sortie str,
}

pub struct SortieRack<'sortie> {
    pub sortie_source: Option<&'sortie str>,
    pub sortie_cantle: Option<&'sortie CantleHistory>,
    pub sortie_regimen: &'sortie RegimenSession,
    pub sortie_itinerary: &'sortie ItinerarySession,
    pub sortie_salve: Option<&'sortie SalveSession>,
}

pub trait SortieContract {
    fn sortie_action_start(
        &self,
        sortie: &SortieSession,
        formulary: &FormularySession,
        sortie_action: SortieAction<'_>,
        sortie_rack: SortieRack<'_>,
        sortie_gesture: SortieGesture,
        sortie_tracks: Option<Vec<SortieTrack>>,
        sortie_sources: &LadingSnapshot,
    ) -> Result<usize, SortieRefusal>;

    fn sortie_totality_start(
        &self,
        sortie_action: SortieAction<'_>,
        sortie_source: Option<String>,
        sortie_tracks: Option<Vec<SortieTrack>>,
        sortie_sources: LadingSnapshot,
        sortie_session: &mut SortieSession,
        formulary_session: &FormularySession,
        sortie_wake: Option<SortieWakePort>,
    ) -> Result<SortieStartState, SortieRefusal>;

    fn sortie_group_start(
        &self,
        sortie_action: SortieAction<'_>,
        sortie_groups: Vec<SortieCohortGroup>,
        sortie_session: &mut SortieSession,
        formulary_session: &FormularySession,
        sortie_wake: Option<SortieWakePort>,
    ) -> Result<SortieStartState, SortieRefusal>;

    fn sortie_cohort_finish(
        &self,
        sortie: &mut SortieSession,
        sortie_tab: [u8; 16],
        sortie_receipt: SortieWorkReceipt,
    ) -> usize;
    fn sortie_totality_finish(
        &self,
        sortie_session: &mut SortieSession,
        sortie_tab: [u8; 16],
        sortie_serial: u64,
        sortie_receipt: SortieWorkReceipt,
    );

    fn sortie_receipt_read(
        &self,
        sortie_session: &SortieSession,
        sortie_serial: u64,
        sortie_page: u64,
    ) -> Result<SortieReceiptState, SortieRefusal>;

    fn sortie_notices_remove(&self, sortie_session: &mut SortieSession)
    -> Vec<SortiePendingNotice>;

    fn sortie_drain_remove(&self, sortie_session: &mut SortieSession) -> SortieDrain;

    fn sortie_drain_run(&self, sortie_drain: SortieDrain);

    fn sortie_create(&self, sortie_supply: Arc<ApplicationSupply>) -> SortieSession;

    fn sortie_view_read(
        &self,
        sortie_session: &SortieSession,
        sortie_tab: [u8; 16],
    ) -> Result<SortieView, SortieRefusal>;

    fn sortie_face_read(
        &self,
        sortie_session: &SortieSession,
        quire_session: &QuireSession,
        sortie_tab: [u8; 16],
    ) -> Result<SortieFace, SortieReason>;

    fn sortie_preview_read(
        &self,
        sortie_session: &SortieSession,
        regimen_session: &RegimenSession,
        itinerary_session: &ItinerarySession,
        sortie_tab: [u8; 16],
    ) -> (String, String);

    fn sortie_target_select(
        &self,
        sortie_session: &mut SortieSession,
        quire_session: &QuireSession,
        sortie_tab: [u8; 16],
        sortie_target: SortieTarget,
    ) -> Result<bool, SortieReason>;

    fn sortie_automation_set(
        &self,
        sortie_session: &mut SortieSession,
        quire_session: &QuireSession,
        sortie_tab: [u8; 16],
        sortie_automation: bool,
    ) -> Result<bool, SortieReason>;

    fn sortie_tab_clear(&self, sortie_session: &mut SortieSession, sortie_tab: [u8; 16]);

    fn sortie_cohort_start(
        &self,
        sortie_session: &SortieSession,
        formulary_session: &FormularySession,
        sortie_order: &SortieCohortOrder<'_>,
    ) -> Result<SortieWorkReceipt, SortieRefusal>;

    fn sortie_route_read(
        &self,
        sortie_session: &SortieSession,
    ) -> Vec<([u8; 16], SortieTarget, bool)>;

    fn sortie_chain_load(
        &self,
        sortie_session: &SortieSession,
        sortie_batch: [u8; 16],
    ) -> Result<Option<SortieChain>, String>;

    fn sortie_chain_save(
        &self,
        sortie_session: &SortieSession,
        sortie_chain: &SortieChain,
    ) -> Result<(), String>;

    fn sortie_chain_delete(
        &self,
        sortie_session: &SortieSession,
        sortie_batch: [u8; 16],
    ) -> Result<(), String>;

    fn sortie_stage_run(
        &self,
        sortie_session: &SortieSession,
        sortie_delivery: (&SortieChainStage, [u8; 16], &[String]),
        formulary_session: Option<(&FormularySession, [u8; 16])>,
        sortie_retention: &ItineraryAudioRetention,
    ) -> SortieStageResult;
}
