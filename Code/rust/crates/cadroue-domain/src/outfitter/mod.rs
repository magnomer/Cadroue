pub mod contract;
mod grammarian_setting;
mod grammarian_video;
mod repertoire;

use alloc::{string::String, vec::Vec};

use crate::outfitter::contract::{
    OutfitterAudioEvidence, OutfitterContract, OutfitterInclusion, OutfitterMode,
    OutfitterVideoEvidence, RepertoireContainer, RepertoireFormatSelection,
};

const OUTFITTER_COPY_WORD: &str = "Copy";
const OUTFITTER_EXCLUDE_WORD: &str = "Exclude";
pub(super) const OUTFITTER_SOURCE_WORD: &str = "Same as source";
const OUTFITTER_ALL_WORD: &str = "Include all audio tracks";

pub struct OutfitterEntrance;

impl OutfitterContract for OutfitterEntrance {
    fn outfitter_formats_read() -> Vec<RepertoireContainer> {
        repertoire::repertoire_formats_read()
    }

    fn outfitter_format_resolve(
        outfitter_container: &str,
        outfitter_extension: &str,
    ) -> RepertoireFormatSelection {
        repertoire::repertoire_format_resolve(outfitter_container, outfitter_extension)
    }

    fn outfitter_muxer_resolve(outfitter_container: &str, outfitter_output_path: &str) -> String {
        repertoire::repertoire_muxer_resolve(outfitter_container, outfitter_output_path)
    }

    fn outfitter_video_check(outfitter_probe_name: &str, outfitter_container: &str) -> bool {
        repertoire::repertoire_video_check(outfitter_probe_name, outfitter_container)
    }

    fn outfitter_audio_check(outfitter_probe_name: &str, outfitter_container: &str) -> bool {
        repertoire::repertoire_audio_check(outfitter_probe_name, outfitter_container)
    }

    fn outfitter_encoder_resolve(outfitter_probe_name: &str) -> Option<String> {
        repertoire::repertoire_encoder_resolve(outfitter_probe_name)
    }

    fn outfitter_video_resolve(
        outfitter_encoder: &str,
        outfitter_word: &str,
        outfitter_extras: &[(String, String)],
    ) -> OutfitterVideoEvidence {
        let outfitter_video_name =
            String::from(repertoire::repertoire_name_read(outfitter_encoder));
        let outfitter_video_description =
            grammarian_video::grammarian_codec_read(&outfitter_video_name);
        let outfitter_video_setting = if outfitter_video_name.is_empty() {
            None
        } else {
            grammarian_setting::grammarian_mode_find(&outfitter_video_description, outfitter_word)
                .cloned()
        };
        let outfitter_video_conflicts = match &outfitter_video_setting {
            Some(outfitter_mode) => {
                grammarian_setting::grammarian_conflicts_read(outfitter_mode, outfitter_extras)
            }
            None => Vec::new(),
        };
        OutfitterVideoEvidence {
            outfitter_video_name,
            outfitter_video_description,
            outfitter_video_setting,
            outfitter_video_conflicts,
        }
    }

    fn outfitter_audio_resolve(
        outfitter_encoder: &str,
        outfitter_word: &str,
    ) -> OutfitterAudioEvidence {
        let outfitter_audio_name = repertoire::repertoire_audio_resolve(outfitter_encoder)
            .unwrap_or_else(|| String::from(repertoire::repertoire_name_read(outfitter_encoder)));
        let outfitter_audio_description =
            grammarian_setting::grammarian_audio_read(&outfitter_audio_name);
        let outfitter_audio_setting =
            grammarian_setting::grammarian_mode_find(&outfitter_audio_description, outfitter_word)
                .cloned();
        let (outfitter_muxer_name, outfitter_muxer_description, outfitter_muxer_setting) =
            if outfitter_audio_name.is_empty() {
                let outfitter_muxer_name = String::from("aac");
                let outfitter_muxer_description =
                    grammarian_setting::grammarian_audio_read(&outfitter_muxer_name);
                let outfitter_muxer_setting = grammarian_setting::grammarian_mode_find(
                    &outfitter_muxer_description,
                    outfitter_word,
                )
                .cloned();
                (
                    outfitter_muxer_name,
                    outfitter_muxer_description,
                    outfitter_muxer_setting,
                )
            } else {
                (
                    outfitter_audio_name.clone(),
                    outfitter_audio_description.clone(),
                    outfitter_audio_setting.clone(),
                )
            };
        OutfitterAudioEvidence {
            outfitter_audio_name,
            outfitter_audio_description,
            outfitter_audio_setting,
            outfitter_muxer_name,
            outfitter_muxer_description,
            outfitter_muxer_setting,
        }
    }

    fn outfitter_mode_read(outfitter_word: &str) -> OutfitterMode {
        if outfitter_word.eq_ignore_ascii_case(OUTFITTER_COPY_WORD) {
            OutfitterMode::OutfitterModeCopying
        } else if outfitter_word.eq_ignore_ascii_case(OUTFITTER_EXCLUDE_WORD) {
            OutfitterMode::OutfitterModeExclusion
        } else {
            OutfitterMode::OutfitterModeConversion
        }
    }

    fn outfitter_inclusion_read(outfitter_stream: &str) -> OutfitterInclusion {
        if matches!(
            Self::outfitter_mode_read(outfitter_stream),
            OutfitterMode::OutfitterModeExclusion
        ) {
            OutfitterInclusion::OutfitterInclusionAbsence
        } else {
            OutfitterInclusion::OutfitterInclusionPresence
        }
    }

    fn outfitter_selection_read(outfitter_selection: &str) -> bool {
        let outfitter_word = outfitter_selection.trim();
        outfitter_word.eq_ignore_ascii_case(OUTFITTER_ALL_WORD)
            || outfitter_word.eq_ignore_ascii_case("all")
    }

    fn outfitter_source_check(outfitter_input: &str) -> bool {
        outfitter_input.chars().all(char::is_whitespace)
            || outfitter_input.eq_ignore_ascii_case(OUTFITTER_SOURCE_WORD)
    }
}
