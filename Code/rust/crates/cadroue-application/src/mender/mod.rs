mod checkup;
pub mod contract;
mod repair;

use self::checkup::CheckupEntrance;
use self::checkup::contract::{CheckupContract as _, CheckupPort};
use self::{contract::*, repair::*};
use crate::job::JobEntrance as Job;
use crate::job::contract::JobStageResult::{JobStageCancellation, JobStageCompletion};
use crate::job::contract::{JobExecution, JobStageResult};
use crate::marshal::MarshalEntrance;
use crate::marshal::contract::{MarshalContract as _, MarshalStatus, MarshalToken};
use crate::wharf::WharfEntrance as Wharf;
use crate::wharf::contract::{WharfAllocation, WharfCleanup, WharfItem};
use alloc::{collections::BTreeSet, string::String, sync::Arc, vec::Vec};
use cadroue_domain::cache::contract::{CacheKind::CacheKindFinding, CacheStamp};
use cadroue_domain::forge::ForgeEntrance as Forge;
use cadroue_domain::forge::contract::{ForgeContract as _, job_process::JobProcessRecipe};
use cadroue_domain::nomenclator::{NomenclatorEntrance, contract::NomenclatorContract as _};
use cadroue_domain::notary::contract::{NotaryObservation, NotaryRefusal};
use cadroue_domain::supply::DomainSupply;
use cadroue_domain::waybill::WaybillEntrance as Waybill;
use cadroue_domain::waybill::contract::WaybillContract as _;
use cadroue_domain::waybill::contract::{CheckupReading, CheckupRefusal, DiagnosisFacts};
use cadroue_domain::waybill::contract::{MenderSpan, PathologistFinding, PathologistKind};
use core::sync::atomic::{AtomicBool, Ordering};

const MENDER_CLAIM_LIMIT: usize = 10_000;
#[derive(Clone, Copy)]
struct MenderTool<'tool> {
    mender_encoder: &'tool str,
    mender_probe: &'tool str,
    mender_level: &'tool str,
    mender_supply: &'tool DomainSupply,
    mender_gate: &'tool (dyn Fn() -> bool + Send + Sync),
}
macro_rules! mender_action_run {
    ($(fn $mender_method:ident(
        $mender_self:ident $(, $mender_input:ident: $mender_type:ty)* $(,)?
    ) -> $mender_output:ty => $mender_body:expr;)+) => {$(
        fn $mender_method($mender_self $(, $mender_input: $mender_type)*) -> $mender_output {
            $mender_body
        }
    )+};
    ($(fn $mender_method:ident(
        &$mender_self:ident $(, $mender_input:ident: $mender_type:ty)* $(,)?
    ) -> $mender_output:ty => $mender_body:expr;)+) => {$(
        fn $mender_method(&$mender_self $(, $mender_input: $mender_type)*) -> $mender_output {
            $mender_body
        }
    )+};
}

impl<'tool> MenderTool<'tool> {
    mender_action_run! {
        fn mender_recipe_apply(self, mender_recipe: &JobProcessRecipe)
            -> Result<(), JobStageResult> =>
            Job::job_answer_resolve(self.mender_supply.job_process_port.job_process_run(
                self.mender_encoder, self.mender_level, mender_recipe,
                self.mender_gate, &mut |_| {},
            )).map(|_| ());
        fn mender_probe_read(self, mender_path: &str) -> Result<NotaryObservation, NotaryRefusal> =>
            self.mender_supply.notary_acquisition_port.notary_observation_read(
                self.mender_probe, mender_source_create(mender_path), self.mender_gate);
        fn mender_stage_publish(self, mender_temp: &str, mender_output: &str)
            -> Result<(), JobStageResult> => {
            mender_cancellation_check((self.mender_gate)())?;
            let mender_port = self.mender_supply.depot_storage_port.as_ref();
            mender_size_check(mender_port.depot_file_measure(mender_temp))?;
            self.mender_probe_read(mender_temp).map_err(|mender_refusal|
                mender_probe_resolve(mender_refusal, (self.mender_gate)()))?;
            mender_cancellation_check((self.mender_gate)())?;
            mender_port.depot_file_move(mender_temp, mender_output, true)
                .map_err(mender_failure_build)
        };
        fn mender_span_scan(self, mender_input: &str)
            -> Result<Vec<MenderSpan>, JobStageResult> => {
            if !self.mender_supply.depot_storage_port.depot_file_exist(mender_input) {
                return Ok(Vec::new());
            }
            let mender_samples = self.mender_supply.notary_anchor_port
                .notary_damage_scan(self.mender_probe, mender_source_create(mender_input),
                    self.mender_gate)
                .map_err(|mender_refusal| {
                    mender_probe_resolve(mender_refusal, (self.mender_gate)())
                })?;
            let mender_spans = Waybill::waybill_span_resolve(&mender_samples);
            if !mender_spans.is_empty() { return Ok(mender_spans); }
            self.mender_probe_read(mender_input)
                .map(|mender_observation| mender_fallback_create(&mender_observation))
                .map_err(|mender_refusal| {
                    mender_probe_resolve(mender_refusal, (self.mender_gate)())
                })
        };
        fn mender_path_claim(self, mender_parts: (&str, &str, &str), mender_sources: &[String],
            mender_keys: &mut BTreeSet<String>) -> Result<String, String> => {
            let mender_path = self.mender_supply.nomenclator_path_port.as_ref();
            let mender_port = self.mender_supply.depot_storage_port.as_ref();
            for _ in 0..MENDER_CLAIM_LIMIT {
                let mender_target = mender_target_create(mender_parts, mender_keys);
                let mender_resolution = NomenclatorEntrance::nomenclator_target_resolve(
                    &mender_target, mender_path).map_err(Wharf::wharf_refusal_format)?;
                let mender_output = mender_resolution.nomenclator_resolution_output;
                let mender_conflict = !mender_sources.is_empty()
                    && NomenclatorEntrance::nomenclator_source_check(
                        &mender_output, mender_sources, mender_path)
                        .map_err(Wharf::wharf_refusal_format)?;
                if !mender_conflict && mender_port.depot_file_claim(&mender_output)? {
                    return Ok(mender_output);
                }
                mender_key_check(mender_keys, mender_resolution.nomenclator_resolution_key)?;
            }
            Err(String::from("Unable to reserve a temporary file."))
        };
    }
}

