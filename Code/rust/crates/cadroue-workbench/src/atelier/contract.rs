mod types;

use alloc::collections::BTreeMap;
use alloc::string::String;
use alloc::sync::Arc;
use alloc::vec::Vec;

use cadroue_application::subsidiary::SubsidiaryEntrance;
use cadroue_application::supply::ApplicationSupply;

pub use self::types::*;

use crate::blueprint::contract::BlueprintSession;
use crate::cantle::contract::CantleHistory;
use crate::chandler::contract::ChandlerSession;
use crate::concordance::contract::ConcordanceSession;
use crate::covey::contract::CoveySession;
use crate::diary::contract::DiarySession;
use crate::diorama::contract::DioramaSession;
use crate::footage::contract::{FootageCounter, FootageSession};
use crate::foreman::contract::ForemanSession;
use crate::formulary::contract::FormularySession;
use crate::headcount::contract::{HeadcountRack, HeadcountRefusal};
use crate::imprimatur::contract::ImprimaturState;
use crate::itinerary::contract::ItinerarySession;
use crate::lading::contract::{LadingRack, LadingReading, LadingRefusal};
use crate::milestone::contract::MilestoneSession;
use crate::preference::contract::{
    PreferenceCommitReading, PreferenceReadingNotice, PreferenceRefusal, PreferenceSession,
    PreferenceStartupStatus,
};
use crate::quire::contract::{QuireKind, QuireRefusal, QuireSession};
use crate::regimen::contract::RegimenSession;
use crate::roundsman::contract::{
    RoundsmanDenial, RoundsmanDrain, RoundsmanReading, RoundsmanSession,
};
use crate::salve::contract::SalveSession;
use crate::seismograph::contract::{SeismographLane, SeismographSession};
use crate::sluice::contract::SluiceRelaySummary;
use crate::sortie::contract::{SortieGesture, SortieRefusal, SortieSession, SortieStartState};
use crate::spectrum::contract::SpectrumSession;
use crate::watchman::contract::WatchmanSession;
use crate::weir::contract::{WeirReason, WeirSession};

pub trait AtelierNoticePort: Send + Sync {
    fn atelier_notice_send(&self, atelier_notice: AtelierNotice);
}

pub struct AtelierSession {
    pub atelier_preference: PreferenceSession,
    pub atelier_spectrum: SpectrumSession,
    pub atelier_chandler: ChandlerSession,
    pub atelier_concordance: ConcordanceSession,
    pub atelier_diary: DiarySession,
    pub atelier_roundsman: Option<RoundsmanSession>,
    pub atelier_foreman: ForemanSession,
    pub atelier_quire: QuireSession,
    pub atelier_cantle: BTreeMap<[u8; 16], CantleHistory>,
    pub atelier_imprimatur: ImprimaturState,
    pub headcount_rack: HeadcountRack,
    pub lading_rack: LadingRack,
    pub atelier_rack: AtelierRack,
    pub covey_session: CoveySession,
    pub weir_session: WeirSession,
    pub diorama_session: DioramaSession,
    pub milestone_session: Option<MilestoneSession>,
    pub salve_session: Option<SalveSession>,
    pub watchman_session: Option<WatchmanSession>,
    pub seismograph_session: Option<SeismographSession>,
    pub(super) atelier_supply: Arc<ApplicationSupply>,
    pub(super) atelier_startup_flag: bool,
    pub(super) atelier_drain_flag: bool,
}

pub struct AtelierRack {
    pub atelier_itinerary: ItinerarySession,
    pub atelier_sortie: SortieSession,
    pub atelier_regimen: RegimenSession,
    pub(super) atelier_stall_list: Vec<([u8; 16], FootageSession)>,
    pub(super) footage_tab_counter: Arc<FootageCounter>,
    pub(super) atelier_subsidiary: SubsidiaryEntrance,
    pub(super) atelier_wake: Option<AtelierWakeRelay>,
    pub formulary_hold: FormularyHold,
}

