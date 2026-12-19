use alloc::{collections::BTreeMap, string::String, vec::Vec};

use crate::covey::contract::{CoveyPlan, CoveySession};
use crate::itinerary::contract::{ItineraryAudioRetention, ItinerarySession};
use crate::quire::contract::{QuireKind, QuireSession, QuireTitle};
use crate::regimen::contract::{RegimenColorRetention, RegimenRetention, RegimenSession};
use crate::salve::contract::{SalvePersistence, SalveSession};
use crate::sortie::contract::{SortieSession, SortieView};
use crate::watchman::contract::{WatchmanPersistence, WatchmanSession};
use crate::weir::contract::{WeirContent, WeirRule, WeirSession};

pub use crate::diorama::DioramaSession;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DioramaStatus {
    DioramaLoadedStatus,
    DioramaMissingStatus,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum DioramaRefusal {
    DioramaNameRefusal,
    DioramaUnreadableRefusal,
    DioramaInvalidRefusal,
    DioramaReadRefusal(String),
    DioramaWriteRefusal(String),
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DioramaView {
    pub diorama_entry_list: Vec<String>,
    pub diorama_active_name: String,
    pub diorama_dirty_flag: bool,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct DioramaLayout {
    pub diorama_panel_width: Vec<f64>,
    pub diorama_export_hiding: bool,
    pub diorama_panel_fold: Vec<usize>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DioramaRule {
    pub diorama_rule_target: Option<usize>,
    pub diorama_rule_content: WeirContent,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct DioramaInspector {
    pub diorama_inspector_edit: Option<RegimenRetention>,
    pub diorama_inspector_color: Option<RegimenColorRetention>,
    pub diorama_inspector_fix: Option<SalvePersistence>,
    pub diorama_inspector_audio: Option<ItineraryAudioRetention>,
    pub diorama_inspector_detector: Option<WatchmanPersistence>,
    pub diorama_inspector_group: Option<CoveyPlan>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct DioramaDetail {
    pub diorama_detail_inspector: Option<DioramaInspector>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct DioramaEntry {
    pub diorama_panel_width: Vec<f64>,
    pub diorama_export_hiding: bool,
    pub diorama_panel_fold: Vec<usize>,
    pub diorama_auto_relay: bool,
    pub diorama_rule_list: Vec<DioramaRule>,
    pub diorama_detail: DioramaDetail,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DioramaSection {
    pub diorama_section_origin: u64,
    pub diorama_section_end: u64,
    pub diorama_section_color: u32,
    pub diorama_section_name: String,
    pub diorama_section_prefix: String,
    pub diorama_section_suffix: String,
    pub diorama_section_concealment: bool,
    pub diorama_section_detection: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct DioramaMedia {
    pub diorama_media_paths: Vec<String>,
    pub diorama_media_source: Option<String>,
    pub diorama_media_sections: Vec<DioramaSection>,
    pub diorama_media_selection: Vec<usize>,
    pub diorama_media_file: Vec<usize>,
    pub diorama_media_origin: Option<u64>,
    pub diorama_media_limit: Option<u64>,
    pub diorama_media_position: i64,
    pub diorama_media_volume: Option<f64>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct DioramaTab {
    pub diorama_tab_kind: QuireKind,
    pub diorama_tab_name: String,
    pub diorama_tab_output: Option<String>,
    pub diorama_tab_entry: DioramaEntry,
    pub diorama_tab_relay: i32,
    pub diorama_tab_media: Option<DioramaMedia>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct DioramaDocument {
    pub diorama_revision: u32,
    pub diorama_name: String,
    pub diorama_default_tab: bool,
    pub diorama_tab_list: Vec<DioramaTab>,
    pub diorama_tab_index: usize,
}

#[derive(Clone, Debug, PartialEq)]
pub struct DioramaTabLayout {
    pub diorama_layout: DioramaLayout,
    pub diorama_tab_id: [u8; 16],
    pub diorama_tab_kind: QuireKind,
    pub diorama_tab_media: Option<DioramaMedia>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DioramaExportInput {
    pub diorama_name: String,
    pub diorama_fallback: String,
    pub diorama_path: String,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DioramaImportOrder {
    pub diorama_path: String,
    pub diorama_stem: String,
    pub diorama_fallback: String,
}

#[derive(Clone, Debug, PartialEq)]
pub struct DioramaLoadTicket {
    pub(super) diorama_startup_flag: bool,
    pub diorama_load_name: String,
    pub diorama_load_target: DioramaDocument,
}

#[derive(Clone, Debug, PartialEq)]
pub enum DioramaLoadStage {
    DioramaLoadReadiness(DioramaLoadTicket),
    DioramaLoadDrain(DioramaLoadTicket),
}

#[derive(Clone, Debug, PartialEq)]
pub struct DioramaTabSnapshot {
    pub diorama_tab_id: [u8; 16],
    pub diorama_tab_view: SortieView,
    pub diorama_tab_rules: Vec<WeirRule>,
    pub diorama_tab_output: Option<String>,
    pub diorama_tab_inspector: Option<DioramaInspector>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct DioramaSnapshot {
    pub diorama_layout_list: BTreeMap<[u8; 16], DioramaLayout>,
    pub diorama_snapshot_titles: Vec<QuireTitle>,
    pub diorama_snapshot_tabs: Vec<DioramaTabSnapshot>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct DioramaTabPlan {
    pub diorama_plan_layout: DioramaTabLayout,
    pub diorama_plan_inspector: Option<DioramaInspector>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct DioramaRestoreSummary {
    pub diorama_restore_acceptance: bool,
    pub diorama_restore_name: String,
    pub diorama_restore_reason: Option<String>,
    pub diorama_restore_plans: Vec<DioramaTabPlan>,
    pub diorama_restore_titles: Vec<QuireTitle>,
}

pub trait DioramaContract {
    fn diorama_create(
        &self,
        diorama_storage: cadroue_application::diorama::DioramaEntrance,
        diorama_spoor: cadroue_application::spoor::SpoorEntrance,
    ) -> DioramaSession;

    fn diorama_catalogue_load(
        &self,
        diorama_session: &mut DioramaSession,
    ) -> Result<DioramaStatus, DioramaRefusal>;

    fn diorama_startup_prepare(
        &self,
        diorama_session: &DioramaSession,
    ) -> Result<Option<DioramaLoadTicket>, DioramaRefusal>;

    fn diorama_startup_save(
        &self,
        diorama_session: &DioramaSession,
        diorama_snapshot: &DioramaSnapshot,
    ) -> Result<(), DioramaRefusal>;

    fn diorama_view_read(
        &self,
        diorama_session: &DioramaSession,
        diorama_snapshot: &DioramaSnapshot,
    ) -> DioramaView;

    fn diorama_scene_save(
        &self,
        diorama_session: &mut DioramaSession,
        diorama_snapshot: &DioramaSnapshot,
        diorama_name: &str,
    ) -> Result<String, DioramaRefusal>;

    fn diorama_load_prepare(
        &self,
        diorama_session: &DioramaSession,
        diorama_name: &str,
        diorama_busy_flag: bool,
    ) -> Result<DioramaLoadStage, DioramaRefusal>;

    fn diorama_load_apply(
        &self,
        diorama_session: &mut DioramaSession,
        quire_session: &mut QuireSession,
        sortie_session: &mut SortieSession,
        weir_session: &mut WeirSession,
        diorama_ticket: &DioramaLoadTicket,
    ) -> DioramaRestoreSummary;

    fn diorama_scene_delete(
        &self,
        diorama_session: &mut DioramaSession,
        diorama_name: &str,
    ) -> Result<bool, DioramaRefusal>;

    fn diorama_file_export(
        &self,
        diorama_session: &DioramaSession,
        diorama_input: &DioramaExportInput,
    ) -> Result<(), DioramaRefusal>;

    fn diorama_file_import(
        &self,
        diorama_session: &mut DioramaSession,
        diorama_order: &DioramaImportOrder,
    ) -> Result<String, DioramaRefusal>;

    fn diorama_inspector_read(
        &self,
        diorama_tab: ([u8; 16], QuireKind),
        regimen_session: &RegimenSession,
        itinerary_session: &ItinerarySession,
        salve_session: Option<&SalveSession>,
        watchman_session: Option<&WatchmanSession>,
        covey_session: &CoveySession,
    ) -> Option<DioramaInspector>;

    fn diorama_inspector_apply(
        &self,
        diorama_plan: &DioramaTabPlan,
        regimen_session: &mut RegimenSession,
        itinerary_session: &mut ItinerarySession,
        salve_session: Option<&mut SalveSession>,
        watchman_session: Option<&mut WatchmanSession>,
        covey_session: &mut CoveySession,
    );
}
