use alloc::{string::String, vec::Vec};

use crate::marshal::contract::{MarshalStatus, MarshalToken, MarshalWake};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SubsidiaryPresence {
    SubsidiaryPresenceExistence,
    SubsidiaryPresenceAbsence,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SubsidiaryRatio {
    pub subsidiary_ratio_numerator: u32,
    pub subsidiary_ratio_denominator: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SubsidiarySize {
    SubsidiarySizeDimension {
        subsidiary_size_width: u32,
        subsidiary_size_height: u32,
    },
    SubsidiarySizeFraction,
    SubsidiarySizeMultiplicity {
        subsidiary_size_width: Option<u32>,
        subsidiary_size_height: Option<u32>,
    },
    SubsidiarySizeAbsence,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SubsidiarySummary {
    pub subsidiary_summary_duration: Option<u128>,
    pub subsidiary_summary_video: SubsidiaryPresence,
    pub subsidiary_summary_audio: SubsidiaryPresence,
    pub subsidiary_summary_size: SubsidiarySize,
    pub subsidiary_summary_origin: Option<i64>,
    pub subsidiary_summary_coding: Option<String>,
    pub subsidiary_summary_rate: Option<SubsidiaryRatio>,
    pub subsidiary_summary_samplerate: Option<u32>,
    pub subsidiary_summary_channel: Option<u32>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[allow(clippy::enum_variant_names)]
pub enum SubsidiaryStream {
    SubsidiaryStreamVideo,
    SubsidiaryStreamAudio,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SubsidiaryTrack {
    pub subsidiary_track_index: u32,
    pub subsidiary_track_stream: SubsidiaryStream,
    pub subsidiary_track_coding: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SubsidiaryObservation {
    pub subsidiary_observation_summary: SubsidiarySummary,
    pub subsidiary_observation_tracks: Vec<SubsidiaryTrack>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[allow(clippy::enum_variant_names)]
pub enum SubsidiaryVerdict {
    SubsidiaryDurationFault,
    SubsidiaryStreamFault,
    SubsidiaryTimingFault,
    SubsidiaryWidthFault,
    SubsidiaryHeightFault,
    SubsidiaryAspectFault,
    SubsidiaryRateFault(SubsidiaryStream),
    SubsidiaryChannelFault,
    SubsidiaryEncodingFault(SubsidiaryStream),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SubsidiaryDiagnostic;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SubsidiaryCleanup;

#[derive(Clone, Debug, PartialEq, Eq)]
#[allow(clippy::enum_variant_names)]
pub enum SubsidiaryRefusal {
    SubsidiaryRefusalInvocation(SubsidiaryDiagnostic),
    SubsidiaryRefusalUnavailability(SubsidiaryDiagnostic),
    SubsidiaryRefusalMedia(SubsidiaryDiagnostic),
    SubsidiaryRefusalResponse(SubsidiaryDiagnostic),
    SubsidiaryRefusalLimit(SubsidiaryDiagnostic),
    SubsidiaryRefusalTimeout(SubsidiaryDiagnostic),
    SubsidiaryRefusalCleanup(SubsidiaryCleanup),
    SubsidiaryRefusalFault(SubsidiaryVerdict),
    SubsidiaryRefusalCancellation,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SubsidiaryOrder {
    SubsidiaryObservationOrder {
        subsidiary_order_path: String,
        subsidiary_order_folder: String,
    },
}

#[derive(Clone, Debug, PartialEq)]
pub enum SubsidiaryReport {
    SubsidiaryObservationNotice(Result<SubsidiaryObservation, SubsidiaryRefusal>),
}

pub trait SubsidiaryContract {
    fn subsidiary_work_start(
        &self,
        subsidiary_order: SubsidiaryOrder,
        subsidiary_wake: Option<MarshalWake<SubsidiaryReport>>,
    ) -> Result<MarshalToken, String>;

    fn subsidiary_work_cancel(&self, subsidiary_token: MarshalToken) -> MarshalStatus;

    fn subsidiary_work_clear(&self, subsidiary_token: MarshalToken) -> MarshalStatus;

    fn subsidiary_drain_run(
        &self,
        subsidiary_token_list: &[MarshalToken],
        subsidiary_timeout: u64,
    ) -> Vec<MarshalStatus>;
}
