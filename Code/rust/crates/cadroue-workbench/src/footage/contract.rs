use alloc::{string::String, sync::Arc, vec::Vec};
use core::sync::atomic::AtomicU64;

use cadroue_application::marshal::contract::MarshalToken;
use cadroue_application::subsidiary::SubsidiaryEntrance;

use crate::preference::contract::PreferenceSession;

pub struct FootageSession {
    pub(super) footage_subsidiary: SubsidiaryEntrance,
    pub(super) footage_wake: Option<FootageWake>,
    pub(super) footage_state: super::session::FootageState,
}

#[must_use]
pub struct FootageDrain {
    pub(super) footage_drain_unit: SubsidiaryEntrance,
    pub(super) footage_drain_tokens: Vec<MarshalToken>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum FootagePresence {
    FootagePresenceExistence,
    FootagePresenceAbsence,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum FootageSize {
    FootageSizeDimensions {
        footage_size_width: u32,
        footage_size_height: u32,
    },
    FootageSizeFraction,
    FootageSizeMultiplicity,
    FootageSizeAbsence,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FootageObservation {
    pub footage_observation_duration: Option<u128>,
    pub footage_observation_video: FootagePresence,
    pub footage_observation_audio: FootagePresence,
    pub footage_observation_size: FootageSize,
    pub footage_observation_origin: Option<i64>,
    pub footage_observation_coding: Option<String>,
    pub footage_observation_rate: Option<(u32, u32)>,
    pub footage_observation_samplerate: Option<u32>,
    pub footage_observation_channel: Option<u32>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[allow(clippy::enum_variant_names)]
pub enum FootageStream {
    FootageStreamVideo,
    FootageStreamAudio,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FootageTrack {
    pub footage_track_index: u32,
    pub footage_track_stream: FootageStream,
    pub footage_track_coding: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FootageSelection {
    pub footage_selection_index: u32,
    pub footage_selection_presence: bool,
    pub footage_selection_seed: Vec<u32>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FootageSelectionOrder {
    pub footage_selection_opening: u64,
    pub footage_selection_action: Option<FootageSelection>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FootageSelectionReply {
    FootageSelectionAcceptance,
    FootageSelectionEmptiness,
    FootageSelectionAbsence,
    FootageSelectionStasis,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FootageObservationReading {
    pub footage_reading_observation: FootageObservation,
    pub footage_reading_tracks: Vec<FootageTrack>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FootageTab {
    pub footage_tab_facts: Option<(String, FootageObservation)>,
    pub footage_tab_tracks: Vec<FootageTrack>,
    pub footage_tab_selection: Option<Vec<u32>>,
    pub footage_tab_restriction: bool,
    pub(in crate::footage) footage_identity: u64,
    pub(in crate::footage) footage_tab_holding: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FootageRefusal {
    FootageRefusalAcquisition,
    FootageRefusalCancellation,
    FootageRefusalExhaustion,
    FootageRefusalAbsence,
    FootageRefusalFault,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FootageAdmission {
    FootageAdmissionAcceptance,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FootageMediaRefusal {
    FootageMediaRejection,
    FootageMediaRefusal(FootageRefusal),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FootageMedia {
    FootageMediaInactivity,
    FootageMediaRunning,
    FootageMediaCompletion(u64),
    FootageMediaCancellation,
    FootageMediaFailure(FootageMediaRefusal),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FootageSourceReply {
    FootageSourceAcceptance,
    FootageSourceInitiation,
    FootageSourceCompletion(u64),
    FootageSourceAdmission(u64),
    FootageSourceCancellation,
    FootageSourceAbsence,
    FootageSourceActivity,
    FootageSourceIdentifier,
    FootageSourceInactivity,
    FootageSourceRefusal(FootageMediaRefusal),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FootageSourceAnswer {
    pub footage_source_reply: FootageSourceReply,
    pub footage_source_finality: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FootageSourceStage {
    FootageSourceOpening,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FootageSourceReceipt {
    pub footage_source_stage: FootageSourceStage,
    pub footage_source_serial: u64,
    pub footage_source_reply: FootageSourceReply,
}

#[derive(Default)]
pub struct FootageCounter {
    pub(super) footage_value: AtomicU64,
}

#[derive(Clone, Debug, PartialEq)]
pub enum FootageReport {
    FootageObservationNotice(Result<FootageObservationReading, FootageRefusal>),
}

pub type FootageWake = Arc<dyn Fn(u64, FootageReport) + Send + Sync>;

pub trait FootageContract {
    fn footage_media_read(&self, footage_session: &FootageSession) -> FootageMedia;

    fn footage_opening_read(&self, footage_session: &FootageSession) -> Option<u64>;

    fn footage_tab_read<'session>(
        &self,
        footage_session: &'session FootageSession,
        footage_identity: u64,
    ) -> Option<&'session FootageTab>;

    fn footage_open_start(
        &self,
        footage_session: &mut FootageSession,
        preference_session: &PreferenceSession,
        footage_path: String,
    ) -> FootageSourceAnswer;

    fn footage_open_cancel(&self, footage_session: &mut FootageSession) -> FootageSourceAnswer;

    fn footage_wake_run(
        &self,
        footage_session: &mut FootageSession,
        footage_serial: u64,
    ) -> Option<FootageSourceAnswer>;

    fn footage_admission_apply(
        &self,
        footage_session: &mut FootageSession,
        footage_identity: u64,
        footage_admission: FootageAdmission,
        footage_receipt: Option<&mut FootageSourceReceipt>,
    ) -> Option<FootageSourceAnswer>;

    fn footage_tab_close(
        &self,
        footage_session: &mut FootageSession,
        footage_identity: u64,
    ) -> FootageSourceAnswer;

    fn footage_tabs_release(&self, footage_session: &mut FootageSession);

    fn footage_close(&self, footage_session: &mut FootageSession) -> FootageDrain;

    fn footage_drain_run(&self, footage_drain: FootageDrain);
}
