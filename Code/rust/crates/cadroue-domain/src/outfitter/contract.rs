use alloc::{string::String, vec::Vec};
use core::num::NonZeroU32;

#[derive(Clone, Debug, PartialEq)]
pub struct GrammarianScale {
    pub grammarian_scale_default: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub enum GrammarianControl {
    GrammarianControlScale(GrammarianScale),
    GrammarianControlBitrate {
        grammarian_control_default: String,
        grammarian_control_minimum: f64,
        grammarian_control_maximum: f64,
    },
}

#[derive(Clone, Debug, PartialEq)]
pub struct GrammarianQuality {
    pub grammarian_quality_option: String,
    pub grammarian_quality_control: GrammarianControl,
}

#[derive(Clone, Debug, PartialEq)]
pub struct GrammarianMode {
    pub grammarian_mode_token: String,
    pub grammarian_mode_pass: NonZeroU32,
    pub grammarian_mode_quality: Option<GrammarianQuality>,
    pub grammarian_mode_argument: String,
    pub grammarian_mode_conflicts: Vec<String>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct GrammarianField {
    pub grammarian_field_token: String,
}

#[derive(Clone, Debug, PartialEq)]
pub struct GrammarianDescription {
    pub grammarian_description_modes: Vec<GrammarianMode>,
    pub grammarian_description_speed: Option<GrammarianField>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RepertoireContainer {
    pub repertoire_container_name: String,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RepertoireFormatMode {
    RepertoireSourceMode,
    RepertoireFixedMode,
    RepertoireUnknownMode,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum RepertoireFormatIssue {
    RepertoireContainer,
    RepertoireExtension,
    RepertoireSourceExtension(String),
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RepertoireFormatSelection {
    pub repertoire_format_mode: RepertoireFormatMode,
    pub repertoire_format_extension: String,
    pub repertoire_extension_choices: Vec<String>,
    pub repertoire_format_issue: Option<RepertoireFormatIssue>,
}

#[allow(clippy::enum_variant_names)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OutfitterMode {
    OutfitterModeCopying,
    OutfitterModeConversion,
    OutfitterModeExclusion,
}

#[allow(clippy::enum_variant_names)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OutfitterInclusion {
    OutfitterInclusionPresence,
    OutfitterInclusionAbsence,
}

#[derive(Clone, Debug, PartialEq)]
pub struct OutfitterVideoEvidence {
    pub outfitter_video_name: String,
    pub outfitter_video_description: GrammarianDescription,
    pub outfitter_video_setting: Option<GrammarianMode>,
    pub outfitter_video_conflicts: Vec<String>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct OutfitterAudioEvidence {
    pub outfitter_audio_name: String,
    pub outfitter_audio_description: GrammarianDescription,
    pub outfitter_audio_setting: Option<GrammarianMode>,
    pub outfitter_muxer_name: String,
    pub outfitter_muxer_description: GrammarianDescription,
    pub outfitter_muxer_setting: Option<GrammarianMode>,
}

pub trait OutfitterContract {
    fn outfitter_formats_read() -> Vec<RepertoireContainer>;
    fn outfitter_format_resolve(
        outfitter_container: &str,
        outfitter_extension: &str,
    ) -> RepertoireFormatSelection;
    fn outfitter_muxer_resolve(outfitter_container: &str, outfitter_output_path: &str) -> String;
    fn outfitter_video_check(outfitter_probe_name: &str, outfitter_container: &str) -> bool;
    fn outfitter_audio_check(outfitter_probe_name: &str, outfitter_container: &str) -> bool;
    fn outfitter_encoder_resolve(outfitter_probe_name: &str) -> Option<String>;
    fn outfitter_video_resolve(
        outfitter_encoder: &str,
        outfitter_word: &str,
        outfitter_extras: &[(String, String)],
    ) -> OutfitterVideoEvidence;
    fn outfitter_audio_resolve(
        outfitter_encoder: &str,
        outfitter_word: &str,
    ) -> OutfitterAudioEvidence;
    fn outfitter_mode_read(outfitter_word: &str) -> OutfitterMode;
    fn outfitter_inclusion_read(outfitter_stream: &str) -> OutfitterInclusion;
    fn outfitter_selection_read(outfitter_selection: &str) -> bool;
    fn outfitter_source_check(outfitter_input: &str) -> bool;
}
