use alloc::{string::String, vec::Vec};

use crate::formulary::contract::{FormularyOrigin, FormularySession};
use crate::roundsman::contract::{
    RoundsmanCaseDenial, RoundsmanCaseReading, RoundsmanCaseSettlement, RoundsmanCaseStream,
    RoundsmanDrain, RoundsmanSession,
};

pub use crate::blueprint::BlueprintSession;

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum BlueprintStreamMode {
    #[default]
    BlueprintModeCopying,
    BlueprintModeConversion,
    BlueprintModeExclusion,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct BlueprintVideoSpec {
    pub blueprint_video_mode: BlueprintStreamMode,
    pub blueprint_video_encoder: String,
    pub blueprint_video_rate: String,
    pub blueprint_video_quality: String,
    pub blueprint_video_speed: String,
    pub blueprint_video_reactivity: bool,
    pub blueprint_video_width: Option<u32>,
    pub blueprint_video_height: Option<u32>,
    pub blueprint_video_framerate: String,
    pub blueprint_video_layout: String,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct BlueprintAudioSpec {
    pub blueprint_audio_inclusion: bool,
    pub blueprint_audio_mode: BlueprintStreamMode,
    pub blueprint_audio_encoder: String,
    pub blueprint_audio_rate: String,
    pub blueprint_audio_quality: String,
    pub blueprint_audio_speed: String,
    pub blueprint_audio_sample: Option<u32>,
    pub blueprint_audio_channel: String,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct BlueprintContent {
    pub blueprint_content_container: String,
    pub blueprint_content_extension: String,
    pub blueprint_content_pattern: String,
    pub blueprint_content_collision: String,
    pub blueprint_content_suffix: Option<String>,
    pub blueprint_content_location: String,
    pub blueprint_content_folder: String,
    pub blueprint_content_video: BlueprintVideoSpec,
    pub blueprint_content_audio: BlueprintAudioSpec,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct BlueprintReading {
    pub blueprint_container_list: Vec<String>,
    pub blueprint_extension_list: Vec<String>,
    pub blueprint_video_list: Vec<String>,
    pub blueprint_audio_list: Vec<String>,
    pub blueprint_format_issue: bool,
    pub blueprint_reading_tab: [u8; 16],
    pub blueprint_reading_identifier: u64,
    pub blueprint_reading_name: String,
    pub blueprint_reading_origin: FormularyOrigin,
    pub blueprint_reading_revision: u64,
    pub blueprint_reading_content: BlueprintContent,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum BlueprintReason {
    BlueprintReasonEmptiness,
    BlueprintReasonExtension,
    BlueprintReasonLocation,
    BlueprintReasonKey,
    BlueprintReasonUnavailability,
    BlueprintReasonTab,
    BlueprintReasonCatalogue,
    BlueprintReasonAbsence,
    BlueprintReasonSelection,
    BlueprintReasonFixity,
    BlueprintReasonStaleness,
    BlueprintReasonContainer,
    BlueprintReasonSize,
    BlueprintReasonFramerate,
    BlueprintReasonSample,
    BlueprintReasonStorage,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum BlueprintVerdict {
    VerdictAcceptance(BlueprintReading),
    VerdictRejection(BlueprintReason),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum BlueprintOutputEdit<'edit> {
    BlueprintEditPattern(&'edit str),
    BlueprintEditToken(u32, &'edit str, Option<u32>),
    BlueprintEditContainer(&'edit str),
    BlueprintEditExtension(&'edit str),
    BlueprintEditCollision(&'edit str),
    BlueprintEditSuffix(Option<&'edit str>),
    BlueprintEditLocation(&'edit str),
    BlueprintEditFolder(&'edit str),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum BlueprintVideoEdit<'edit> {
    BlueprintEditMode(BlueprintStreamMode),
    BlueprintEditEncoder(&'edit str),
    BlueprintEditRate(&'edit str),
    BlueprintEditQuality(&'edit str),
    BlueprintEditSpeed(&'edit str),
    BlueprintEditReactivity(bool),
    BlueprintEditWidth(Option<u32>),
    BlueprintEditHeight(Option<u32>),
    BlueprintEditFramerate(&'edit str),
    BlueprintEditLayout(&'edit str),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum BlueprintAudioEdit<'edit> {
    BlueprintEditInclusion(bool),
    BlueprintEditMode(BlueprintStreamMode),
    BlueprintEditEncoder(&'edit str),
    BlueprintEditRate(&'edit str),
    BlueprintEditQuality(&'edit str),
    BlueprintEditSpeed(&'edit str),
    BlueprintEditSample(Option<u32>),
    BlueprintEditChannel(&'edit str),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum BlueprintDraftEdit<'edit> {
    BlueprintEditOutput(BlueprintOutputEdit<'edit>),
    BlueprintEditPicture(BlueprintVideoEdit<'edit>),
    BlueprintEditSound(BlueprintAudioEdit<'edit>),
}

pub struct BlueprintCaseInput<'input> {
    pub blueprint_case_key: [u8; 16],
    pub blueprint_case_stream: RoundsmanCaseStream,
    pub blueprint_case_folder: Option<&'input str>,
}

pub trait BlueprintContract {
    fn session_create(&self, blueprint_identity: [u8; 16]) -> BlueprintSession;

    fn blueprint_draft_open(
        &self,
        blueprint: &mut BlueprintSession,
        formulary_session: &FormularySession,
        blueprint_tab: [u8; 16],
    ) -> Result<([u8; 16], BlueprintReading), BlueprintReason>;

    fn blueprint_draft_read(
        &self,
        blueprint: &BlueprintSession,
        formulary_session: &FormularySession,
        blueprint_key: [u8; 16],
    ) -> BlueprintVerdict;

    fn blueprint_revision_read(
        &self,
        blueprint: &BlueprintSession,
        formulary_session: &FormularySession,
        blueprint_key: [u8; 16],
    ) -> Result<u64, BlueprintReason>;

    fn blueprint_draft_update(
        &self,
        blueprint: &mut BlueprintSession,
        formulary_session: &FormularySession,
        roundsman_session: &mut RoundsmanSession,
        blueprint_key: [u8; 16],
        blueprint_edit: &BlueprintDraftEdit<'_>,
    ) -> BlueprintVerdict;

    fn blueprint_draft_apply(
        &self,
        blueprint: &mut BlueprintSession,
        formulary_session: &mut FormularySession,
        roundsman_session: &mut RoundsmanSession,
        blueprint_key: [u8; 16],
    ) -> Result<(), BlueprintReason>;

    fn blueprint_draft_close(
        &self,
        blueprint: &mut BlueprintSession,
        roundsman_session: &mut RoundsmanSession,
        blueprint_key: [u8; 16],
    ) -> (BlueprintVerdict, Option<RoundsmanDrain>);

    fn blueprint_tab_release(
        &self,
        blueprint: &mut BlueprintSession,
        roundsman_session: &mut RoundsmanSession,
        blueprint_tab: [u8; 16],
    ) -> RoundsmanDrain;

    fn blueprint_case_start(
        &self,
        blueprint: &BlueprintSession,
        formulary_session: &FormularySession,
        roundsman_session: &mut RoundsmanSession,
        blueprint_case: BlueprintCaseInput<'_>,
    ) -> Result<(), RoundsmanCaseDenial>;

    fn blueprint_case_read(
        &self,
        blueprint: &BlueprintSession,
        roundsman_session: &RoundsmanSession,
        blueprint_key: [u8; 16],
        blueprint_stream: RoundsmanCaseStream,
    ) -> Result<RoundsmanCaseReading, RoundsmanCaseDenial>;

    fn blueprint_case_finish(
        &self,
        blueprint: &mut BlueprintSession,
        formulary_session: &FormularySession,
        roundsman_session: &mut RoundsmanSession,
        blueprint_serial: u64,
    ) -> Option<RoundsmanCaseSettlement>;
}
