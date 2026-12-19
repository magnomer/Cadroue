use alloc::{format, string::String, vec::Vec};
use core::fmt::Write as _;

use crate::forge::contract::job_process::{
    JobProcessAudio, JobProcessCombination, JobProcessEntirety, JobProcessRecipe,
};
use crate::forge::contract::{
    ForgeBridgeJoin, ForgeMeasurement, ForgePlan, ForgeRefusal, ForgeSource, ForgeStage,
    ForgeStrategy, ForgeTarget,
};
use crate::waybill::contract::{WaybillItem, WaybillKind, WaybillStage};

use super::forge_audio;
use super::forge_evidence::forge_opening_read;
use super::forge_graph::forge_graph_build;
use super::forge_steps;
use super::forge_video;
use super::{ForgeDisposition, ForgeEvidence};

pub(super) const FORGE_PASS_EXTENSION: &str = "pass";

pub(super) fn forge_plan_build(
    forge_item: &WaybillItem,
    forge_target: &ForgeTarget,
    forge_output: &str,
    forge_evidence: &ForgeEvidence,
    forge_sources: &[ForgeSource],
) -> Result<ForgePlan, ForgeRefusal> {
    if forge_item.waybill_kind == WaybillKind::WaybillKindAudio
        && let Some(forge_plan) =
            forge_steps::forge_steps_build(forge_item, forge_target, forge_output, forge_evidence)?
    {
        return Ok(forge_plan);
    }
    match forge_item.waybill_kind {
        WaybillKind::WaybillKindFix => Err(ForgeRefusal::ForgeRefusalKind),
        WaybillKind::WaybillKindCombination => forge_combination_build(
            forge_item,
            forge_target,
            forge_output,
            forge_evidence,
            forge_sources,
        ),
        _ => forge_passes_build(
            forge_item,
            forge_target,
            forge_evidence,
            forge_evidence.forge_evidence_video.forge_video_pass,
            |forge_pass_path, forge_pass_index| {
                forge_entirety_create(
                    forge_item,
                    forge_output,
                    forge_pass_path,
                    forge_pass_index,
                    forge_evidence,
                    None,
                )
            },
        ),
    }
}

pub(super) fn forge_sources_read(forge_item: &WaybillItem) -> Result<Vec<String>, ForgeRefusal> {
    if forge_item.waybill_kind == WaybillKind::WaybillKindFix {
        return Err(ForgeRefusal::ForgeRefusalKind);
    }
    if forge_item.waybill_source.trim().is_empty() {
        return Err(ForgeRefusal::ForgeRefusalSource);
    }
    if forge_item.waybill_kind == WaybillKind::WaybillKindCombination
        && (forge_item.waybill_merge_sources.is_empty()
            || forge_item
                .waybill_merge_sources
                .iter()
                .any(|forge_path| forge_path.trim().is_empty()))
    {
        return Err(ForgeRefusal::ForgeRefusalSource);
    }
    if forge_item.waybill_origin < 0 || forge_item.waybill_end < 0 {
        return Err(ForgeRefusal::ForgeRefusalOrigin);
    }
    if forge_item.waybill_end > 0 && forge_item.waybill_end <= forge_item.waybill_origin {
        return Err(ForgeRefusal::ForgeRefusalOrder);
    }

    Ok(
        if forge_item.waybill_kind == WaybillKind::WaybillKindCombination {
            forge_item.waybill_merge_sources.clone()
        } else {
            alloc::vec![forge_item.waybill_source.clone()]
        },
    )
}

pub(super) fn forge_strategy_resolve(forge_evidence: &ForgeEvidence) -> ForgeStrategy {
    if forge_evidence.forge_evidence_video.forge_video_disposition != ForgeDisposition::ForgeCopying
        && forge_evidence.forge_evidence_audio.forge_audio_disposition
            != ForgeDisposition::ForgeCopying
    {
        ForgeStrategy::ForgeStrategyGraph
    } else {
        ForgeStrategy::ForgeStrategyJoin
    }
}

pub(super) fn forge_folder_read(
    forge_folder: &str,
    forge_refusal: ForgeRefusal,
) -> Result<String, ForgeRefusal> {
    let forge_folder = forge_folder.trim();
    if !forge_rooted_check(forge_folder) {
        return Err(forge_refusal);
    }
    if forge_folder.ends_with('\\') {
        Ok(String::from(forge_folder))
    } else {
        Ok(format!("{forge_folder}\\"))
    }
}