#[derive(Clone)]
pub struct MenderEntrance {
    mender_supply: Arc<DomainSupply>,
    mender_checkup: CheckupEntrance,
    marshal_entrance: MarshalEntrance,
}

impl MenderEntrance {
    pub fn mender_entrance_create(domain_supply: Arc<DomainSupply>) -> Self {
        Self {
            mender_checkup: CheckupEntrance::checkup_entrance_create(),
            marshal_entrance: MarshalEntrance::marshal_entrance_create(Arc::clone(&domain_supply)),
            mender_supply: domain_supply,
        }
    }
}

impl CheckupPort for MenderEntrance {
    mender_action_run! {
        fn checkup_stamp_read(&self, checkup_path: &str, checkup_duration: u64)
            -> Result<CacheStamp, String> =>
            self.mender_supply.cache_store_port.cache_stamp_read(checkup_path, checkup_duration);
        fn checkup_entry_read(&self, checkup_seal: &CacheStamp)
            -> Result<Option<Vec<u8>>, String> =>
            self.mender_supply.cache_store_port.cache_entry_read(CacheKindFinding, checkup_seal);
        fn checkup_entry_save(&self, checkup_seal: &CacheStamp, checkup_bytes: &[u8])
            -> Result<bool, String> => self.mender_supply.cache_store_port.cache_entry_save(
                CacheKindFinding, checkup_seal, checkup_bytes);
        fn checkup_source_scan(&self, checkup_encoder: &str, checkup_probe: &str,
            checkup_path: &str, checkup_gate: &(dyn Fn() -> bool + Send + Sync))
            -> Result<CheckupReading, CheckupRefusal> =>
            self.mender_supply.checkup_scan_port.checkup_source_scan(
                checkup_encoder, checkup_probe, checkup_path, checkup_gate);
        fn checkup_finding_resolve(&self, checkup_facts: DiagnosisFacts)
            -> Vec<PathologistFinding> => Waybill::waybill_finding_resolve(checkup_facts);
        fn checkup_finding_select(&self, checkup_findings: Vec<PathologistFinding>,
            checkup_kinds: &[PathologistKind]) -> Vec<PathologistFinding> =>
            Waybill::waybill_finding_select(checkup_findings, checkup_kinds);
    }
}

