use alloc::{format, string::String, vec::Vec};

use crate::forge::contract::job_process::{JobProcessChain, JobProcessRecipe, JobProcessSuffix};
use crate::forge::contract::{ForgeMeasurement, ForgePlan, ForgeRefusal, ForgeTarget};
use crate::waybill::contract::{AcousticianEntry, WaybillItem, WaybillStage};

use super::forge_plan::{
    FORGE_PASS_EXTENSION, forge_entirety_create, forge_folder_read, forge_hex_format,
    forge_pass_append, forge_plan_create, forge_span_read, forge_stage_create,
};
use super::{ForgeDisposition, ForgeEvidence};

const FORGE_DEFAULT_RATE: i32 = 48_000;

pub(super) fn forge_steps_build(
    forge_item: &WaybillItem,
    forge_target: &ForgeTarget,
    forge_output: &str,
    forge_evidence: &ForgeEvidence,
) -> Result<Option<ForgePlan>, ForgeRefusal> {
    if forge_evidence.forge_evidence_audio.forge_audio_disposition
        == ForgeDisposition::ForgeExclusion
    {
        return Ok(None);
    }

    let forge_analysis_pass = forge_evidence.forge_evidence_pass;
    let forge_filtered_suffix = if forge_analysis_pass.is_some() {
        JobProcessSuffix::JobSuffixMeasurement(None)
    } else {
        JobProcessSuffix::JobSuffixAbsence
    };
    let Some(forge_filtered_chain) = forge_chain_resolve(
        &forge_evidence.forge_evidence_chain,
        forge_filtered_suffix,
        forge_analysis_pass,
    ) else {
        return Ok(None);
    };

    let forge_rate = forge_item
        .waybill_source_media
        .as_ref()
        .and_then(|forge_media| forge_media.notary_summary_samplerate)
        .and_then(|forge_sample| i32::try_from(forge_sample).ok())
        .filter(|forge_sample| *forge_sample > 0)
        .unwrap_or(FORGE_DEFAULT_RATE);
    let forge_scratch = forge_folder_read(
        &forge_target.forge_target_scratch,
        ForgeRefusal::ForgeRefusalScratch,
    )?;
    let forge_tag = forge_hex_format(&forge_item.waybill_identity);
    let forge_pass = forge_evidence.forge_evidence_video.forge_video_pass;
    let forge_pass_path = if forge_pass > 0 {
        format!("{forge_scratch}{forge_tag}.{FORGE_PASS_EXTENSION}")
    } else {
        String::new()
    };
    let forge_extract_path = format!("{forge_scratch}{forge_tag}.raw.wav");
    let forge_filtered_path = format!("{forge_scratch}{forge_tag}.proc.wav");
    let mut forge_stages = Vec::new();
    let mut forge_measurements = Vec::new();

    forge_stages.push(forge_stage_create(
        JobProcessRecipe::JobExtractRecipe {
            job_recipe_source: forge_item.waybill_source.clone(),
            job_recipe_origin: forge_item.waybill_origin,
            job_recipe_span: forge_span_read(forge_item),
            job_recipe_output: forge_extract_path.clone(),
        },
        WaybillStage::WaybillStageExtract,
    ));

    let mut forge_analysis_index: Option<usize> = None;
    if forge_analysis_pass.is_some() {
        let forge_analysis_chain = JobProcessChain {
            job_chain_suffix: JobProcessSuffix::JobSuffixSummary,
            ..forge_filtered_chain.clone()
        };
        forge_analysis_index = Some(forge_stages.len());
        forge_stages.push(forge_stage_create(
            JobProcessRecipe::JobAnalysisRecipe {
                job_recipe_input: forge_extract_path.clone(),
                job_recipe_chain: forge_analysis_chain,
            },
            WaybillStage::WaybillStageAnalysis,
        ));
    }

    let forge_filtered_index = forge_stages.len();
    forge_stages.push(forge_stage_create(
        JobProcessRecipe::JobTreatmentRecipe {
            job_recipe_input: forge_extract_path,
            job_recipe_chain: forge_filtered_chain,
            job_recipe_rate: forge_rate,
            job_recipe_output: forge_filtered_path.clone(),
        },
        WaybillStage::WaybillStageTreatment,
    ));
    if let Some(forge_analysis_index) = forge_analysis_index {
        forge_measurements.push(ForgeMeasurement {
            forge_measurement_source: forge_analysis_index,
            forge_measurement_target: forge_filtered_index,
        });
    }

    forge_pass_append(
        &mut forge_stages,
        forge_pass,
        WaybillStage::WaybillMultiplexingStage,
        |forge_pass_index| {
            forge_entirety_create(
                forge_item,
                forge_output,
                &forge_pass_path,
                forge_pass_index,
                forge_evidence,
                Some(forge_filtered_path.clone()),
            )
        },
    );

    Ok(Some(forge_plan_create(
        forge_scratch,
        forge_stages,
        forge_measurements,
    )))
}

pub(super) fn forge_chain_resolve(
    forge_entries: &[AcousticianEntry],
    forge_suffix: JobProcessSuffix,
    forge_pass: Option<usize>,
) -> Option<JobProcessChain> {
    if forge_entries.is_empty() {
        return None;
    }
    let forge_position = forge_pass.and_then(|forge_target_index| {
        forge_entries
            .iter()
            .position(|forge_entry| forge_entry.acoustician_entry_index == forge_target_index)
    });
    Some(JobProcessChain {
        job_chain_entries: forge_entries
            .iter()
            .map(|forge_entry| forge_entry.acoustician_entry_output.clone())
            .collect(),
        job_chain_position: forge_position,
        job_chain_suffix: forge_suffix,
    })
}
