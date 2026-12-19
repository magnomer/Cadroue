use alloc::{collections::BTreeSet, format, string::String, vec::Vec};

use cadroue_domain::nomenclator::contract::{
    NomenclatorPattern, NomenclatorPolicy, NomenclatorResolution, NomenclatorTarget,
    NomenclatorTargetRefusal,
};
use cadroue_domain::outfitter::contract::{
    RepertoireFormatIssue, RepertoireFormatMode, RepertoireFormatSelection,
};

use super::contract::{
    WharfEncoding, WharfInspection, WharfItem, WharfItemOrder, WharfItemResult, WharfKind,
    WharfRefusal, WharfRunState, WharfTrack,
};
use super::conversion::wharf_word_read;

pub(super) fn wharf_format_check(
    wharf_kind: WharfKind,
    wharf_issue: Option<&RepertoireFormatIssue>,
) -> Result<(), String> {
    if wharf_kind == WharfKind::WharfKindFix {
        return Ok(());
    }
    match wharf_issue {
        Some(RepertoireFormatIssue::RepertoireContainer) => {
            Err(String::from("Output container is not supported."))
        }
        Some(RepertoireFormatIssue::RepertoireExtension) => Err(String::from(
            "Output extension does not match the selected container.",
        )),
        Some(RepertoireFormatIssue::RepertoireSourceExtension(_)) | None => Ok(()),
    }
}

pub(super) fn wharf_result_build(
    wharf_order: &WharfItemOrder,
    wharf_encoding: WharfEncoding,
    wharf_name: Option<String>,
    wharf_resolution: NomenclatorResolution,
    wharf_bytes: Vec<i64>,
) -> WharfItemResult {
    let wharf_output_path = wharf_resolution.nomenclator_resolution_output;
    let wharf_output_name = wharf_name.unwrap_or_else(|| wharf_output_path.clone());
    let (wharf_origin, wharf_end) = match wharf_order.wharf_item_section {
        Some(wharf_section) => (
            wharf_ticks_read(wharf_section.wharf_piece_origin),
            wharf_ticks_read(wharf_section.wharf_piece_end),
        ),
        None => (
            0,
            wharf_ticks_read(wharf_order.wharf_item_duration.unwrap_or(0)),
        ),
    };
    WharfItemResult {
        wharf_result_item: WharfItem {
            wharf_identity: wharf_order.wharf_item_work,
            wharf_batch: wharf_order.wharf_item_batch,
            wharf_kind: wharf_order.wharf_item_kind,
            wharf_source: wharf_order.wharf_item_source.clone(),
            wharf_origin,
            wharf_end,
            wharf_output_name,
            wharf_output_path,
            wharf_output: wharf_encoding,
            wharf_crop: wharf_order.wharf_item_crop,
            wharf_video: wharf_order.wharf_item_video.clone(),
            wharf_audio: wharf_order.wharf_item_audio.clone(),
            wharf_merge_sources: if wharf_order.wharf_item_kind == WharfKind::WharfKindCombination {
                wharf_order.wharf_item_sources.clone()
            } else {
                Vec::new()
            },
            wharf_dossiers: wharf_order.wharf_item_dossiers.clone(),
            wharf_fix: wharf_order.wharf_item_fix.clone(),
            wharf_time: wharf_order.wharf_item_moment,
            wharf_source_bytes: wharf_bytes
                .first()
                .copied()
                .filter(|&wharf_value| wharf_value > 0),
            wharf_merge_bytes: wharf_bytes,
            wharf_source_media: wharf_order.wharf_item_media.clone(),
            wharf_run_state: WharfRunState::default(),
            wharf_tracks: wharf_order.wharf_item_tracks.clone(),
        },
        wharf_result_key: wharf_resolution.nomenclator_resolution_key,
    }
}

pub(super) fn wharf_extension_select<'target>(
    wharf_order: &'target WharfItemOrder,
    wharf_selection: &'target RepertoireFormatSelection,
    wharf_encoding_extension: &'target str,
    wharf_source_extension: &'target str,
) -> &'target str {
    if wharf_order.wharf_item_kind == WharfKind::WharfKindFix
        || wharf_selection.repertoire_format_mode == RepertoireFormatMode::RepertoireSourceMode
    {
        wharf_source_extension
    } else {
        wharf_label_select(
            &wharf_selection.repertoire_format_extension,
            wharf_label_select(wharf_encoding_extension, wharf_source_extension),
        )
    }
}

fn wharf_label_select<'target>(
    wharf_candidate: &'target str,
    wharf_default: &'target str,
) -> &'target str {
    let wharf_value = wharf_candidate.trim();
    if wharf_value.is_empty() {
        wharf_default
    } else {
        wharf_value
    }
}

pub(super) fn wharf_folder_read(
    wharf_item: &WharfItem,
    wharf_path: Option<(&str, &str)>,
) -> String {
    wharf_path
        .map(|(wharf_folder, _)| wharf_folder.trim())
        .filter(|wharf_folder| !wharf_folder.is_empty())
        .map(String::from)
        .unwrap_or_else(|| String::from(wharf_item.wharf_output.wharf_encoding_folder.trim()))
}

