use alloc::{collections::BTreeSet, format, string::String, vec, vec::Vec};

use cadroue_domain::nomenclator::contract::{NomenclatorPolicy, NomenclatorTarget};
use cadroue_domain::notary::contract::{
    NOTARY_MICROSECOND_SCALE, NotaryObservation, NotaryRefusal, NotarySource, NotaryStream,
};
use cadroue_domain::waybill::contract::{CheckupRefusal, MenderSpan};

use crate::job::contract::JobStageResult;
use crate::wharf::contract::{
    WharfAllocation, WharfCleanup, WharfItem, WharfPresence, WharfSalvageBasis, WharfState,
};

pub(super) const MENDER_PASS_MAXIMUM: usize = 2;
const MENDER_STAGE_SUFFIX: &str = ".cadfix";
const MENDER_SALVAGE_SUFFIX: &str = ".cadsalvage";

pub(super) fn mender_stage_remove(mender_cleanup: &mut WharfCleanup, mender_path: &str) {
    mender_cleanup
        .wharf_cleanup_stages
        .retain(|mender_entry| mender_entry != mender_path);
}

pub(super) fn mender_spec_read(mender_allocation: &WharfAllocation) -> (&str, String, &str) {
    (
        mender_allocation.wharf_allocation_folder.as_str(),
        format!(
            "{}{MENDER_STAGE_SUFFIX}",
            mender_allocation.wharf_allocation_base
        ),
        mender_allocation.wharf_allocation_extension.as_str(),
    )
}

pub(super) fn mender_video_read(mender_source: &WharfItem) -> bool {
    mender_source
        .wharf_source_media
        .as_ref()
        .is_some_and(|mender_media| {
            mender_media.wharf_media_video == WharfPresence::WharfPresenceExistence
        })
}

pub(super) fn mender_coding_read(mender_source: &WharfItem) -> Option<&str> {
    mender_source
        .wharf_source_media
        .as_ref()
        .and_then(|mender_media| mender_media.wharf_media_coding.as_deref())
        .map(str::trim)
        .filter(|mender_coding| !mender_coding.is_empty())
}

pub(super) fn mender_resolution_create(mender_state: WharfState) -> JobStageResult {
    if mender_state == WharfState::WharfStateCompletion {
        JobStageResult::JobStageCompletion
    } else {
        JobStageResult::JobStageResolution {
            job_stage_state: mender_state,
        }
    }
}

pub(super) fn mender_target_create<'target>(
    (mender_folder, mender_base, mender_extension): (&'target str, &'target str, &'target str),
    mender_paths: &'target BTreeSet<String>,
) -> NomenclatorTarget<'target> {
    NomenclatorTarget {
        nomenclator_target_folder: mender_folder,
        nomenclator_target_base: mender_base,
        nomenclator_target_extension: mender_extension,
        nomenclator_target_policy: NomenclatorPolicy::NomenclatorPolicySequence,
        nomenclator_target_suffix: "",
        nomenclator_target_paths: mender_paths,
    }
}

pub(super) fn mender_key_check(
    mender_paths: &mut BTreeSet<String>,
    mender_key: Option<String>,
) -> Result<(), String> {
    let Some(mender_value) = mender_key else {
        return Err(String::from("Unable to reserve a temporary file."));
    };
    if !mender_paths.insert(mender_value) {
        return Err(String::from("Unable to reserve a temporary file."));
    }
    Ok(())
}

pub(super) fn mender_failure_build(mender_reason: String) -> JobStageResult {
    JobStageResult::JobStageFailure {
        job_stage_reason: mender_reason,
    }
}

pub(super) fn mender_refusal_resolve(mender_refusal: CheckupRefusal) -> JobStageResult {
    match mender_refusal {
        CheckupRefusal::CheckupRefusalCancellation => JobStageResult::JobStageCancellation,
        CheckupRefusal::CheckupRefusalFailure(mender_reason) => mender_failure_build(mender_reason),
    }
}

pub(super) fn mender_verification_resolve(
    mender_result: Result<(), JobStageResult>,
) -> Result<bool, JobStageResult> {
    match mender_result {
        Ok(()) => Ok(true),
        Err(JobStageResult::JobStageExit {
            job_stage_cancellation: false,
            ..
        }) => Ok(false),
        Err(mender_failure) => Err(mender_failure),
    }
}

pub(super) fn mender_cancellation_check(mender_cancellation: bool) -> Result<(), JobStageResult> {
    if mender_cancellation {
        Err(JobStageResult::JobStageCancellation)
    } else {
        Ok(())
    }
}

