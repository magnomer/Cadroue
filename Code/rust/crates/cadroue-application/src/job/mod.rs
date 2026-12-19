pub mod contract;

use alloc::{collections::BTreeMap, string::String, sync::Arc, vec::Vec};

use cadroue_domain::forge::{
    ForgeEntrance,
    contract::{
        ForgeAudioTrack, ForgeContract as _, ForgeMeasurement, ForgeRefusal, ForgeSource,
        ForgeTarget,
        job_process::{
            JobProcessAnswer, JobProcessLoudness, JobProcessRecipe, JobProcessStatus,
            JobProcessSuffix,
        },
    },
};
use cadroue_domain::supply::DomainSupply;

use self::contract::{JobContract, JobExecution, JobExitReading, JobStageResult};
use crate::wharf::WharfEntrance;
use crate::wharf::contract::{WharfAllocation, WharfCleanup, WharfSource, WharfStage};

#[derive(Clone)]
pub struct JobEntrance {
    job_supply: Arc<DomainSupply>,
}

impl JobEntrance {
    pub(crate) fn job_entrance_create(domain_supply: Arc<DomainSupply>) -> Self {
        Self {
            job_supply: domain_supply,
        }
    }

    pub(crate) fn job_answer_resolve(
        job_answer: JobProcessAnswer,
    ) -> Result<Option<JobProcessLoudness>, JobStageResult> {
        match job_answer {
            JobProcessAnswer::JobAnswerCompletion(job_loudness) => Ok(job_loudness),
            JobProcessAnswer::JobAnswerCancellation => Err(JobStageResult::JobStageExit {
                job_stage_code: None,
                job_stage_reason: String::new(),
                job_stage_cancellation: true,
            }),
            JobProcessAnswer::JobAnswerUnavailability {
                job_process_code,
                job_process_reason,
            } => Err(JobStageResult::JobStageExit {
                job_stage_code: Some(job_process_code),
                job_stage_reason: job_process_reason,
                job_stage_cancellation: false,
            }),
            JobProcessAnswer::JobAnswerInterruption {
                job_process_status,
                job_process_cancellation: job_stage_cancellation,
                job_process_reason: job_stage_reason,
            } => Err(match job_process_status {
                JobProcessStatus::JobProcessRefusal => JobStageResult::JobStageRefusal {
                    job_stage_reason,
                    job_stage_cancellation,
                },
                JobProcessStatus::JobProcessExit => JobStageResult::JobStageExit {
                    job_stage_code: None,
                    job_stage_reason,
                    job_stage_cancellation,
                },
                JobProcessStatus::JobProcessUncertainty => JobStageResult::JobStageBlockage {
                    job_stage_reason,
                    job_stage_cancellation,
                },
            }),
        }
    }
}

impl JobContract for JobEntrance {
    fn job_exit_read(job_exit_code: i32) -> JobExitReading {
        let job_reading = ForgeEntrance::forge_exit_read(job_exit_code);
        JobExitReading {
            job_exit_code: job_reading.forge_exit_code,
            job_exit_key: job_reading.forge_exit_key,
            job_exit_symbol: job_reading.forge_exit_symbol,
            job_exit_visibility: job_reading.forge_exit_visibility,
        }
    }

    fn job_encoding_run(
        &self,
        job_program: &str,
        job_execution: &JobExecution,
        job_allocation: &WharfAllocation,
        job_cleanup: &mut WharfCleanup,
        job_cancellation: &(dyn Fn() -> bool + Send + Sync),
        job_output: &mut dyn FnMut(WharfStage, &str),
    ) -> JobStageResult {
        (|| {
            if job_cancellation() {
                return Err(JobStageResult::JobStageCancellation);
            }
            let job_process_port = self.job_supply.job_process_port.as_ref();
            let job_storage_port = self.job_supply.depot_storage_port.as_ref();
            let job_item =
                WharfEntrance::wharf_item_convert(job_execution.job_execution_item.clone());
            let job_target = job_target_convert(job_allocation);
            let job_sources = job_sources_convert(&job_allocation.wharf_allocation_sources);
            let job_plan = ForgeEntrance::forge_plan_build(
                &job_item,
                &job_target,
                &job_allocation.wharf_allocation_target,
                &job_sources,
                self.job_supply.nomenclator_path_port.as_ref(),
            )
            .map_err(|job_refusal| JobStageResult::JobStageFailure {
                job_stage_reason: match job_refusal {
                    ForgeRefusal::ForgeRefusalTarget(job_target) => {
                        WharfEntrance::wharf_refusal_format(job_target)
                    }
                    job_issue => job_refusal_format(job_issue),
                },
            })?;
            if !job_plan.forge_plan_scratch.is_empty() {
                job_storage_port
                    .depot_folder_claim(&job_plan.forge_plan_scratch)
                    .map_err(|job_reason| JobStageResult::JobStageFailure {
                        job_stage_reason: job_reason,
                    })?;
                job_cleanup.wharf_cleanup_scratch = Some(job_plan.forge_plan_scratch);
            }
            if let Some(job_join) = job_plan.forge_plan_join {
                let job_list = job_process_port.job_list_format(&job_join.forge_join_parts);
                job_storage_port
                    .depot_file_write(&job_join.forge_join_path, job_list.as_bytes())
                    .map_err(|job_reason| JobStageResult::JobStageFailure {
                        job_stage_reason: job_reason,
                    })?;
            }
            let mut job_measurements = BTreeMap::new();
            for (job_index, mut job_stage) in job_plan.forge_plan_stages.into_iter().enumerate() {
                if job_cancellation() {
                    return Err(JobStageResult::JobStageCancellation);
                }
                if let Some(job_value) = job_measurements.get(&job_index) {
                    job_measurement_apply(&mut job_stage.forge_stage_recipe, job_value);
                }
                let job_stage_kind = WharfEntrance::wharf_stage_read(job_stage.forge_stage_kind);
                let mut job_output_write = |job_line: &str| job_output(job_stage_kind, job_line);
                let job_answer = job_process_port.job_process_run(
                    job_program,
                    &job_execution.job_execution_level,
                    &job_stage.forge_stage_recipe,
                    job_cancellation,
                    &mut job_output_write,
                );
                let job_loudness = Self::job_answer_resolve(job_answer)?;
                if job_cancellation() {
                    return Err(JobStageResult::JobStageCancellation);
                }
                job_measurement_record(
                    &mut job_measurements,
                    &job_plan.forge_plan_measurements,
                    job_index,
                    job_loudness.as_ref(),
                )?;
            }
            Ok(JobStageResult::JobStageCompletion)
        })()
        .unwrap_or_else(|job_failure| job_failure)
    }
}

