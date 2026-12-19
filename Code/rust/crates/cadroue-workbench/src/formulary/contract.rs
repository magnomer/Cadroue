use alloc::{string::String, vec::Vec};

pub use crate::formulary::FormularySession;

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum FormularyRefusal {
    FormularyRefusalPort(String),
    FormularyRefusalMalformation,
    FormularyRefusalBlockage,
    FormularyRefusalName,
    FormularyRefusalEmptiness,
    FormularyRefusalCollision,
    FormularyRefusalAbsence,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum FormularyAbility {
    FormularyAbilityDeletion,
    FormularyAbilityNaming,
    FormularyAbilityPlacement,
    FormularyAbilityAcceptance,
    FormularyAbilityReversion,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum FormularyOrigin {
    FormularyNativeOrigin,
    FormularyOriginUser,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum FormularyReason {
    FormularyReasonAbsence,
    FormularyReasonFixity,
    FormularyReasonSelection,
    FormularyReasonEmptiness,
    FormularyReasonStasis,
    FormularyReasonCollision,
    FormularyReasonOrigin,
    FormularyReasonOrder,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum FormularyGesture {
    FormularyResetGesture,
    FormularySaveGesture,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum FormularyMode {
    FormularyGeneralMode,
    FormularyEditMode,
    FormularyAudioMode,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct FormularySummary {
    pub formulary_summary_container: String,
    pub formulary_summary_video: String,
    pub formulary_summary_audio: String,
    pub formulary_summary_output: String,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct FormularyRule {
    pub formulary_rule_inclusion: bool,
    pub formulary_rule_entirety: bool,
    pub formulary_rule_exclusion: bool,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct FormularyFolder {
    pub formulary_folder_subfolder: String,
    pub formulary_folder_sibling: String,
    pub formulary_folder_custom: String,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct FormularyStream {
    pub formulary_stream_selection: String,
    pub formulary_stream_mode: String,
    pub formulary_stream_encoder: String,
    pub formulary_stream_rate: String,
    pub formulary_stream_quality: String,
    pub formulary_stream_speed: String,
    pub formulary_stream_option: Vec<(String, String)>,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct FormularyVideo {
    pub formulary_video_stream: FormularyStream,
    pub formulary_video_size: String,
    pub formulary_video_reactivity: bool,
    pub formulary_video_framerate: String,
    pub formulary_video_pixel: String,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct FormularyAudio {
    pub formulary_audio_stream: FormularyStream,
    pub formulary_audio_sample: String,
    pub formulary_audio_channel: String,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct FormularyEncoding {
    pub formulary_encoding_pattern: String,
    pub formulary_encoding_container: String,
    pub formulary_encoding_extension: String,
    pub formulary_encoding_location: String,
    pub formulary_encoding_folder: String,
    pub formulary_encoding_video: FormularyVideo,
    pub formulary_encoding_audio: FormularyAudio,
    pub formulary_encoding_profile: String,
    pub formulary_encoding_collision: String,
    pub formulary_encoding_suffix: String,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct FormularyContent {
    pub formulary_entry_encoding: FormularyEncoding,
    pub formulary_entry_folder: FormularyFolder,
    pub formulary_output_suffix: String,
    pub formulary_source_suffix: String,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct FormularyEntry {
    pub formulary_entry_identifier: u64,
    pub formulary_entry_name: String,
    pub formulary_entry_label: String,
    pub formulary_entry_group: Option<String>,
    pub formulary_entry_origin: FormularyOrigin,
    pub formulary_entry_content: FormularyContent,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct FormularyPreset {
    pub formulary_preset_identifier: u64,
    pub formulary_preset_name: String,
    pub formulary_preset_label: String,
    pub formulary_preset_origin: FormularyOrigin,
    pub formulary_preset_modification: bool,
    pub formulary_preset_support: bool,
    pub formulary_preset_abilities: Vec<FormularyAbility>,
    pub formulary_preset_hindrance: bool,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct FormularyGroup {
    pub formulary_group_name: Option<String>,
    pub formulary_group_origin: FormularyOrigin,
    pub formulary_group_presets: Vec<FormularyPreset>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct FormularyReading {
    pub formulary_reading_groups: Vec<FormularyGroup>,
    pub formulary_reading_identifier: u64,
    pub formulary_reading_selection: String,
    pub formulary_reading_summary: FormularySummary,
    pub formulary_reading_blockage: bool,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum FormularyVerdict {
    FormularyAcceptance(FormularyReading),
    FormularyRejection(FormularyReason),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum FormularyTarget<'target> {
    FormularyTargetName(&'target str),
    FormularyTargetIdentifier(u64),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum FormularyPlacement<'placement> {
    FormularyAbsolutePlacement(usize),
    FormularyRelativePlacement(i32, &'placement [u64]),
}

pub trait FormularyContract {
    fn formulary_create(
        &self,
        formulary_storage: cadroue_application::formulary::FormularyEntrance,
    ) -> FormularySession;

    fn formulary_catalogue_load(
        &self,
        formulary_session: &mut FormularySession,
    ) -> Result<(), FormularyRefusal>;

    fn formulary_tab_attach(
        &self,
        formulary_session: &mut FormularySession,
        formulary_identity: [u8; 16],
        formulary_default: Option<&str>,
        formulary_mode: FormularyMode,
    ) -> Result<FormularyReading, FormularyRefusal>;

    fn formulary_catalogue_read(
        &self,
        formulary_session: &FormularySession,
        formulary_identity: [u8; 16],
    ) -> Result<FormularyReading, FormularyRefusal>;

    fn formulary_tab_select(
        &self,
        formulary_session: &mut FormularySession,
        formulary_identity: [u8; 16],
        formulary_target: FormularyTarget<'_>,
    ) -> Result<FormularyVerdict, FormularyRefusal>;

    fn formulary_preset_create(
        &self,
        formulary_session: &mut FormularySession,
        formulary_identity: [u8; 16],
    ) -> Result<FormularyVerdict, FormularyRefusal>;

    fn formulary_preset_delete(
        &self,
        formulary_session: &mut FormularySession,
        formulary_identity: [u8; 16],
        formulary_target: FormularyTarget<'_>,
    ) -> Result<FormularyVerdict, FormularyRefusal>;

    fn formulary_preset_update(
        &self,
        formulary_session: &mut FormularySession,
        formulary_identity: [u8; 16],
        formulary_target: FormularyTarget<'_>,
        formulary_name: &str,
    ) -> Result<FormularyVerdict, FormularyRefusal>;

    fn formulary_order_move(
        &self,
        formulary_session: &mut FormularySession,
        formulary_identity: [u8; 16],
        formulary_target: FormularyTarget<'_>,
        formulary_placement: FormularyPlacement<'_>,
        formulary_order: &[u64],
    ) -> Result<FormularyVerdict, FormularyRefusal>;

    fn formulary_card_apply(
        &self,
        formulary_session: &mut FormularySession,
        formulary_identity: [u8; 16],
        formulary_target: u64,
        formulary_gesture: FormularyGesture,
    ) -> Result<FormularyVerdict, FormularyRefusal>;

    fn formulary_preset_import(
        &self,
        formulary_session: &mut FormularySession,
        formulary_identity: [u8; 16],
        formulary_path: &str,
    ) -> Result<FormularyVerdict, FormularyRefusal>;

    fn formulary_preset_export(
        &self,
        formulary_session: &FormularySession,
        formulary_identity: [u8; 16],
        formulary_target: u64,
        formulary_path: &str,
    ) -> Result<FormularyVerdict, FormularyRefusal>;

    fn formulary_tab_release(
        &self,
        formulary_session: &mut FormularySession,
        formulary_identity: [u8; 16],
    );
}