pub(super) fn wharf_output_read(wharf_inspection: &WharfInspection) -> Option<String> {
    if wharf_inspection.wharf_inspection_folder.is_empty()
        || wharf_inspection.wharf_inspection_base.is_empty()
    {
        return None;
    }
    let wharf_base = &wharf_inspection.wharf_inspection_base;
    let wharf_extension = &wharf_inspection.wharf_inspection_extension;
    Some(if wharf_extension.is_empty() {
        wharf_base.clone()
    } else {
        format!("{wharf_base}.{wharf_extension}")
    })
}

pub(super) fn wharf_codec_format(
    wharf_kind: &str,
    wharf_coding: &str,
    wharf_container: &str,
) -> String {
    format!(
        "The source {wharf_kind} codec '{wharf_coding}' is not compatible with the \
         '.{wharf_container}' container; choose an encoder or another container."
    )
}

pub(super) fn wharf_track_format(
    wharf_track: &WharfTrack,
    wharf_coding: &str,
    wharf_container: &str,
) -> String {
    format!(
        "The source {} track {} codec '{wharf_coding}' is not compatible with the \
         '.{wharf_container}' container; choose an encoder or another container.",
        wharf_word_read(wharf_track.wharf_track_stream),
        wharf_track.wharf_track_index
    )
}

pub(super) fn wharf_pattern_build<'target>(
    wharf_order: &'target WharfItemOrder,
    wharf_encoding: &'target WharfEncoding,
    wharf_source_stem: &'target str,
) -> NomenclatorPattern<'target> {
    let wharf_combination = wharf_order.wharf_item_kind == WharfKind::WharfKindCombination;
    let wharf_origin = wharf_label_select(&wharf_order.wharf_item_base, wharf_source_stem);
    NomenclatorPattern {
        nomenclator_pattern: &wharf_encoding.wharf_encoding_pattern,
        nomenclator_source: wharf_origin,
        nomenclator_number: (!wharf_combination).then_some(wharf_order.wharf_item_number),
        nomenclator_name: if wharf_combination {
            ""
        } else {
            &wharf_order.wharf_item_name
        },
        nomenclator_prefix: if wharf_combination {
            ""
        } else {
            &wharf_order.wharf_item_prefix
        },
        nomenclator_suffix: if wharf_combination {
            ""
        } else {
            &wharf_order.wharf_item_suffix
        },
        nomenclator_origin: (!wharf_combination).then(|| {
            wharf_order
                .wharf_item_section
                .map_or(0, |wharf_section| wharf_section.wharf_piece_origin)
        }),
        nomenclator_end: (!wharf_combination).then(|| {
            wharf_order.wharf_item_section.map_or_else(
                || wharf_order.wharf_item_duration.unwrap_or(0),
                |wharf_section| wharf_section.wharf_piece_end,
            )
        }),
        nomenclator_ticks: wharf_order.wharf_item_moment.wharf_moment_ticks,
    }
}

pub(super) fn wharf_order_build<'target>(
    wharf_destination_folder: &'target str,
    wharf_base: &'target str,
    wharf_extension: &'target str,
    wharf_exclusions: &'target BTreeSet<String>,
) -> NomenclatorTarget<'target> {
    NomenclatorTarget {
        nomenclator_target_folder: wharf_destination_folder,
        nomenclator_target_base: wharf_base,
        nomenclator_target_extension: wharf_extension,
        nomenclator_target_policy: NomenclatorPolicy::NomenclatorPolicySequence,
        nomenclator_target_suffix: "",
        nomenclator_target_paths: wharf_exclusions,
    }
}

pub(super) fn wharf_target_build<'target>(
    wharf_inspection: &'target WharfInspection,
    wharf_paths: &'target BTreeSet<String>,
) -> NomenclatorTarget<'target> {
    NomenclatorTarget {
        nomenclator_target_folder: &wharf_inspection.wharf_inspection_folder,
        nomenclator_target_base: &wharf_inspection.wharf_inspection_base,
        nomenclator_target_extension: &wharf_inspection.wharf_inspection_extension,
        nomenclator_target_policy: NomenclatorPolicy::NomenclatorPolicyOutput,
        nomenclator_target_suffix: &wharf_inspection.wharf_inspection_suffix,
        nomenclator_target_paths: wharf_paths,
    }
}

pub(super) fn wharf_refusal_format(wharf_refusal: NomenclatorTargetRefusal) -> String {
    use NomenclatorTargetRefusal::*;
    String::from(match wharf_refusal {
        NomenclatorTargetOutput => "Output path is empty.",
        NomenclatorTargetCeiling => "Could not reserve a free output path.",
        NomenclatorTargetFolder => "Output folder is invalid.",
        NomenclatorTargetLeaf => "Output file name is invalid.",
    })
}

pub(super) fn wharf_refusal_convert(wharf_refusal: NomenclatorTargetRefusal) -> WharfRefusal {
    WharfRefusal::WharfRefusalFailure(wharf_refusal_format(wharf_refusal))
}

fn wharf_ticks_read(wharf_nanoseconds: u128) -> i64 {
    i64::try_from(wharf_nanoseconds / 100).unwrap_or(i64::MAX)
}
