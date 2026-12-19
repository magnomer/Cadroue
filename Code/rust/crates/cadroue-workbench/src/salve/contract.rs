use alloc::{string::String, sync::Arc, vec::Vec};

use crate::quire::contract::QuireKind;

pub use crate::salve::session::{SalveDrain, SalveSession};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SalveKind {
    SalveKindContainer,
    SalveKindTruncation,
    SalveKindTransport,
    SalveKindMetadata,
    SalveKindIndex,
    SalveKindFraming,
    SalveKindConfiguration,
    SalveKindTiming,
    SalveSecondaryKind,
    SalveSliceKind,
    SalveCodedKind,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum SalveForm {
    #[default]
    SalveFormReunion,
    SalveFormSeparation,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum SalveBasis {
    #[default]
    SalveBasisSource,
    SalveRepairedBasis,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SalvePlanEntry {
    pub salve_plan_kind: SalveKind,
    pub salve_plan_repair: bool,
    pub salve_plan_persistence: bool,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct SalvePlanSalvage {
    pub salve_plan_activity: bool,
    pub salve_plan_persistence: bool,
    pub salve_plan_form: SalveForm,
    pub salve_plan_basis: SalveBasis,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct SalvePlan {
    pub salve_plan_entries: Vec<SalvePlanEntry>,
    pub salve_plan_salvage: SalvePlanSalvage,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SalveTarget {
    SalveTargetKind(SalveKind),
    SalveTargetSalvage,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SalveEditOrder<'input> {
    SalveChangeOrder(&'input str, bool),
    SalvePersistOrder(&'input str, bool),
    SalveEnableOrder(bool),
    SalveRetainOrder(bool),
    SalveFormatOrder(SalveForm),
    SalveSetOrder(SalveBasis),
}

#[derive(Clone, Debug, PartialEq)]
pub enum SalveResult {
    SalveUncheckedResult,
    SalveScanningResult(f64),
    SalveCleanResult,
    SalveDefectResult {
        salve_defect_kind: SalveKind,
        salve_defect_evidence: String,
        salve_defect_prefix: bool,
    },
    SalveFailureResult(String),
}

#[derive(Clone, Debug, PartialEq)]
pub struct SalveStage {
    pub salve_stage_kind: SalveKind,
    pub salve_stage_repair: bool,
    pub salve_stage_persistence: bool,
    pub salve_stage_scanning: bool,
    pub salve_stage_guard: bool,
    pub salve_stage_presence: bool,
    pub salve_stage_defects: Vec<SalveKind>,
    pub salve_stage_result: SalveResult,
}

#[derive(Clone, Debug, PartialEq)]
pub struct SalveSalvageView {
    pub salve_salvage_activation: bool,
    pub salve_salvage_persistence: bool,
    pub salve_salvage_form: SalveForm,
    pub salve_salvage_basis: SalveBasis,
    pub salve_salvage_guard: bool,
    pub salve_salvage_availability: bool,
    pub salve_salvage_scanning: bool,
    pub salve_salvage_fraction: f64,
    pub salve_salvage_defects: Vec<SalveKind>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum SalveReading {
    SalveStageReading(SalveStage),
    SalveSalvageReading(SalveSalvageView),
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SalvePersistenceStage {
    pub salve_persistence_kind: String,
    pub salve_persistence_repair: bool,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SalvePersistenceSalvage {
    pub salve_persistence_flag: bool,
    pub salve_persistence_form: String,
    pub salve_persistence_basis: String,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct SalvePersistence {
    pub salve_persistence_stage: Vec<SalvePersistenceStage>,
    pub salve_persistence_salvage: Option<SalvePersistenceSalvage>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SalveFinding {
    pub salve_finding_kind: SalveKind,
    pub salve_finding_evidence: String,
    pub salve_finding_prefix: bool,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum SalveScanRefusal {
    SalveScanCancellation,
    SalveScanFailure(String),
}

#[derive(Clone, Debug, PartialEq)]
pub enum SalveReport {
    SalveFractionNotice {
        salve_notice_path: String,
        salve_notice_fraction: f64,
    },
    SalveStoredNotice {
        salve_notice_path: String,
        salve_notice_items: Vec<SalveFinding>,
    },
    SalveScanNotice {
        salve_notice_path: String,
        salve_notice_reply: Result<Vec<SalveFinding>, SalveScanRefusal>,
        salve_save_failure: Option<String>,
    },
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct SalveNotice;

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SalveEditReply {
    pub salve_edit_notice: SalveNotice,
    pub salve_edit_target: Option<SalveTarget>,
    pub salve_edit_propagation: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct SalveAdmission {
    pub salve_admission_opening: u64,
    pub salve_admission_path: String,
    pub salve_admission_duration: f64,
    pub salve_admission_restriction: bool,
    pub salve_admission_authority: Option<bool>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SalveSourceReply {
    pub salve_source_notice: SalveNotice,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum SalveRefusal {
    SalveRefusalAbsence,
    SalveRefusalUnsuitability,
    SalveUnknownRefusal,
    SalveUnloadedRefusal,
    SalveRefusalBlockage,
    SalveRefusalOpening,
    SalveRefusalFailure(String),
}

pub type SalveWakePort = Arc<dyn Fn([u8; 16], u64, SalveReport) + Send + Sync>;

pub trait SalveContract {
    fn salve_source_sync(
        &self,
        salve_session: &mut SalveSession,
        salve_tab: [u8; 16],
        salve_admission: Option<SalveAdmission>,
        salve_guard: Option<bool>,
        salve_paths: Option<Vec<String>>,
    ) -> SalveSourceReply;

    fn salve_sources_remove(
        &self,
        salve_session: &mut SalveSession,
        salve_tab: [u8; 16],
        salve_removed_paths: &[String],
        salve_remaining_paths: Option<Vec<String>>,
    ) -> Option<SalveNotice>;

    fn salve_run(
        &self,
        salve_session: &mut SalveSession,
        salve_tab: [u8; 16],
    ) -> Result<Option<SalveNotice>, SalveRefusal>;

    fn salve_cancel(
        &self,
        salve_session: &mut SalveSession,
        salve_tab: [u8; 16],
    ) -> Option<SalveNotice>;

    fn salve_guard_check(
        &self,
        salve_tab_kind: Option<QuireKind>,
        salve_opening: Option<u64>,
        salve_rack_opening: Option<u64>,
    ) -> Result<(), SalveRefusal>;

    fn salve_read(
        &self,
        salve_session: &SalveSession,
        salve_tab: [u8; 16],
        salve_stage: &str,
    ) -> Result<SalveReading, SalveRefusal>;

    fn salve_intent_read(
        &self,
        salve_session: &SalveSession,
        salve_tab: [u8; 16],
    ) -> Option<SalvePlan>;

    fn salve_persistence_read(
        &self,
        salve_session: &SalveSession,
        salve_tab: [u8; 16],
    ) -> Option<SalvePersistence>;

    fn salve_persistence_write(
        &self,
        salve_session: &mut SalveSession,
        salve_tab: [u8; 16],
        salve_persistence: SalvePersistence,
    );

    fn salve_edit_commit(
        &self,
        salve_session: &mut SalveSession,
        salve_tab: [u8; 16],
        salve_edit_order: SalveEditOrder<'_>,
    ) -> Result<SalveEditReply, SalveRefusal>;

    fn salve_tab_remove(&self, salve_session: &mut SalveSession, salve_tab: [u8; 16]);

    fn salve_close(&self, salve_session: &mut SalveSession) -> SalveDrain;

    fn salve_drain_run(&self, salve_drain: SalveDrain);
}