pub(super) fn mender_video_resolve(
    mender_probe_result: Result<NotaryObservation, NotaryRefusal>,
) -> Result<Option<bool>, JobStageResult> {
    match mender_probe_result {
        Ok(mender_observation) => Ok(Some(
            mender_observation
                .notary_observation_streams
                .iter()
                .any(|mender_stream| {
                    mender_stream.notary_stream_kind == NotaryStream::NotaryStreamVideo
                }),
        )),
        Err(NotaryRefusal::NotaryRefusalCancellation(_)) => {
            Err(JobStageResult::JobStageCancellation)
        }
        Err(_) => Ok(None),
    }
}

pub(super) fn mender_source_create(mender_path: &str) -> NotarySource {
    NotarySource {
        notary_source_path: String::from(mender_path),
    }
}

pub(super) fn mender_source_select<'input>(
    mender_item: &'input WharfItem,
    mender_allocation: &'input WharfAllocation,
    mender_result: &JobStageResult,
    mender_salvage_flag: bool,
) -> Option<(&'input str, bool)> {
    if !mender_salvage_flag {
        return None;
    }
    if !mender_item
        .wharf_fix
        .wharf_fix_operations
        .iter()
        .any(|mender_operation| mender_operation.wharf_operation_repair)
    {
        return Some((&mender_item.wharf_source, false));
    }
    let mender_completion = *mender_result == JobStageResult::JobStageCompletion;
    match mender_item.wharf_fix.wharf_fix_salvage.wharf_salvage_basis {
        WharfSalvageBasis::WharfSalvageOrigin => {
            (!mender_completion).then_some((&mender_item.wharf_source, false))
        }
        WharfSalvageBasis::WharfRepairedBasis => Some((
            if mender_completion {
                &mender_allocation.wharf_allocation_output
            } else {
                &mender_allocation.wharf_allocation_target
            },
            true,
        )),
    }
}

pub(super) fn mender_probe_resolve(
    mender_refusal: NotaryRefusal,
    mender_cancellation: bool,
) -> JobStageResult {
    if matches!(mender_refusal, NotaryRefusal::NotaryRefusalCancellation(_)) || mender_cancellation
    {
        JobStageResult::JobStageCancellation
    } else {
        mender_failure_build(format!("{mender_refusal:?}"))
    }
}

pub(super) fn mender_fallback_create(mender_observation: &NotaryObservation) -> Vec<MenderSpan> {
    mender_observation
        .notary_observation_container
        .notary_span_duration
        .filter(|mender_microseconds| *mender_microseconds > 0)
        .map(|mender_microseconds| {
            vec![MenderSpan {
                mender_span_origin: 0.0,
                mender_span_end: mender_microseconds as f64 / NOTARY_MICROSECOND_SCALE,
            }]
        })
        .unwrap_or_default()
}

pub(super) fn mender_bounds_read(mender_span: MenderSpan) -> Option<(f64, f64)> {
    let mender_origin = mender_span.mender_span_origin.max(0.0);
    let mender_length = mender_span.mender_span_end - mender_origin;
    (mender_length.is_finite() && mender_length > 0.0).then_some((mender_origin, mender_length))
}

pub(super) fn mender_salvage_read<'path>(
    mender_allocation: &'path WharfAllocation,
    mender_parts: Option<(&'path str, &'path str)>,
    (mender_stem, mender_extension): (&'path str, &'path str),
) -> (
    (&'path str, &'path str, &'path str),
    (&'path str, String, &'path str),
) {
    let mender_folder = if !mender_allocation.wharf_allocation_folder.trim().is_empty() {
        mender_allocation.wharf_allocation_folder.as_str()
    } else {
        mender_parts.map_or("", |(mender_parent, _)| mender_parent)
    };
    (
        (mender_folder, mender_stem, mender_extension),
        (
            mender_folder,
            format!("{mender_stem}{MENDER_SALVAGE_SUFFIX}"),
            mender_extension,
        ),
    )
}

pub(super) fn mender_salvage_check(
    mender_result: &JobStageResult,
    mender_cancellation: bool,
) -> Result<(), JobStageResult> {
    match mender_result {
        JobStageResult::JobStageBlockage { .. }
        | JobStageResult::JobStageCancellation
        | JobStageResult::JobStageExit {
            job_stage_cancellation: true,
            ..
        }
        | JobStageResult::JobStageRefusal {
            job_stage_cancellation: true,
            ..
        } => Err(mender_result.clone()),
        _ if mender_cancellation => Err(JobStageResult::JobStageCancellation),
        _ => Ok(()),
    }
}

pub(super) fn mender_size_check(mender_size: Option<u64>) -> Result<(), JobStageResult> {
    if mender_size.is_some_and(|mender_bytes| mender_bytes > 0) {
        Ok(())
    } else {
        Err(mender_failure_build(String::from(
            "Salvage output empty or unavailable.",
        )))
    }
}