pub(super) fn forge_leaf_read(forge_base: &str, forge_extension: &str) -> String {
    let forge_base = forge_base.trim();
    if forge_extension.is_empty() {
        String::from(forge_base)
    } else {
        format!("{forge_base}.{forge_extension}")
    }
}

pub(super) fn forge_pass_append(
    forge_stages: &mut Vec<ForgeStage>,
    forge_pass: i32,
    forge_final_kind: WaybillStage,
    forge_factory: impl Fn(i32) -> JobProcessRecipe,
) {
    if forge_pass > 0 {
        forge_stages.push(forge_stage_create(
            forge_factory(1),
            WaybillStage::WaybillStageAnalysis,
        ));
    }
    forge_stages.push(forge_stage_create(
        forge_factory(forge_pass),
        forge_final_kind,
    ));
}

pub(super) fn forge_plan_create(
    forge_plan_scratch: String,
    forge_plan_stages: Vec<ForgeStage>,
    forge_plan_measurements: Vec<ForgeMeasurement>,
) -> ForgePlan {
    ForgePlan {
        forge_plan_scratch,
        forge_plan_stages,
        forge_plan_measurements,
        forge_plan_join: None,
    }
}

pub(super) fn forge_stage_create(
    forge_stage_recipe: JobProcessRecipe,
    forge_stage_kind: WaybillStage,
) -> ForgeStage {
    ForgeStage {
        forge_stage_kind,
        forge_stage_recipe,
    }
}

pub(super) fn forge_hex_format(forge_bytes: &[u8; 16]) -> String {
    let mut forge_hex = String::with_capacity(32);
    for forge_byte in forge_bytes {
        let _ = write!(forge_hex, "{forge_byte:02x}");
    }
    forge_hex
}

pub(super) fn forge_entirety_create(
    forge_item: &WaybillItem,
    forge_output: &str,
    forge_pass_path: &str,
    forge_pass: i32,
    forge_evidence: &ForgeEvidence,
    forge_treatment: Option<String>,
) -> JobProcessRecipe {
    let forge_audio = forge_audio::forge_audio_resolve(
        forge_item,
        &forge_evidence.forge_evidence_audio,
        forge_treatment.is_some(),
    );
    JobProcessRecipe::JobEntiretyRecipe(JobProcessEntirety {
        job_entirety_opening: forge_opening_read(
            forge_item,
            forge_evidence.forge_evidence_video.forge_video_disposition,
        ),
        job_entirety_source: forge_item.waybill_source.clone(),
        job_entirety_origin: forge_item.waybill_origin,
        job_entirety_span: forge_span_read(forge_item),
        job_entirety_treatment: forge_treatment,
        job_entirety_video: forge_video::forge_video_resolve(
            forge_item,
            forge_pass_path,
            forge_pass,
            &forge_evidence.forge_evidence_video,
        ),
        job_entirety_audio: forge_audio,
        job_entirety_tracks: forge_evidence.forge_evidence_tracks.clone(),
        job_entirety_muxer: forge_evidence.forge_evidence_muxer.clone(),
        job_entirety_output: String::from(forge_output),
    })
}

pub(super) fn forge_span_read(forge_item: &WaybillItem) -> i64 {
    forge_item
        .waybill_end
        .saturating_sub(forge_item.waybill_origin)
        .max(0)
}

fn forge_passes_build(
    forge_item: &WaybillItem,
    forge_target: &ForgeTarget,
    forge_evidence: &ForgeEvidence,
    forge_pass: i32,
    forge_factory: impl Fn(&str, i32) -> JobProcessRecipe,
) -> Result<ForgePlan, ForgeRefusal> {
    let (forge_scratch, forge_pass_path) = forge_pass_read(forge_pass, forge_target, forge_item)?;
    let mut forge_stages = Vec::new();
    forge_pass_append(
        &mut forge_stages,
        forge_pass,
        forge_kind_read(forge_evidence),
        |forge_pass_index| forge_factory(&forge_pass_path, forge_pass_index),
    );
    Ok(forge_plan_create(forge_scratch, forge_stages, Vec::new()))
}

