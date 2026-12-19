use alloc::{string::String, vec::Vec};

use crate::nomenclator::contract::NomenclatorLocation;
use crate::notary::contract::{NOTARY_SECOND_SCALE, NotaryPresence, NotarySize};
use crate::waybill::contract::{
    AcousticianEntry, AcousticianLeveling, AcousticianStage, ColoristEffects, FramerEdges,
    FramerExtent, FramerSource, WAYBILL_TICK_SCALE, WaybillChain, WaybillFolderSelection,
    WaybillItem, WaybillKind, WaybillMoment, WaybillVideoProjection,
};

pub(super) fn waybill_instant_read(waybill_moment: WaybillMoment) -> i128 {
    i128::from(waybill_moment.waybill_moment_ticks)
        - i128::from(waybill_moment.waybill_moment_offset) * 600_000_000
}

pub(super) fn waybill_source_read(waybill_item: &WaybillItem) -> Option<FramerSource> {
    let waybill_media = waybill_item.waybill_source_media.as_ref()?;
    let (waybill_width, waybill_height) = match waybill_media.notary_summary_size {
        NotarySize::NotarySizeDimensions {
            notary_size_width,
            notary_size_height,
        }
        | NotarySize::NotarySizeMultiplicity {
            notary_size_width: Some(notary_size_width),
            notary_size_height: Some(notary_size_height),
        } => (
            i32::try_from(notary_size_width).unwrap_or(0),
            i32::try_from(notary_size_height).unwrap_or(0),
        ),
        _ => (0, 0),
    };
    Some(FramerSource {
        framer_source_extent: FramerExtent {
            framer_extent_width: waybill_width,
            framer_extent_height: waybill_height,
        },
        framer_source_video: waybill_media.notary_summary_video
            == NotaryPresence::NotaryPresenceExistence,
    })
}

pub(super) fn waybill_video_build(
    waybill_video_flag: bool,
    waybill_video_edges: FramerEdges,
    waybill_crop_activity: bool,
    waybill_video_effects: ColoristEffects,
) -> WaybillVideoProjection {
    WaybillVideoProjection {
        waybill_video_edges,
        waybill_crop_activity: waybill_video_flag && waybill_crop_activity,
        waybill_color_activity: !waybill_video_effects.colorist_effects_entries.is_empty(),
        waybill_video_effects,
    }
}

pub(super) fn waybill_chain_create(waybill_entries: Vec<AcousticianEntry>) -> WaybillChain {
    let mut waybill_passes = waybill_entries.iter().filter(|waybill_entry| {
        matches!(
            waybill_entry
                .acoustician_entry_output
                .acoustician_output_stage,
            AcousticianStage::AcousticianStageLoudness(AcousticianLeveling {
                acoustician_dual_switch: true,
                ..
            })
        )
    });
    let waybill_pass = waybill_passes
        .next()
        .filter(|_| waybill_passes.next().is_none());
    WaybillChain {
        waybill_chain_pass: waybill_pass.map(|waybill_entry| waybill_entry.acoustician_entry_index),
        waybill_chain_entries: waybill_entries,
    }
}

pub(super) fn waybill_duration_read(waybill_item: &WaybillItem, waybill_merge_seconds: f64) -> f64 {
    let waybill_combination_flag = waybill_item.waybill_kind == WaybillKind::WaybillKindCombination
        || waybill_item.waybill_merge_sources.len() > 1;
    let waybill_media_seconds = match waybill_item.waybill_run_state.waybill_run_media.as_ref() {
        Some(waybill_media) => Some(waybill_media),
        None if waybill_combination_flag => None,
        None => waybill_item.waybill_source_media.as_ref(),
    }
    .and_then(|waybill_media| waybill_media.notary_summary_duration)
    .map(|waybill_duration| waybill_duration as f64 * NOTARY_SECOND_SCALE)
    .unwrap_or(0.0);
    if waybill_item.waybill_kind == WaybillKind::WaybillKindCombination {
        return if waybill_merge_seconds > 0.0 {
            waybill_merge_seconds
        } else {
            waybill_media_seconds
        };
    }
    let waybill_span = waybill_item
        .waybill_end
        .saturating_sub(waybill_item.waybill_origin);
    if waybill_span > 0 {
        waybill_span as f64 * WAYBILL_TICK_SCALE
    } else {
        waybill_media_seconds
    }
}

pub(super) fn waybill_location_read<'selection>(
    waybill_location: &str,
    waybill_folders: &'selection WaybillFolderSelection,
) -> (NomenclatorLocation, &'selection str) {
    match waybill_location.trim() {
        "Subfolder" => (
            NomenclatorLocation::NomenclatorLocationSubfolder,
            waybill_folders.waybill_folder_subfolder.as_str(),
        ),
        "Sibling" => (
            NomenclatorLocation::NomenclatorLocationSibling,
            waybill_folders.waybill_folder_sibling.as_str(),
        ),
        "Custom location" | "Custom folder" => (
            NomenclatorLocation::NomenclatorLocationCustom,
            waybill_folders.waybill_folder_custom.as_str(),
        ),
        _ => (NomenclatorLocation::NomenclatorLocationSource, ""),
    }
}

pub(super) fn waybill_folder_select(
    waybill_location: &str,
    waybill_folders: &WaybillFolderSelection,
) -> String {
    let (_, waybill_folder) = waybill_location_read(waybill_location, waybill_folders);
    if waybill_folder.trim().is_empty() {
        String::new()
    } else {
        String::from(waybill_folder)
    }
}
