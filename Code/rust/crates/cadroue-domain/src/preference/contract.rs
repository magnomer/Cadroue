use alloc::{string::String, vec::Vec};

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PreferenceSnapshot {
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

impl Default for PreferenceSnapshot {
    fn default() -> Self {
        Self {
            preference_confirmation: true,
            preference_relay_emptying: true,
            preference_verbosity: false,
            preference_workspace_storage: false,
            preference_overlap_allowance: true,
            preference_failure_suspension: false,
            preference_format_level: String::from("low"),
            preference_frame_level: String::from("normal"),
            preference_wave_level: String::from("low"),
            preference_auto_activity: false,
            preference_cleanup_activity: false,
            preference_cleanup_days: 30,
            preference_media_folder: String::new(),
            preference_list_sharing: false,
            preference_workspace_folder: String::new(),
            preference_layout_mode: String::from("vertical"),
            preference_wheel_mode: String::from("seek"),
            preference_drag_mode: true,
            preference_developer_mode: false,
            preference_language: String::from("en"),
            preference_startup_mode: String::from("last_session"),
            preference_startup_tabs: String::from("split"),
            preference_media_status: false,
            preference_autoplay: false,
            preference_volume_mode: String::from("unified"),
            preference_volume_default: 100,
            preference_preview_engine: String::from("flyleaf"),
            preference_timeline_order: String::from("map_first"),
            preference_frame_pixels: 5,
            preference_frame_delay: 1000,
            preference_wave_default: true,
            preference_section_palette: String::from("Cadroue"),
            preference_retry_status: false,
            preference_retry_maximum: 3,
        }
    }
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct PreferenceVersion {
    pub preference_revision: u64,
    pub preference_snapshot: PreferenceSnapshot,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum PreferenceActivationReading {
    PreferenceActivationAcceptance(PreferenceVersion),
    PreferenceActivationOccupancy(String),
    PreferenceActivationConflict,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum PreferenceReadingNotice {
    PreferenceAdjustmentNotice(String),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PremisesVerb {
    PremisesVerbClearance,
    PremisesVerbRestoration,
    PremisesVerbDeletion,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PremisesFailure {
    pub premises_failure_entry: String,
    pub premises_failure_reason: String,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PremisesOutcome {
    pub premises_result_verb: PremisesVerb,
    pub premises_removed_count: usize,
    pub premises_kept_count: usize,
    pub premises_empty_status: bool,
    pub premises_result_failures: Vec<PremisesFailure>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum PremisesCause {
    PremisesCauseOccupancy(String),
    PremisesCauseUnavailability(String),
    PremisesCauseInvalidity(String),
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum PreferenceRefusal {
    PreferenceRefusalIntegrity,
    PreferenceRefusalActivation,
    PreferenceRefusalValue,
    PreferenceRefusalConflict,
    PreferenceRefusalFailure(String),
    PreferenceRefusalOperation(PremisesCause),
    PreferenceRefusalStandstill,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum PreferenceCleanupRefusal {
    PreferenceOperationRefusal(PremisesCause),
    PreferenceCleanupSetting(PreferenceRefusal),
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PreferenceWorkspaceReading {
    pub preference_requested_root: String,
    pub preference_workspace_default: String,
    pub preference_effective_root: String,
    pub preference_apply_status: bool,
    pub preference_default_status: bool,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PreferenceWorkspaceSummary {
    pub preference_workspace_reading: PreferenceWorkspaceReading,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PreferenceStartupReading {
    pub preference_activation_result: Result<(), PreferenceCleanupRefusal>,
    pub preference_startup_notes: Vec<PreferenceReadingNotice>,
    pub preference_version: PreferenceVersion,
}

pub trait PreferenceStorePort: Send + Sync {
    fn preference_store_read(
        &self,
    ) -> Result<(PreferenceVersion, Vec<PreferenceReadingNotice>), PreferenceRefusal>;

    fn preference_store_save(
        &self,
        preference_revision: u64,
        preference_snapshot: &PreferenceSnapshot,
    ) -> Result<PreferenceVersion, PreferenceRefusal>;

    fn preference_workspace_move(
        &self,
        preference_revision: u64,
        preference_snapshot: &PreferenceSnapshot,
    ) -> Result<PreferenceActivationReading, PreferenceRefusal>;

    fn preference_workspace_read(
        &self,
    ) -> Result<PreferenceWorkspaceSummary, PreferenceCleanupRefusal>;

    fn preference_cleanup_run(
        &self,
        premises_verb: PremisesVerb,
    ) -> Result<PremisesOutcome, PreferenceCleanupRefusal>;

    fn preference_startup_run(&self) -> Result<PreferenceStartupReading, PreferenceRefusal>;
}

pub trait PreferenceContract {
    fn preference_default_read() -> PreferenceSnapshot;
}