fn forge_combination_build(
    forge_item: &WaybillItem,
    forge_target: &ForgeTarget,
    forge_output: &str,
    forge_evidence: &ForgeEvidence,
    forge_sources: &[ForgeSource],
) -> Result<ForgePlan, ForgeRefusal> {
    let forge_graph_flag =
        forge_strategy_resolve(forge_evidence) == ForgeStrategy::ForgeStrategyGraph;
    let forge_list_path = if forge_graph_flag {
        if forge_sources.is_empty() || forge_sources.len() != forge_item.waybill_merge_sources.len()
        {
            return Err(ForgeRefusal::ForgeRefusalSource);
        }
        String::new()
    } else {
        let forge_merge_folder = forge_folder_read(
            &forge_target.forge_target_scratch,
            ForgeRefusal::ForgeMergeRefusal,
        )?;
        format!(
            "{forge_merge_folder}concat_{}.txt",
            forge_hex_format(&forge_item.waybill_identity)
        )
    };
    let forge_pass = if !forge_sources
        .iter()
        .any(|forge_source| forge_source.forge_source_video)
    {
        0
    } else {
        forge_evidence.forge_evidence_video.forge_video_pass
    };
    let mut forge_plan = forge_passes_build(
        forge_item,
        forge_target,
        forge_evidence,
        forge_pass,
        |forge_pass_path, forge_pass_index| {
            forge_combination_create(
                forge_item,
                &forge_list_path,
                forge_output,
                forge_pass_path,
                forge_pass_index,
                forge_evidence,
                forge_graph_flag.then_some(forge_sources),
            )
        },
    )?;
    if !forge_graph_flag {
        forge_plan.forge_plan_scratch = forge_target.forge_target_scratch.clone();
        forge_plan.forge_plan_join = Some(ForgeBridgeJoin {
            forge_join_path: forge_list_path,
            forge_join_parts: forge_item.waybill_merge_sources.clone(),
        });
    }
    Ok(forge_plan)
}

fn forge_combination_create(
    forge_item: &WaybillItem,
    forge_list: &str,
    forge_output: &str,
    forge_pass_path: &str,
    forge_pass: i32,
    forge_evidence: &ForgeEvidence,
    forge_sources: Option<&[ForgeSource]>,
) -> JobProcessRecipe {
    let mut job_combination_video = forge_video::forge_video_resolve(
        forge_item,
        forge_pass_path,
        forge_pass,
        &forge_evidence.forge_evidence_video,
    );
    let job_combination_audio =
        forge_audio::forge_audio_resolve(forge_item, &forge_evidence.forge_evidence_audio, false);
    let job_combination_graph = forge_sources.map(|forge_clip_list| {
        let forge_graph_audio = if forge_pass == 1 {
            &JobProcessAudio::JobAudioExclusion
        } else {
            &job_combination_audio
        };
        forge_graph_build(
            forge_clip_list,
            &mut job_combination_video,
            forge_graph_audio,
        )
    });
    JobProcessRecipe::JobCombinationRecipe(JobProcessCombination {
        job_combination_list: String::from(forge_list),
        job_combination_graph,
        job_combination_video,
        job_combination_audio,
        job_combination_muxer: forge_evidence.forge_evidence_muxer.clone(),
        job_combination_output: String::from(forge_output),
    })
}

fn forge_pass_read(
    forge_pass: i32,
    forge_target: &ForgeTarget,
    forge_item: &WaybillItem,
) -> Result<(String, String), ForgeRefusal> {
    if forge_pass <= 0 {
        return Ok((String::new(), String::new()));
    }
    let forge_scratch = forge_folder_read(
        &forge_target.forge_target_scratch,
        ForgeRefusal::ForgeRefusalScratch,
    )?;
    let forge_pass_path = format!(
        "{forge_scratch}{}.{FORGE_PASS_EXTENSION}",
        forge_hex_format(&forge_item.waybill_identity)
    );
    Ok((forge_scratch, forge_pass_path))
}

fn forge_kind_read(forge_evidence: &ForgeEvidence) -> WaybillStage {
    if forge_evidence.forge_evidence_video.forge_video_disposition == ForgeDisposition::ForgeCopying
        && forge_evidence.forge_evidence_audio.forge_audio_disposition
            != ForgeDisposition::ForgeEncoding
    {
        WaybillStage::WaybillUnalteredStage
    } else {
        WaybillStage::WaybillStageEncoding
    }
}

fn forge_rooted_check(forge_path: &str) -> bool {
    forge_path.starts_with("\\\\")
        || forge_path
            .split_once(":\\")
            .is_some_and(|(forge_drive, _)| {
                forge_drive.len() == 1
                    && forge_drive
                        .bytes()
                        .all(|forge_byte| forge_byte.is_ascii_alphabetic())
            })
}
