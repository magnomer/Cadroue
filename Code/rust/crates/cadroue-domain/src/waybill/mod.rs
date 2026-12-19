mod acoustician;
mod colorist;
pub mod contract;
mod framer;
mod item;
mod pathologist;
mod salvage;

use alloc::{string::String, vec::Vec};
use core::num::NonZeroU32;

use self::acoustician::{AcousticianContract as _, AcousticianEntrance};
use self::colorist::{ColoristContract as _, ColoristEntrance};
use self::framer::{FramerContract as _, FramerEntrance};
use self::pathologist::{PathologistContract as _, PathologistEntrance};
use crate::nomenclator::contract::{NomenclatorPathPort, NomenclatorTargetRefusal};
use crate::notary::contract::NotarySample;
use crate::waybill::contract::*;

pub struct WaybillEntrance;

impl WaybillContract for WaybillEntrance {
    fn waybill_folder_select(
        waybill_location: &str,
        waybill_folders: &WaybillFolderSelection,
    ) -> String {
        item::waybill_folder_select(waybill_location, waybill_folders)
    }

    fn waybill_folder_resolve(
        waybill_location: &str,
        waybill_folders: &WaybillFolderSelection,
        waybill_source_folder: &str,
        nomenclator_path_port: &dyn NomenclatorPathPort,
    ) -> Result<String, NomenclatorTargetRefusal> {
        let (waybill_mode, waybill_folder) =
            item::waybill_location_read(waybill_location, waybill_folders);
        nomenclator_path_port.nomenclator_folder_resolve(
            waybill_source_folder,
            waybill_mode,
            waybill_folder,
        )
    }

    fn waybill_intent_resolve(colorist_intent: &ColoristIntent) -> ColoristEffects {
        ColoristEntrance::colorist_intent_resolve(colorist_intent)
    }

    fn waybill_video_resolve(waybill_item: &WaybillItem) -> WaybillVideoProjection {
        let (waybill_video_edges, waybill_video_flag) =
            match item::waybill_source_read(waybill_item) {
                Some(waybill_crop_source) => (
                    FramerEntrance::framer_edges_resolve(
                        waybill_item.waybill_crop.framer_intent_edges,
                        waybill_crop_source,
                        waybill_item.waybill_crop.framer_intent_rotation,
                    ),
                    waybill_crop_source.framer_source_video,
                ),
                None => (waybill_item.waybill_crop.framer_intent_edges, false),
            };
        item::waybill_video_build(
            waybill_video_flag,
            waybill_video_edges,
            FramerEntrance::framer_intent_check(&FramerIntent {
                framer_intent_edges: waybill_video_edges,
                ..waybill_item.waybill_crop
            }),
            ColoristEntrance::colorist_intent_resolve(&waybill_item.waybill_video),
        )
    }

    fn waybill_chain_resolve(
        acoustician_intent: &AcousticianIntent,
        waybill_sample: Option<u32>,
    ) -> WaybillChain {
        let waybill_entries = AcousticianEntrance::acoustician_intent_resolve(
            acoustician_intent,
            waybill_sample.and_then(NonZeroU32::new),
        );
        item::waybill_chain_create(waybill_entries)
    }

    fn waybill_instant_read(waybill_moment: WaybillMoment) -> i128 {
        item::waybill_instant_read(waybill_moment)
    }

    fn waybill_duration_read(waybill_item: &WaybillItem, waybill_merge_seconds: f64) -> f64 {
        item::waybill_duration_read(waybill_item, waybill_merge_seconds)
    }

    fn waybill_finding_resolve(diagnosis_facts: DiagnosisFacts) -> Vec<PathologistFinding> {
        PathologistEntrance::pathologist_finding_resolve(diagnosis_facts)
    }

    fn waybill_finding_select(
        pathologist_findings: Vec<PathologistFinding>,
        pathologist_kinds: &[PathologistKind],
    ) -> Vec<PathologistFinding> {
        PathologistEntrance::pathologist_finding_select(pathologist_findings, pathologist_kinds)
    }

    fn waybill_fix_select(
        waybill_intent: &MenderIntent,
        waybill_dossiers: &[WaybillDossier],
    ) -> MenderSelection {
        let waybill_active_dossiers =
            salvage::mender_selection_read(waybill_intent, waybill_dossiers);
        let waybill_selection_list =
            PathologistEntrance::pathologist_finding_sort(&waybill_active_dossiers);
        let waybill_selection_slice = waybill_selection_list.len() < waybill_active_dossiers.len();
        MenderSelection {
            mender_selection_list: waybill_selection_list,
            mender_selection_slice: waybill_selection_slice,
        }
    }

    fn waybill_stagnation_check(
        waybill_prior_list: &[WaybillDossier],
        waybill_current: &[WaybillDossier],
    ) -> bool {
        salvage::mender_stagnation_check(waybill_prior_list, waybill_current)
    }

    fn waybill_fix_validate(
        waybill_source_video: bool,
        waybill_output_video: Option<bool>,
        waybill_verification_flag: bool,
        waybill_slice_flag: bool,
    ) -> WaybillState {
        salvage::mender_validation_resolve(
            waybill_source_video,
            waybill_output_video,
            waybill_verification_flag,
            waybill_slice_flag,
        )
    }

    fn waybill_salvage_check(waybill_intent: &MenderIntent) -> bool {
        salvage::mender_salvage_check(waybill_intent)
    }

    fn waybill_span_resolve(waybill_packets: &[NotarySample]) -> Vec<MenderSpan> {
        salvage::mender_span_resolve(waybill_packets)
    }

    fn waybill_salvage_select(
        waybill_spans: &[MenderSpan],
        waybill_mode: MenderSalvageMode,
    ) -> Vec<MenderSpan> {
        salvage::mender_salvage_select(waybill_spans, waybill_mode)
    }
}
