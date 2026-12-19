use alloc::{string::String, sync::Arc, vec::Vec};

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct PreferenceData {
    pub preference_confirmation: bool,
    pub preference_relay_emptying: bool,
    pub preference_verbosity: bool,
    pub preference_workspace_storage: bool,
    pub preference_overlap_allowance: bool,
    pub preference_failure_suspension: bool,
    pub preference_format_level: String,
    pub preference_frame_level: String,
    pub preference_wave_level: String,
    pub preference_auto_activity: bool,
    pub preference_cleanup_activity: bool,
    pub preference_cleanup_days: u32,
    pub preference_media_folder: String,
    pub preference_list_sharing: bool,
    pub preference_workspace_folder: String,
    pub preference_layout_mode: String,
    pub preference_wheel_mode: String,
    pub preference_drag_mode: bool,
    pub preference_developer_mode: bool,
    pub preference_language: String,
    pub preference_startup_mode: String,
    pub preference_startup_tabs: String,
    pub preference_media_status: bool,
    pub preference_autoplay: bool,
    pub preference_volume_mode: String,
    pub preference_volume_default: u32,
    pub preference_preview_engine: String,
    pub preference_timeline_order: String,
    pub preference_frame_pixels: u32,
    pub preference_frame_delay: u32,
    pub preference_wave_default: bool,
    pub preference_section_palette: String,
    pub preference_retry_status: bool,
    pub preference_retry_maximum: u32,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct PreferenceState {
    pub preference_revision: u64,
    pub preference_data: PreferenceData,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum PreferenceMoveReading {
    PreferenceMoveAcceptance(PreferenceState),
    PreferenceMoveOccupancy(String),
    PreferenceMoveConflict,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum PreferenceReadNotice {
    PreferenceNoticeAdjustment(String),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PremisesAction {
    PremisesActionClearance,
    PremisesActionRestoration,
    PremisesActionDeletion,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PremisesIssue {
    pub premises_issue_entry: String,
    pub premises_issue_reason: String,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PremisesSummary {
    pub premises_summary_action: PremisesAction,
    pub premises_removed_count: usize,
    pub premises_kept_count: usize,
    pub premises_empty_status: bool,
    pub premises_issue_list: Vec<PremisesIssue>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum PremisesRefusal {
    PremisesRefusalOccupancy(String),
    PremisesRefusalUnavailability(String),
    PremisesRefusalInvalidity(String),
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum PreferenceFileRefusal {
    PreferenceFileIntegrity,
    PreferenceFileActivation,
    PreferenceFileValue,
    PreferenceFileConflict,
    PreferenceFileFailure(String),
    PreferenceFileOperation(PremisesRefusal),
    PreferenceFileStandstill,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum PreferenceCleanRefusal {
    PreferenceCleanOperation(PremisesRefusal),
    PreferenceCleanSetting(PreferenceFileRefusal),
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PreferenceFolderReading {
    pub preference_requested_root: String,
    pub preference_workspace_default: String,
    pub preference_effective_root: String,
    pub preference_apply_status: bool,
    pub preference_default_status: bool,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PreferenceFolderObservation {
    pub preference_folder_reading: PreferenceFolderReading,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PreferenceStartReading {
    pub preference_start_activation: Result<(), PreferenceCleanRefusal>,
    pub preference_start_notes: Vec<PreferenceReadNotice>,
    pub preference_start_state: PreferenceState,
}

pub trait PreferenceWorldPort: Send + Sync {
    fn preference_store_read(
        &self,
    ) -> Result<(PreferenceState, Vec<PreferenceReadNotice>), PreferenceFileRefusal>;

    fn preference_store_save(
        &self,
        preference_revision: u64,
        preference_data: &PreferenceData,
    ) -> Result<PreferenceState, PreferenceFileRefusal>;

    fn preference_workspace_move(
        &self,
        preference_revision: u64,
        preference_data: &PreferenceData,
    ) -> Result<PreferenceMoveReading, PreferenceFileRefusal>;

    fn preference_workspace_read(
        &self,
    ) -> Result<PreferenceFolderObservation, PreferenceCleanRefusal>;

    fn preference_cleanup_run(
        &self,
        premises_action: PremisesAction,
    ) -> Result<PremisesSummary, PreferenceCleanRefusal>;

    fn preference_startup_run(&self) -> Result<PreferenceStartReading, PreferenceFileRefusal>;
}

pub trait PreferenceContract: Sized {
    fn preference_entrance_create(preference_world: Arc<dyn PreferenceWorldPort>) -> Self;

    fn preference_default_read() -> PreferenceData;
}