pub struct FormularyHold {
    pub(super) formulary_session: FormularySession,
    pub(super) formulary_blueprint: Option<BlueprintSession>,
    pub(super) formulary_drain_list: Vec<RoundsmanDrain>,
}

pub trait AtelierContract {
    fn atelier_open(
        &self,
        atelier_gate: Option<Arc<AtelierGate>>,
        atelier_wake: Option<AtelierWakeRelay>,
    ) -> AtelierSession;
    fn atelier_create(&self) -> AtelierCell;
    fn atelier_gate_create(&self, atelier_port: Arc<dyn AtelierNoticePort>) -> AtelierGate;
    fn atelier_gate_send(&self, atelier_gate: &AtelierGate, atelier_notice: AtelierNotice) -> bool;
    fn atelier_deferral_create(&self) -> AtelierDeferral;
    fn sortie_start(
        &self,
        atelier_work: &mut AtelierSession,
        sortie_tab: [u8; 16],
        sortie_title: &str,
        sortie_gesture: SortieGesture,
        atelier_gate: Option<&AtelierGate>,
    ) -> Result<usize, SortieRefusal>;
    fn sortie_totality_start(
        &self,
        atelier_work: &mut AtelierSession,
        sortie_tab: [u8; 16],
        sortie_title: &str,
    ) -> Result<SortieStartState, SortieRefusal>;
    fn atelier_wake_record(&self, atelier_hold: &mut AtelierDeferral, atelier_wake: AtelierWake);
    fn atelier_deferral_run(
        &self,
        atelier_work: &mut AtelierSession,
        atelier_hold: &mut AtelierDeferral,
        atelier_gate: Option<&AtelierGate>,
    ) -> AtelierWakeSummary;
    fn atelier_drain_prepare(
        &self,
        atelier_cell: &AtelierCell,
        atelier_work: &mut AtelierSession,
        atelier_gate: Option<&AtelierGate>,
    ) -> Result<AtelierDrain, AtelierCloseAnswer>;
    fn atelier_drain_run(
        &self,
        atelier_work: &mut AtelierSession,
        atelier_drain: AtelierDrain,
    ) -> AtelierCloseAnswer;
    fn atelier_board_load(
        &self,
        atelier_work: &mut AtelierSession,
        atelier_tab: [u8; 16],
    ) -> Result<(), HeadcountRefusal>;
    fn footage_source_open(
        &self,
        atelier_work: &mut AtelierSession,
        footage_tab: [u8; 16],
        footage_path: String,
    ) -> bool;
    fn footage_source_close(
        &self,
        atelier_work: &mut AtelierSession,
        footage_tab: [u8; 16],
        atelier_gate: Option<&AtelierGate>,
    ) -> bool;
    fn atelier_tab_add(
        &self,
        atelier_work: &mut AtelierSession,
        atelier_kind: QuireKind,
    ) -> Result<[u8; 16], QuireRefusal>;
    fn atelier_stall_remove(
        &self,
        atelier_work: &mut AtelierSession,
        atelier_tab: [u8; 16],
    ) -> Result<(), QuireRefusal>;
    fn atelier_stall_release(&self, atelier_work: &mut AtelierSession, atelier_tab: [u8; 16]);
    fn atelier_stall_add(
        &self,
        atelier_work: &mut AtelierSession,
        atelier_tab: [u8; 16],
        atelier_kind: QuireKind,
    );
    fn atelier_tab_clear(
        &self,
        atelier_work: &mut AtelierSession,
        atelier_gate: Option<&AtelierGate>,
    ) -> bool;
    fn lading_add(
        &self,
        atelier_work: &mut AtelierSession,
        lading_tab: [u8; 16],
        lading_paths: &[String],
        atelier_gate: Option<&AtelierGate>,
    ) -> Result<Option<(LadingReading, bool)>, LadingRefusal>;
    fn lading_remove(
        &self,
        atelier_work: &mut AtelierSession,
        lading_tab: [u8; 16],
        lading_numbers: &[u64],
        atelier_gate: Option<&AtelierGate>,
    ) -> Result<Option<LadingReading>, LadingRefusal>;
    fn lading_clear(
        &self,
        atelier_work: &mut AtelierSession,
        lading_tab: [u8; 16],
        atelier_gate: Option<&AtelierGate>,
    ) -> Result<Option<LadingReading>, LadingRefusal>;
    fn atelier_stall_find(
        &self,
        atelier_rack: &AtelierRack,
        footage_opening: u64,
    ) -> Option<[u8; 16]>;
    fn atelier_stall_read<'rack>(
        &self,
        atelier_rack: &'rack AtelierRack,
        atelier_tab: [u8; 16],
    ) -> Option<&'rack FootageSession>;
    fn atelier_hold_read<'hold>(
        &self,
        formulary_hold: &'hold FormularyHold,
    ) -> (&'hold FormularySession, Option<&'hold BlueprintSession>);
    fn atelier_hold_seek<'hold>(
        &self,
        formulary_hold: &'hold mut FormularyHold,
    ) -> (
        &'hold mut FormularySession,
        Option<&'hold mut BlueprintSession>,
    );
    fn atelier_hold_record(
        &self,
        formulary_hold: &mut FormularyHold,
        formulary_drain: RoundsmanDrain,
    );
    fn atelier_opening_read(
        &self,
        atelier_rack: &AtelierRack,
        atelier_tab: [u8; 16],
    ) -> Option<u64>;
    fn atelier_track_read(
        &self,
        atelier_work: &AtelierSession,
        atelier_tab: [u8; 16],
    ) -> Result<AtelierTrackReading, AtelierRefusal>;
    fn atelier_track_set(
        &self,
        atelier_work: &mut AtelierSession,
        atelier_tab: [u8; 16],
        atelier_track_opening: u64,
        atelier_track_index: u32,
        atelier_track_selection: bool,
    ) -> Result<AtelierTrackAnswer, AtelierRefusal>;
    fn atelier_track_reset(
        &self,
        atelier_work: &mut AtelierSession,
        atelier_tab: [u8; 16],
        atelier_track_opening: u64,
    ) -> Result<AtelierTrackAnswer, AtelierRefusal>;
    fn atelier_startup_run(
        &self,
        atelier_work: &mut AtelierSession,
    ) -> Result<PreferenceStartupStatus, PreferenceRefusal>;
    fn atelier_notice_remove(
        &self,
        atelier_work: &mut AtelierSession,
    ) -> Vec<PreferenceReadingNotice>;
    fn atelier_startup_send(
        &self,
        atelier_work: &mut AtelierSession,
        preference_status: &PreferenceStartupStatus,
        atelier_gate: Option<&AtelierGate>,
    ) -> bool;
    fn seismograph_start(
        &self,
        atelier_work: &mut AtelierSession,
        seismograph_tab: [u8; 16],
        seismograph_lane: SeismographLane,
        atelier_gate: Option<&AtelierGate>,
    ) -> bool;
    fn atelier_channel_run(
        &self,
        atelier_work: &mut AtelierSession,
        atelier_tab: [u8; 16],
        atelier_gesture: SortieGesture,
        atelier_gate: Option<&AtelierGate>,
    ) -> Result<SluiceRelaySummary, WeirReason>;
    fn roundsman_open(
        &self,
        atelier_work: &mut AtelierSession,
        roundsman_folder: &str,
    ) -> Result<Option<RoundsmanReading>, RoundsmanDenial>;
    fn roundsman_check(
        &self,
        atelier_work: &mut AtelierSession,
        roundsman_folder: &str,
        atelier_gate: Option<&AtelierGate>,
    ) -> Result<(), RoundsmanDenial>;
    fn preference_course_commit(
        &self,
        atelier_work: &mut AtelierSession,
        atelier_gate: Option<&AtelierGate>,
    ) -> Result<PreferenceCommitReading, PreferenceRefusal>;
}