impl MenderContract for MenderEntrance {
    mender_action_run! {
        fn mender_finding_read(&self, mender_path: &str, mender_duration: f64,
            mender_kinds: &[MenderKind]) -> Option<Vec<MenderFinding>> => self.mender_checkup
            .checkup_finding_read(self, mender_path, mender_duration, mender_kinds);
        fn mender_drain_run(&self, mender_token_list: &[MarshalToken], mender_timeout: u64)
            -> Vec<MarshalStatus> =>
            self.marshal_entrance.marshal_drain_run(mender_token_list, mender_timeout);
        fn mender_finding_scan(&self, mender_order: MenderScanOrder,
            mender_cancellation: Arc<AtomicBool>, mender_progress: Arc<dyn Fn(f64) + Send + Sync>,
            mender_wake: MenderScanWake) -> Result<MarshalToken, String> => {
            let mender_entrance = self.clone();
            self.marshal_entrance.marshal_task_start(mender_cancellation, move |mender_flag| {
                Some(mender_entrance.mender_checkup.checkup_finding_scan(&mender_entrance,
                    &mender_order, &|| mender_flag.load(Ordering::SeqCst),
                    &mut |mender_fraction| mender_progress(mender_fraction)))
            }, Some(mender_wake))
        };
        fn mender_salvage_run(&self, mender_encoder: &str, mender_probe: &str,
            mender_execution: &JobExecution,
            mender_allocation: &WharfAllocation, mender_result: &JobStageResult,
            mender_gate: &(dyn Fn() -> bool + Send + Sync),
        ) -> MenderSalvageAnswer => {
            let mut mender_outputs = Vec::new();
            let mender_outcome = (|| {
                mender_salvage_check(mender_result, mender_gate())?;
                let mender_tool = MenderTool {
                    mender_encoder, mender_probe,
                    mender_level: &mender_execution.job_execution_level,
                    mender_supply: &self.mender_supply, mender_gate,
                };
                let mender_item = &mender_execution.job_execution_item;
                let mender_port = self.mender_supply.depot_storage_port.as_ref();
                let mender_intent = Wharf::wharf_fix_convert(mender_item.wharf_fix.clone());
                let Some((mender_candidate, mender_repaired_flag)) = mender_source_select(
                    mender_item, mender_allocation, mender_result,
                    Waybill::waybill_salvage_check(&mender_intent),
                ) else { return Ok(()); };
                let mender_input = if !mender_repaired_flag
                    || mender_port.depot_file_exist(mender_candidate)
                { mender_candidate } else { &mender_item.wharf_source };
                let mender_spans = mender_tool.mender_span_scan(mender_input)?;
                mender_cancellation_check(mender_gate())?;
                let mender_selection = Waybill::waybill_salvage_select(
                    &mender_spans, mender_intent.mender_intent_salvage.mender_salvage_mode,
                );
                if mender_selection.is_empty() { return Ok(()); }
                let mender_parts = self.mender_supply.nomenclator_path_port
                    .nomenclator_path_split(&mender_item.wharf_source);
                let mender_leaf = mender_parts.map_or(mender_item.wharf_source.as_str(),
                    |(_, mender_part)| mender_part);
                let (mender_base, mender_spec) = mender_salvage_read(
                    mender_allocation, mender_parts,
                    NomenclatorEntrance::nomenclator_stem_split(mender_leaf),
                );
                mender_port.depot_folder_prepare(mender_base.0).map_err(mender_failure_build)?;
                let mut mender_keys = BTreeSet::new();
                let mender_sources = core::slice::from_ref(&mender_item.wharf_source);
                let mender_spec_parts = (mender_spec.0, mender_spec.1.as_str(), mender_spec.2);
                for mender_span in &mender_selection {
                    mender_cancellation_check(mender_gate())?;
                    let Some((mender_origin, mender_length)) = mender_bounds_read(*mender_span)
                    else { continue; };
                    let mender_output = mender_tool
                        .mender_path_claim(mender_base, mender_sources, &mut mender_keys)
                        .map_err(mender_failure_build)?;
                    let mender_temp = mender_tool
                        .mender_path_claim(mender_spec_parts, &[], &mut BTreeSet::new())
                        .map_err(|mender_reason| {
                            let _ = mender_port.depot_file_remove(&mender_output);
                            mender_failure_build(mender_reason)
                        })?;
                    let mender_stage_result = mender_tool.mender_recipe_apply(
                        &Forge::forge_salvage_build(
                            mender_input, mender_origin, mender_length, &mender_temp,
                        ),
                    );
                    if let Err(mender_failure) = mender_stage_result.and_then(|()| {
                        mender_tool.mender_stage_publish(&mender_temp, &mender_output)
                    }) {
                        if !matches!(mender_failure, JobStageResult::JobStageBlockage { .. }) {
                            let _ = mender_port.depot_file_remove(&mender_temp);
                            let _ = mender_port.depot_file_remove(&mender_output);
                        }
                        return Err(mender_failure);
                    }
                    mender_outputs.push(mender_output);
                }
                mender_cancellation_check(mender_gate())
            })();
            match mender_outcome {
                Ok(()) => MenderSalvageAnswer::MenderSalvageCompletion(mender_outputs),
                Err(mender_failure) =>
                    MenderSalvageAnswer::MenderSalvageInterruption(mender_outputs, mender_failure),
            }
        };
        fn mender_repair_run(&self, mender_encoder: &str, mender_probe: &str,
            mender_execution: &JobExecution, mender_allocation: &WharfAllocation,
            mender_source: &WharfItem, mender_cleanup: &mut WharfCleanup,
            mender_gate: &(dyn Fn() -> bool + Send + Sync)) -> MenderSummary => {
        let mender_tool = MenderTool {
            mender_encoder,
            mender_probe,
            mender_level: &mender_execution.job_execution_level,
            mender_supply: &self.mender_supply,
            mender_gate,
        };
        let mender_item = &mender_execution.job_execution_item;
        let mender_port = self.mender_supply.depot_storage_port.as_ref();
        let mender_dossiers = if !mender_item.wharf_dossiers.is_empty() {
            mender_item.wharf_dossiers.iter().cloned().map(Wharf::wharf_finding_convert).collect()
        } else {
            match self.mender_checkup.checkup_reading_scan(
                self, mender_encoder, mender_probe, &mender_item.wharf_source, mender_gate,
            ) {
                Ok((_, mender_list)) => mender_list,
                Err(mender_refusal) => {
                    return MenderSummary {
                        mender_repair_result: mender_refusal_resolve(mender_refusal),
                    };
                }
            }
        };
        let mender_target = &mender_allocation.wharf_allocation_target;
        let mender_outcome = (|| {
            mender_cancellation_check(mender_gate())?;
            mender_port
                .depot_file_copy(&mender_item.wharf_source, mender_target)
                .map_err(mender_failure_build)?;
            let mender_intent = Wharf::wharf_fix_convert(mender_item.wharf_fix.clone());
            let mut mender_plan = Waybill::waybill_fix_select(&mender_intent, &mender_dossiers);
            let mender_stage = mender_spec_read(mender_allocation);
            let mender_stage_parts = (mender_stage.0, mender_stage.1.as_str(), mender_stage.2);
            let mender_video = mender_video_read(mender_source);
            let mut mender_result = JobStageCompletion;
            for mender_pass in 1..=MENDER_PASS_MAXIMUM {
                for mender_dossier in &mender_plan.mender_selection_list {
                    mender_cancellation_check(mender_gate())?;
                    let mender_temp = mender_tool
                        .mender_path_claim(mender_stage_parts, &[], &mut BTreeSet::new())
                        .map_err(mender_failure_build)?;
                    mender_cleanup
                        .wharf_cleanup_stages
                        .push(mender_temp.clone());
                    let Some(mender_recipe) = Forge::forge_repair_build(
                        mender_dossier,
                        mender_target,
                        &mender_temp,
                        mender_coding_read(mender_source),
                    ) else {
                        if mender_port.depot_file_remove(&mender_temp).is_ok() {
                            mender_stage_remove(mender_cleanup, &mender_temp);
                        }
                        continue;
                    };
                    mender_tool.mender_recipe_apply(&mender_recipe)?;
                    mender_cancellation_check(mender_gate())?;
                    mender_port
                        .depot_file_move(&mender_temp, mender_target, true)
                        .map_err(mender_failure_build)?;
                    mender_stage_remove(mender_cleanup, &mender_temp);
                }
                let mender_output_video =
                    mender_video_resolve(mender_tool.mender_probe_read(mender_target))?;
                mender_cancellation_check(mender_gate())?;
                let mender_flag = mender_output_video
                    .is_some_and(|mender_has_video| !mender_video || mender_has_video)
                    && mender_verification_resolve(
                        mender_tool
                            .mender_recipe_apply(&Forge::forge_verification_build(mender_target)),
                    )?;
                mender_cancellation_check(mender_gate())?;
                mender_result = mender_resolution_create(Wharf::wharf_state_read(
                    Waybill::waybill_fix_validate(
                        mender_video,
                        mender_output_video,
                        mender_flag,
                        mender_plan.mender_selection_slice,
                    ),
                ));
                if matches!(mender_result, JobStageCompletion | JobStageCancellation)
                    || mender_pass == MENDER_PASS_MAXIMUM
                {
                    break;
                }
                let Ok((_, mender_list)) = self.mender_checkup.checkup_reading_scan(
                    self,
                    mender_encoder,
                    mender_probe,
                    mender_target,
                    mender_gate,
                ) else {
                    if mender_gate() {
                        return Err(JobStageCancellation);
                    }
                    break;
                };
                let mender_next_plan = Waybill::waybill_fix_select(&mender_intent, &mender_list);
                if mender_next_plan.mender_selection_list.is_empty()
                    || Waybill::waybill_stagnation_check(
                        &mender_plan.mender_selection_list,
                        &mender_next_plan.mender_selection_list,
                    )
                {
                    break;
                }
                mender_plan = mender_next_plan;
            }
            Ok(mender_result)
        })();
        MenderSummary {
            mender_repair_result: mender_outcome.unwrap_or_else(|mender_failure| mender_failure),
        }
        };
    }
}
