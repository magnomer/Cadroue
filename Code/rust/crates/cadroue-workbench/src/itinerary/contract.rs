use alloc::{string::String, vec::Vec};

pub use crate::itinerary::ItinerarySession;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ItineraryStageKind {
    ItineraryStageHighpass,
    ItineraryStageLowpass,
    ItineraryStageNoise,
    ItineraryStageEqualizer,
    ItineraryStageVolume,
    ItineraryStageLeveling,
}

#[derive(Clone, Debug, PartialEq)]
pub enum ItineraryAudioValue {
    ItineraryHighpassValue([f64; 4]),
    ItineraryLowpassValue([f64; 4]),
    ItineraryNoiseValue([f64; 7]),
    ItineraryEqualizerValue(Vec<f64>),
    ItineraryVolumeValue(f64),
    ItineraryLevelingValue(f64, [f64; 8]),
}

#[derive(Clone, Debug, PartialEq)]
pub struct ItineraryAudioStage {
    pub itinerary_stage_activity: bool,
    pub itinerary_stage_value: ItineraryAudioValue,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ItineraryAudioPlan {
    pub itinerary_audio_skip: bool,
    pub itinerary_audio_stage: Vec<ItineraryAudioStage>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ItineraryAudioRetention {
    pub itinerary_retention_stage: Vec<ItineraryAudioStage>,
    pub itinerary_retention_skip: Option<bool>,
    pub itinerary_retention_order: Vec<ItineraryStageKind>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ItinerarySection {
    ItinerarySectionSkip,
    ItinerarySectionStage(ItineraryStageKind),
}

#[derive(Clone, Debug, PartialEq)]
pub struct ItinerarySnapshot {
    pub itinerary_audio_plan: ItineraryAudioPlan,
    pub itinerary_audio_adoption: bool,
    pub itinerary_audio_path: Option<String>,
    pub itinerary_audio_guard: bool,
    pub itinerary_audio_samplerate: Option<u32>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ItineraryRefusal {
    ItineraryRefusalIdentifier,
    ItineraryRefusalOccupancy,
    ItineraryRefusalAbsence,
    ItineraryRefusalIncompatibility,
    ItineraryRefusalDisablement,
    ItineraryRefusalPropagation,
}

pub trait ItineraryContract {
    fn itinerary_create(
        &self,
        itinerary_vault: cadroue_application::vault::VaultEntrance,
    ) -> ItinerarySession;

    fn itinerary_draft_attach(
        &self,
        itinerary_session: &mut ItinerarySession,
        itinerary_identity: [u8; 16],
    ) -> Result<(), ItineraryRefusal>;

    fn itinerary_draft_release(
        &self,
        itinerary_session: &mut ItinerarySession,
        itinerary_identity: [u8; 16],
    );

    fn itinerary_source_sync(
        &self,
        itinerary_session: &mut ItinerarySession,
        itinerary_identity: [u8; 16],
        itinerary_path: Option<String>,
        itinerary_access_flag: bool,
        itinerary_samplerate: Option<u32>,
    ) -> Result<(), String>;

    fn itinerary_snapshot_read(
        &self,
        itinerary_session: &ItinerarySession,
        itinerary_identity: [u8; 16],
    ) -> Option<ItinerarySnapshot>;

    fn itinerary_audio_read(
        &self,
        itinerary_session: &ItinerarySession,
        itinerary_identity: [u8; 16],
    ) -> Option<ItineraryAudioPlan>;

    fn itinerary_omission_set(
        &self,
        itinerary_session: &mut ItinerarySession,
        itinerary_file_paths: &[String],
        itinerary_identity: [u8; 16],
        itinerary_activity: bool,
    ) -> Result<bool, ItineraryRefusal>;

    fn itinerary_stage_update(
        &self,
        itinerary_session: &mut ItinerarySession,
        itinerary_file_paths: &[String],
        itinerary_identity: [u8; 16],
        itinerary_stage: ItineraryAudioStage,
    ) -> Result<bool, ItineraryRefusal>;

    fn itinerary_section_persist(
        &self,
        itinerary_session: &mut ItinerarySession,
        itinerary_file_paths: &[String],
        itinerary_identity: [u8; 16],
        itinerary_section: ItinerarySection,
        itinerary_flag: bool,
    ) -> Result<bool, ItineraryRefusal>;

    fn itinerary_order_set(
        &self,
        itinerary_session: &mut ItinerarySession,
        itinerary_file_paths: &[String],
        itinerary_identity: [u8; 16],
        itinerary_order: &[ItineraryStageKind],
    ) -> Result<bool, ItineraryRefusal>;

    fn itinerary_retention_read(
        &self,
        itinerary_session: &ItinerarySession,
        itinerary_identity: [u8; 16],
    ) -> ItineraryAudioRetention;

    fn itinerary_retention_write(
        &self,
        itinerary_session: &mut ItinerarySession,
        itinerary_identity: [u8; 16],
        itinerary_retention: ItineraryAudioRetention,
    );
}
