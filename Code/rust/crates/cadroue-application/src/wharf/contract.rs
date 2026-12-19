mod intent;
mod item;

use alloc::{
    collections::{BTreeMap, BTreeSet},
    string::String,
    vec::Vec,
};

pub use self::intent::*;
pub use self::item::*;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum WharfDestination {
    WharfReservedOutput,
    WharfExistingOutput,
    WharfReplacementOutput,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct WharfAttempt {
    pub wharf_attempt_stage: String,
    pub wharf_attempt_output: String,
    pub wharf_attempt_latch: String,
    pub wharf_attempt_destination: WharfDestination,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum WharfArtifact {
    WharfStageArtifact,
    WharfReservationArtifact,
    WharfClaimArtifact,
    WharfAuxiliaryArtifact,
    WharfScratchArtifact,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct WharfPendingCleanup {
    pub wharf_cleanup_path: String,
    pub wharf_cleanup_reason: String,
}

#[derive(Clone, Debug, PartialEq)]
pub struct WharfAllocation {
    pub wharf_allocation_registry: BTreeSet<String>,
    pub wharf_allocation_output: String,
    pub wharf_allocation_latch: String,
    pub wharf_allocation_target: String,
    pub wharf_allocation_work: [u8; 16],
    pub wharf_allocation_destination: WharfDestination,
    pub wharf_allocation_folder: String,
    pub wharf_allocation_base: String,
    pub wharf_allocation_extension: String,
    pub wharf_allocation_suffix: String,
    pub wharf_allocation_sources: Vec<WharfSource>,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct WharfCleanup {
    pub wharf_cleanup_stages: Vec<String>,
    pub wharf_cleanup_attempt: Option<WharfAttempt>,
    pub wharf_cleanup_scratch: Option<String>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct WharfItemOrder {
    pub wharf_item_work: [u8; 16],
    pub wharf_item_batch: [u8; 16],
    pub wharf_item_kind: WharfKind,
    pub wharf_item_source: String,
    pub wharf_item_profile: WharfProfile,
    pub wharf_item_section: Option<WharfPiece>,
    pub wharf_item_duration: Option<u128>,
    pub wharf_item_base: String,
    pub wharf_item_number: usize,
    pub wharf_item_name: String,
    pub wharf_item_prefix: String,
    pub wharf_item_suffix: String,
    pub wharf_item_moment: WharfMoment,
    pub wharf_item_crop: WharfCrop,
    pub wharf_item_video: WharfColorIntent,
    pub wharf_item_audio: WharfAudioIntent,
    pub wharf_item_fix: WharfFixIntent,
    pub wharf_item_sources: Vec<String>,
    pub wharf_item_dossiers: Vec<WharfDossier>,
    pub wharf_item_media: Option<WharfMedia>,
    pub wharf_item_tracks: Option<Vec<WharfTrack>>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct WharfItemResult {
    pub wharf_result_item: WharfItem,
    pub wharf_result_key: Option<String>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum WharfRefusal {
    WharfRefusalCancellation,
    WharfRefusalFailure(String),
}

#[derive(Clone, Debug, PartialEq)]
pub struct WharfMergeMeasurement {
    pub wharf_merge_bytes: Vec<i64>,
    pub wharf_merge_seconds: Option<f64>,
    pub wharf_merge_media: Option<WharfMedia>,
}

pub struct WharfPreparation {
    pub wharf_preparation_registry: BTreeSet<String>,
    pub wharf_preparation_measurement: Option<WharfMergeMeasurement>,
    pub(super) wharf_preparation_inspection: WharfInspection,
    pub(super) wharf_preparation_sources: Vec<WharfSource>,
}

pub(super) struct WharfInspection {
    pub(super) wharf_inspection_folder: String,
    pub(super) wharf_inspection_base: String,
    pub(super) wharf_inspection_extension: String,
    pub(super) wharf_inspection_suffix: String,
    pub(super) wharf_inspection_policy: WharfPolicy,
    pub(super) wharf_inspection_output: String,
    pub(super) wharf_inspection_sources: Vec<String>,
    pub(super) wharf_inspection_work: [u8; 16],
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub(super) enum WharfPolicy {
    #[default]
    WharfOverwritePolicy,
    WharfOutputPolicy,
    WharfExistingPolicy,
}

#[derive(Default)]
pub(super) struct WharfFitness {
    pub(super) wharf_fitness_video: Option<String>,
    pub(super) wharf_fitness_audio: Vec<String>,
    pub(super) wharf_fitness_refusal: Option<String>,
    pub(super) wharf_fitness_tracks: Vec<(WharfTrack, String)>,
}

pub trait WharfContract {
    fn wharf_item_create(
        &self,
        wharf_order: &WharfItemOrder,
        wharf_exclusions: &BTreeSet<String>,
        wharf_sequence: &mut BTreeMap<String, usize>,
    ) -> Result<WharfItemResult, String>;

    fn wharf_preview_read(
        &self,
        wharf_crop: WharfCrop,
        wharf_color: WharfColorIntent,
        wharf_audio: WharfAudioIntent,
    ) -> (String, String);

    fn wharf_preparation_read(
        &self,
        wharf_probe: &str,
        wharf_item: &WharfItem,
        wharf_target: &WharfTarget,
        wharf_cancellation: &(dyn Fn() -> bool + Send + Sync),
    ) -> Result<WharfPreparation, WharfRefusal>;

    fn wharf_allocation_read(
        &self,
        wharf_preparation: WharfPreparation,
    ) -> Result<WharfAllocation, String>;

    fn wharf_cleanup_create(&self, wharf_allocation: &WharfAllocation) -> WharfCleanup;

    fn wharf_attempt_clear(&self, wharf_cleanup: &WharfCleanup) -> Vec<WharfPendingCleanup>;
}
