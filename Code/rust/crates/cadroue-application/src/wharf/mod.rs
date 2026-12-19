pub mod contract;
mod conversion;
mod merge;
mod ownership;
mod placement;
mod preflight;
mod preparation;
mod transfer;
use self::merge::{WharfMergeSource, wharf_source_create};
use self::{contract::*, conversion::*, ownership::*, placement::*, preflight::*};
use alloc::collections::{BTreeMap, BTreeSet};
use alloc::{format, string::String, sync::Arc, vec::Vec};
use cadroue_domain::forge::{ForgeEntrance as Forge, contract::ForgeContract as _};
use cadroue_domain::nomenclator::NomenclatorEntrance;
use cadroue_domain::nomenclator::contract::{NomenclatorContract as _, NomenclatorTargetRefusal};
use cadroue_domain::notary::NotaryEntrance as Notary;
use cadroue_domain::notary::contract::NotaryContract as _;
use cadroue_domain::outfitter::{OutfitterEntrance as Outfitter, contract::OutfitterContract as _};
use cadroue_domain::preset::{PresetEntrance as Preset, contract::PresetContract as _};
use cadroue_domain::supply::DomainSupply;
use cadroue_domain::surveyor::{SurveyorEntrance as Surveyor, contract::SurveyorContract as _};
use cadroue_domain::waybill::WaybillEntrance as Waybill;
use cadroue_domain::waybill::contract::{MenderIntent, WaybillContract as _, WaybillDossier};
use cadroue_domain::waybill::contract::{WaybillItem, WaybillMoment, WaybillStage, WaybillState};
const WHARF_CANDIDATE_LIMIT: usize = 10_000;
#[derive(Clone)]
pub struct WharfEntrance {
    wharf_supply: Arc<DomainSupply>,
}
macro_rules! wharf_action_run {
    ($(fn $wharf_method:ident(&$wharf_self:ident $(, $wharf_input:ident: $wharf_type:ty)* $(,)?)
        -> $wharf_output:ty => $wharf_body:expr;)+) => {$(
        fn $wharf_method(&$wharf_self $(, $wharf_input: $wharf_type)*) -> $wharf_output {
            $wharf_body
        }
    )+};
}
macro_rules! wharf_route_run {
    ($($wharf_method:ident($wharf_type:ty) -> $wharf_output:ty => $wharf_target:path;)+) => {$(
        pub(crate) fn $wharf_method(wharf_value: $wharf_type) -> $wharf_output {
            $wharf_target(wharf_value)
        }
    )+};
}
impl WharfEntrance {
    pub fn wharf_span_read(wharf_pattern: &str) -> Option<(&str, &'static str, Option<u32>)> {
        NomenclatorEntrance::nomenclator_span_read(wharf_pattern)
    }
    pub fn wharf_token_format(wharf_token: &str, wharf_count: Option<u32>) -> Option<String> {
        NomenclatorEntrance::nomenclator_token_format(wharf_token, wharf_count)
    }
    pub fn wharf_rate_read(wharf_video: &str, wharf_audio: &str) -> (Vec<String>, Vec<String>) {
        let wharf_video = Outfitter::outfitter_video_resolve(wharf_video, "", &[]);
        let wharf_audio = Outfitter::outfitter_audio_resolve(wharf_audio, "");
        let wharf_read = |wharf_modes: Vec<cadroue_domain::outfitter::contract::GrammarianMode>| {
            wharf_modes
                .into_iter()
                .map(|wharf_mode| wharf_mode.grammarian_mode_token)
                .collect()
        };
        (
            wharf_read(
                wharf_video
                    .outfitter_video_description
                    .grammarian_description_modes,
            ),
            wharf_read(
                wharf_audio
                    .outfitter_audio_description
                    .grammarian_description_modes,
            ),
        )
    }
    pub fn wharf_format_read(
        wharf_container: &str,
        wharf_extension: &str,
    ) -> (Vec<String>, Vec<String>, bool) {
        let wharf_selection = Outfitter::outfitter_format_resolve(wharf_container, wharf_extension);
        (
            Outfitter::outfitter_formats_read()
                .into_iter()
                .map(|wharf_option| wharf_option.repertoire_container_name)
                .collect(),
            wharf_selection.repertoire_extension_choices,
            wharf_selection.repertoire_format_issue.is_some(),
        )
    }
    wharf_route_run! {
        wharf_item_convert(WharfItem) -> WaybillItem => transfer::wharf_item_convert;
        wharf_item_read(WaybillItem) -> WharfItem => transfer::wharf_item_read;
        wharf_moment_read(WaybillMoment) -> WharfMoment => transfer::wharf_moment_read;
        wharf_stage_read(WaybillStage) -> WharfStage => transfer::wharf_stage_read;
        wharf_state_read(WaybillState) -> WharfState => transfer::wharf_state_read;
        wharf_fix_convert(WharfFixIntent) -> MenderIntent => transfer::wharf_fix_convert;
        wharf_finding_convert(WharfDossier) -> WaybillDossier => transfer::wharf_finding_convert;
        wharf_refusal_format(NomenclatorTargetRefusal) -> String => placement::wharf_refusal_format;
    }
    pub fn wharf_entrance_create(domain_supply: Arc<DomainSupply>) -> Self {
        Self {
            wharf_supply: domain_supply,
        }
    }
    wharf_action_run! {
        fn wharf_output_claim(&self, wharf_inspection: &WharfInspection,
            wharf_paths: &mut BTreeSet<String>)
            -> Result<(String, String, WharfDestination), String> => {
            let wharf_path = self.wharf_supply.nomenclator_path_port.as_ref();
            let wharf_policy = wharf_inspection.wharf_inspection_policy;
            if wharf_policy == WharfPolicy::WharfOutputPolicy {
                for _ in 0..WHARF_CANDIDATE_LIMIT {
                    let wharf_target = wharf_target_build(wharf_inspection, wharf_paths);
                    let wharf_resolution = NomenclatorEntrance::nomenclator_target_resolve(
                        &wharf_target, wharf_path).map_err(wharf_refusal_format)?;
                    let wharf_candidate = wharf_resolution.nomenclator_resolution_output;
                    let wharf_conflict = NomenclatorEntrance::nomenclator_source_check(
                        &wharf_candidate, &wharf_inspection.wharf_inspection_sources, wharf_path)
                        .map_err(wharf_refusal_format)?;
                    if !wharf_conflict && let Some((wharf_latch, wharf_destination)) =
                        self.wharf_destination_claim(&wharf_candidate, wharf_policy)?
                    { return Ok((wharf_candidate, wharf_latch, wharf_destination)); }
                    wharf_key_check(wharf_paths,
                        wharf_resolution.nomenclator_resolution_key)?;
                }
                return Err(String::from("Could not reserve a free output path."));
            }
            let wharf_output = wharf_inspection.wharf_inspection_output.clone();
            if wharf_output.trim().is_empty() {
                return Err(String::from("Output path is empty."));
            }
            if wharf_paths.contains(&wharf_path.nomenclator_key_read(&wharf_output)) {
                return Err(String::from("Output path is reserved by the queue."));
            }
            let Some((wharf_latch, wharf_destination)) =
                self.wharf_destination_claim(&wharf_output, wharf_policy)?
            else { return Err(String::from("Output path is already claimed.")); };
            Ok((wharf_output, wharf_latch, wharf_destination))
        };
        fn wharf_destination_claim(&self, wharf_output: &str, wharf_policy: WharfPolicy)
            -> Result<Option<(String, WharfDestination)>, String> => {
            let wharf_storage = self.wharf_supply.depot_storage_port.as_ref();
            let wharf_latch = format!("{wharf_output}{WHARF_CLAIM_SUFFIX}");
            if !wharf_storage.depot_file_claim(&wharf_latch)? { return Ok(None); }
            match wharf_storage.depot_file_claim(wharf_output) {
                Ok(true) => Ok(Some((wharf_latch, WharfDestination::WharfReservedOutput))),
                Ok(false) if wharf_policy == WharfPolicy::WharfOutputPolicy => {
                    let _ = wharf_storage.depot_file_remove(&wharf_latch); Ok(None)
                }
                Ok(false) => Ok(Some((
                    wharf_latch,
                    if wharf_policy == WharfPolicy::WharfExistingPolicy {
                        WharfDestination::WharfExistingOutput
                    } else {
                        WharfDestination::WharfReplacementOutput
                    },
                ))),
                Err(wharf_reason) => Err(wharf_reason_format(
                    wharf_reason, wharf_storage.depot_file_remove(&wharf_latch).err(), None)),
            }
        };
        fn wharf_stage_claim(&self, wharf_inspection: &WharfInspection)
            -> Result<String, String> => {
            let wharf_storage = self.wharf_supply.depot_storage_port.as_ref();
            let wharf_path = self.wharf_supply.nomenclator_path_port.as_ref();
            for wharf_attempt in 0..WHARF_CANDIDATE_LIMIT {
                let wharf_stage = NomenclatorEntrance::nomenclator_staging_format(
                    &wharf_inspection.wharf_inspection_folder,
                    &wharf_inspection.wharf_inspection_work,
                    &wharf_inspection.wharf_inspection_extension, wharf_attempt, wharf_path,
                ).map_err(wharf_refusal_format)?;
                if wharf_storage.depot_file_claim(&wharf_stage)? { return Ok(wharf_stage); }
            }
            Err(String::from("Could not reserve a free staging path."))
        };
        fn wharf_merge_measure(&self, wharf_sources: &[String]) -> Vec<i64> => {
            let wharf_storage = self.wharf_supply.depot_storage_port.as_ref();
            wharf_sources.iter().map(|wharf_path|
                wharf_storage.depot_file_measure(wharf_path)
                    .and_then(|wharf_bytes| i64::try_from(wharf_bytes).ok()).unwrap_or_default()
            ).collect()
        };
        fn wharf_merge_read(&self, wharf_probe: &str, wharf_item: &WharfItem,
            wharf_cancellation: &(dyn Fn() -> bool + Send + Sync))
            -> Result<(Vec<WharfMergeSource>, Option<WharfMedia>), WharfRefusal> => {
            let mut wharf_media = None;
            let wharf_notary = self.wharf_supply.notary_acquisition_port.as_ref();
            let mut wharf_sources = Vec::with_capacity(wharf_item.wharf_merge_sources.len());
            for wharf_source in &wharf_item.wharf_merge_sources {
                if wharf_cancellation() { return Err(WharfRefusal::WharfRefusalCancellation); }
                let wharf_observation = wharf_notary
                    .notary_observation_read(wharf_probe, wharf_source_create(wharf_source),
                        wharf_cancellation)
                    .map_err(|wharf_refusal| wharf_probe_convert(wharf_source, wharf_refusal,
                        wharf_cancellation()))?;
                let mut wharf_entry = merge::wharf_source_build(wharf_source, &wharf_observation);
                let wharf_summary = Notary::notary_summary_resolve(wharf_observation)
                    .map_err(|wharf_invalidity| WharfRefusal::WharfRefusalFailure(format!(
                        "Invalid merge source '{wharf_source}': {wharf_invalidity:?}")))?;
                merge::wharf_summary_apply(&mut wharf_entry, &wharf_summary);
                if wharf_item.wharf_merge_sources.len() == 1 {
                    wharf_media = Some(transfer::wharf_media_read(wharf_summary));
                }
                wharf_sources.push(wharf_entry);
            } (!wharf_cancellation()).then_some((wharf_sources, wharf_media))
                .ok_or(WharfRefusal::WharfRefusalCancellation)
        };
    }
}
impl WharfContract for WharfEntrance {
    wharf_action_run! {
        fn wharf_item_create(&self, wharf_order: &WharfItemOrder,
            wharf_exclusions: &BTreeSet<String>, wharf_sequence: &mut BTreeMap<String, usize>)
            -> Result<WharfItemResult, String> => {
            if let Some(wharf_section) = wharf_order.wharf_item_section
                && !Surveyor::surveyor_visibility_check(wharf_section.wharf_piece_origin,
                    wharf_section.wharf_piece_end, wharf_section.wharf_piece_concealment)
            { return Err(String::from("Section is hidden or empty.")); }
            let wharf_path = self.wharf_supply.nomenclator_path_port.as_ref();
            let wharf_profile = wharf_profile_convert(&wharf_order.wharf_item_profile);
            let wharf_encoding = wharf_encoding_build(Preset::preset_encoding_read(&wharf_profile));
            let (wharf_folder, wharf_leaf) = wharf_path
                .nomenclator_path_split(&wharf_order.wharf_item_source).unwrap_or(("", ""));
            let wharf_destination = Waybill::waybill_folder_resolve(
                &wharf_encoding.wharf_encoding_location, &wharf_profile.preset_folders,
                wharf_folder, wharf_path).map_err(wharf_refusal_format)?;
            let wharf_selection = Outfitter::outfitter_format_resolve(
                &wharf_encoding.wharf_encoding_container, &wharf_encoding.wharf_encoding_extension);
            wharf_format_check(wharf_order.wharf_item_kind,
                wharf_selection.repertoire_format_issue.as_ref())?;
            let (wharf_stem, wharf_extension) =
                NomenclatorEntrance::nomenclator_stem_split(wharf_leaf);
            let wharf_value = NomenclatorEntrance::nomenclator_extension_normalize(
                wharf_extension_select(wharf_order, &wharf_selection,
                    &wharf_encoding.wharf_encoding_extension, wharf_extension));
            let wharf_base = NomenclatorEntrance::nomenclator_pattern_format(
                &wharf_pattern_build(wharf_order, &wharf_encoding, wharf_stem))
                .map_err(|_| String::from("Output file name is invalid."))?;
            let wharf_target = wharf_order_build(
                &wharf_destination, &wharf_base, wharf_value, wharf_exclusions);
            let wharf_resolution = NomenclatorEntrance::nomenclator_sequence_resolve(
                &wharf_target, wharf_path, wharf_sequence).map_err(wharf_refusal_format)?;
            let wharf_name = wharf_path
                .nomenclator_path_split(&wharf_resolution.nomenclator_resolution_output)
                .map(|(_, wharf_leaf)| String::from(wharf_leaf));
            let wharf_bytes = if wharf_order.wharf_item_kind == WharfKind::WharfKindCombination {
                self.wharf_merge_measure(&wharf_order.wharf_item_sources)
            } else { Vec::new() };
            Ok(wharf_result_build(wharf_order, wharf_encoding,
                wharf_name, wharf_resolution, wharf_bytes))
        };
        fn wharf_preview_read(&self, wharf_crop: WharfCrop, wharf_color: WharfColorIntent,
            wharf_audio: WharfAudioIntent) -> (String, String) => {
            let wharf_process = self.wharf_supply.job_process_port.as_ref();
            let (wharf_adjustments, wharf_chain) = Forge::forge_preview_build(
                &preparation::wharf_crop_convert(wharf_crop),
                &preparation::wharf_color_convert(wharf_color),
                &preparation::wharf_audio_convert(wharf_audio));
            (wharf_process.job_picture_format(&wharf_adjustments), wharf_chain.map(|wharf_entry|
                wharf_process.job_chain_format(&wharf_entry)).unwrap_or_default())
        };
        fn wharf_allocation_read(&self, wharf_preparation: WharfPreparation)
            -> Result<WharfAllocation, String> => {
            let mut wharf_preparation = wharf_preparation;
            let wharf_inspection = &wharf_preparation.wharf_preparation_inspection;
            let wharf_storage = self.wharf_supply.depot_storage_port.as_ref();
            wharf_storage.depot_folder_prepare(&wharf_inspection.wharf_inspection_folder)?;
            let (wharf_output, wharf_latch, wharf_destination) =
                self.wharf_output_claim(wharf_inspection,
                    &mut wharf_preparation.wharf_preparation_registry)?;
            match self.wharf_stage_claim(wharf_inspection) {
                Ok(wharf_target) => Ok(wharf_allocation_create(
                    wharf_preparation, wharf_output, wharf_latch, wharf_target, wharf_destination)),
                Err(wharf_reason) => Err(wharf_reason_format(wharf_reason,
                    (wharf_destination == WharfDestination::WharfReservedOutput)
                        .then(|| wharf_storage.depot_file_remove(&wharf_output).err()).flatten(),
                    wharf_storage.depot_file_remove(&wharf_latch).err())),
            }
        };
        fn wharf_cleanup_create(&self, wharf_allocation: &WharfAllocation) -> WharfCleanup =>
            wharf_cleanup_create(wharf_allocation);
        fn wharf_attempt_clear(&self, wharf_cleanup: &WharfCleanup) -> Vec<WharfPendingCleanup> => {
            let wharf_storage = self.wharf_supply.depot_storage_port.as_ref();
            wharf_cleanup_read(wharf_cleanup).into_iter().filter_map(|(wharf_kind, wharf_path)| {
                let wharf_scratch = wharf_kind == WharfArtifact::WharfScratchArtifact;
                let wharf_reason = if wharf_scratch {
                    wharf_storage.depot_folder_clear(&wharf_path)
                } else { wharf_storage.depot_file_remove(&wharf_path) }.err()?;
                Some(WharfPendingCleanup {
                    wharf_cleanup_path: wharf_path,
                    wharf_cleanup_reason: wharf_reason,
                })
            }).collect()
        };
        fn wharf_preparation_read(&self, wharf_probe: &str, wharf_item: &WharfItem,
            wharf_target: &WharfTarget, wharf_cancellation: &(dyn Fn() -> bool + Send + Sync))
            -> Result<WharfPreparation, WharfRefusal> => {
        if wharf_cancellation() {
            return Err(WharfRefusal::WharfRefusalCancellation);
        }
        let wharf_path = self.wharf_supply.nomenclator_path_port.as_ref();
        let wharf_storage = self.wharf_supply.depot_storage_port.as_ref();
        let wharf_notary = self.wharf_supply.notary_acquisition_port.as_ref();
        let wharf_output = &wharf_item.wharf_output;
        let wharf_explicit_flag = wharf_explicit_check(wharf_item);
        let wharf_waybill = Self::wharf_item_convert(wharf_item.clone());
        let wharf_status = Forge::forge_status_read(&wharf_waybill);
        let (wharf_merge_sources, wharf_media) =
        if wharf_item.wharf_kind == WharfKind::WharfKindCombination {
            self.wharf_merge_read(wharf_probe, wharf_item, wharf_cancellation)?
        } else {
            (Vec::new(), None)
        };
        let mut wharf_inspection = wharf_inspection_build(
            wharf_item,
            wharf_target,
            wharf_folder_read(
                wharf_item,
                wharf_path.nomenclator_path_split(&wharf_item.wharf_output_path),
            ),
            NomenclatorEntrance::nomenclator_extension_normalize(
                &wharf_target.wharf_target_extension,
            ),
            Preset::preset_policy_read(&wharf_output.wharf_encoding_collision),
        );
        if let Some(wharf_leaf) = wharf_output_read(&wharf_inspection) {
            wharf_inspection.wharf_inspection_output = wharf_path
                .nomenclator_path_read(&wharf_inspection.wharf_inspection_folder, &wharf_leaf)
                .map_err(wharf_refusal_convert)?
                .0;
        }
        let wharf_equality = !wharf_inspection.wharf_inspection_output.is_empty()
            && NomenclatorEntrance::nomenclator_source_check(
                &wharf_inspection.wharf_inspection_output,
                &wharf_inspection.wharf_inspection_sources,
                wharf_path,
            )
            .map_err(wharf_refusal_convert)?;
        let wharf_source_presence = wharf_item.wharf_kind == WharfKind::WharfKindCombination
            || wharf_storage.depot_file_exist(&wharf_item.wharf_source);
        if wharf_cancellation() {
            return Err(WharfRefusal::WharfRefusalCancellation);
        }
        let wharf_observation = if wharf_probe_check(
            wharf_item,
            &wharf_status,
            wharf_source_presence,
            &wharf_inspection,
        ) {
            wharf_observation_resolve(
                wharf_notary.notary_observation_read(
                    wharf_probe,
                    wharf_source_create(&wharf_item.wharf_source),
                    wharf_cancellation,
                ),
                wharf_cancellation(),
                wharf_explicit_flag,
            )?
        } else {
            None
        };
        let wharf_extension = &wharf_inspection.wharf_inspection_extension;
        let wharf_fitness = wharf_fitness_read(
            wharf_item,
            wharf_extension,
            &wharf_status,
            &wharf_merge_sources,
            wharf_observation.as_ref(),
        );
        let wharf_video_refusal = wharf_fitness
            .wharf_fitness_video
            .as_deref()
            .filter(|wharf_coding| {
                !Outfitter::outfitter_video_check(wharf_coding, wharf_extension)
            });
        let wharf_audio_refusal = wharf_fitness.wharf_fitness_audio.iter().map(String::as_str)
            .find(|wharf_coding| !Outfitter::outfitter_audio_check(wharf_coding, wharf_extension));
        let wharf_track_refusal = wharf_fitness.wharf_fitness_refusal.or_else(|| {
            wharf_fitness.wharf_fitness_tracks.iter()
                .find(|(wharf_track, wharf_coding)| match wharf_track.wharf_track_stream {
                    WharfStream::WharfStreamVideo =>
                        !Outfitter::outfitter_video_check(wharf_coding, wharf_extension),
                    WharfStream::WharfStreamAudio =>
                        !Outfitter::outfitter_audio_check(wharf_coding, wharf_extension),
                })
                .map(|(wharf_track, wharf_coding)| {
                    wharf_track_format(wharf_track, wharf_coding, wharf_extension)
                })
        });
        wharf_preparation_build(WharfPreflightInput {
            wharf_item, wharf_source_presence, wharf_merge_status: wharf_status,
            wharf_input_equality: wharf_equality, wharf_video_refusal,
            wharf_audio_refusal, wharf_track_refusal,
            wharf_merge_sources, wharf_inspection, wharf_media,
            wharf_bytes: self.wharf_merge_measure(&wharf_item.wharf_merge_sources),
        })
        };
    }
}