fn job_target_convert(job_allocation: &WharfAllocation) -> ForgeTarget {
    ForgeTarget {
        forge_target_base: job_allocation.wharf_allocation_base.clone(),
        forge_target_extension: job_allocation.wharf_allocation_extension.clone(),
        forge_target_scratch: alloc::format!("{}.work", job_allocation.wharf_allocation_target),
    }
}

fn job_sources_convert(job_sources: &[WharfSource]) -> Vec<ForgeSource> {
    job_sources
        .iter()
        .map(|job_source| ForgeSource {
            forge_source_path: job_source.wharf_source_path.clone(),
            forge_source_video: job_source.wharf_source_video,
            forge_source_width: job_source.wharf_source_width,
            forge_source_height: job_source.wharf_source_height,
            forge_source_rate: job_source.wharf_source_rate,
            forge_source_pixel: job_source.wharf_source_pixel.clone(),
            forge_source_audio: job_source.wharf_source_audio,
            forge_source_sample: job_source.wharf_source_sample,
            forge_source_channel: job_source.wharf_source_channel,
            forge_source_layout: job_source.wharf_source_layout.clone(),
            forge_source_track: job_source
                .wharf_source_track
                .iter()
                .map(|job_track| ForgeAudioTrack {
                    forge_track_sample: job_track.wharf_track_sample,
                    forge_track_channel: job_track.wharf_track_channel,
                    forge_track_layout: job_track.wharf_track_layout.clone(),
                })
                .collect(),
            forge_source_duration: job_source.wharf_source_duration,
        })
        .collect()
}

fn job_measurement_apply(job_recipe: &mut JobProcessRecipe, job_measurement: &JobProcessLoudness) {
    if let JobProcessRecipe::JobTreatmentRecipe {
        job_recipe_chain, ..
    } = job_recipe
        && matches!(
            job_recipe_chain.job_chain_suffix,
            JobProcessSuffix::JobSuffixMeasurement(_)
        )
    {
        job_recipe_chain.job_chain_suffix =
            JobProcessSuffix::JobSuffixMeasurement(Some(job_measurement.clone()));
    }
}

fn job_measurement_record(
    job_map: &mut BTreeMap<usize, JobProcessLoudness>,
    job_links: &[ForgeMeasurement],
    job_index: usize,
    job_loudness: Option<&JobProcessLoudness>,
) -> Result<(), JobStageResult> {
    for job_link in job_links {
        if job_link.forge_measurement_source == job_index {
            let Some(job_measurement) = job_loudness else {
                return Err(JobStageResult::JobStageFailure {
                    job_stage_reason: String::from("Loudness measurement missing."),
                });
            };
            job_map.insert(job_link.forge_measurement_target, job_measurement.clone());
        }
    }
    Ok(())
}

fn job_refusal_format(job_refusal: ForgeRefusal) -> String {
    match job_refusal {
        ForgeRefusal::ForgeRefusalTarget(_) => String::from("Output path is invalid."),
        ForgeRefusal::ForgeRefusalOrigin => String::from("Negative job bounds."),
        ForgeRefusal::ForgeRefusalKind => String::from("Unsupported job kind."),
        ForgeRefusal::ForgeRefusalDuplicate => String::from("Output path matches an input file."),
        ForgeRefusal::ForgeRefusalOrder => String::from("Job end precedes start."),
        ForgeRefusal::ForgeRefusalSource => String::from("Source path is empty."),
        ForgeRefusal::ForgeRefusalScratch => String::from("Scratch folder is invalid."),
        ForgeRefusal::ForgeMergeRefusal => String::from("Merge sources are invalid."),
    }
}
