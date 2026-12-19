use alloc::{format, string::String, vec::Vec};

use cadroue_domain::roundsman::contract::{
    ManifestFilterReading, ManifestLocation, ManifestRefusal, RoundsmanGroup, TrialCase, TrialRow,
};

use crate::courier::contract::{
    CourierAnswer, CourierExecutableFailure, CourierExecutableOrder, CourierFault, CourierOutput,
};

use super::reading;

const MANIFEST_MESSAGE_MAXIMUM: usize = 500;
const TRIAL_DEADLINE_MILLISECONDS: u64 = 15_000;
const TRIAL_OUTPUT_MAXIMUM: usize = 64 * 1024;
const TRIAL_DIAGNOSTIC_MAXIMUM: usize = 16 * 1024;

pub(super) fn manifest_stop_check(
    manifest_cancellation: &dyn Fn() -> bool,
) -> Result<(), ManifestRefusal> {
    if manifest_cancellation() {
        return Err(ManifestRefusal::ManifestCancellationRefusal);
    }
    Ok(())
}

pub(super) fn manifest_failure_convert(
    manifest_failure: CourierExecutableFailure,
    manifest_location: &ManifestLocation,
) -> ManifestRefusal {
    match manifest_failure {
        CourierExecutableFailure::CourierExecutableCancellation => {
            ManifestRefusal::ManifestCancellationRefusal
        }
        CourierExecutableFailure::CourierExecutableDrift => ManifestRefusal::ManifestDriftRefusal,
        CourierExecutableFailure::CourierExecutableUnavailability(manifest_reason) => {
            ManifestRefusal::ManifestUnavailabilityRefusal(
                manifest_reason,
                manifest_location.clone(),
            )
        }
    }
}

pub(super) fn version_parse(
    manifest_verdict: CourierAnswer,
    manifest_location: &ManifestLocation,
) -> Result<Option<String>, ManifestRefusal> {
    let manifest_content =
        manifest_list_parse(manifest_verdict, "version probe", manifest_location)?;
    let manifest_version = reading::version_read(&manifest_content);
    Ok((!manifest_version.is_empty()).then_some(manifest_version))
}

pub(super) fn manifest_list_parse(
    manifest_verdict: CourierAnswer,
    manifest_subject: &str,
    manifest_location: &ManifestLocation,
) -> Result<String, ManifestRefusal> {
    let manifest_output = manifest_output_read(manifest_verdict, manifest_location)?;
    if manifest_output.courier_output_code == 0 {
        return Ok(manifest_output.courier_output_stdout);
    }
    Err(manifest_refusal_create(
        manifest_subject,
        &manifest_output,
        manifest_location,
    ))
}

pub(super) fn manifest_filters_parse(
    manifest_verdict: CourierAnswer,
    manifest_location: &ManifestLocation,
) -> Result<Vec<String>, ManifestRefusal> {
    let manifest_content = manifest_list_parse(manifest_verdict, "filter list", manifest_location)?;
    Ok(reading::manifest_filters_read(&manifest_content))
}

pub(super) fn manifest_reading_build(manifest_filters: Vec<String>) -> ManifestFilterReading {
    if manifest_filters.is_empty() {
        ManifestFilterReading::ManifestFilterAbsence
    } else {
        ManifestFilterReading::ManifestFilterPresence(manifest_filters)
    }
}

fn manifest_refusal_create(
    manifest_subject: &str,
    manifest_output: &CourierOutput,
    manifest_location: &ManifestLocation,
) -> ManifestRefusal {
    ManifestRefusal::ManifestRefusalExecution(
        format!(
            "the {manifest_subject} failed with exit {}: {}",
            manifest_output.courier_output_code,
            manifest_diagnostic_read(manifest_output)
        ),
        manifest_location.clone(),
    )
}

pub(super) fn trial_order_build(trial_case: &TrialCase) -> CourierExecutableOrder {
    let trial_kind: [&str; 5] = match trial_case.trial_case_kind {
        RoundsmanGroup::RoundsmanGroupVideo => [
            "testsrc2=size=320x240:rate=1",
            "-frames:v",
            "1",
            "-an",
            "-c:v",
        ],
        RoundsmanGroup::RoundsmanGroupAudio => {
            ["anullsrc=r=48000:cl=stereo", "-t", "0.1", "-vn", "-c:a"]
        }
    };
    let trial_arguments = ["-hide_banner", "-loglevel", "error", "-f", "lavfi", "-i"]
        .into_iter()
        .chain(trial_kind)
        .chain([
            trial_case.trial_case_specification.as_str(),
            "-f",
            "null",
            "-",
        ])
        .map(String::from)
        .collect();
    CourierExecutableOrder {
        courier_order_arguments: trial_arguments,
        courier_order_deadline: TRIAL_DEADLINE_MILLISECONDS,
        courier_order_output: TRIAL_OUTPUT_MAXIMUM,
        courier_order_diagnostic: TRIAL_DIAGNOSTIC_MAXIMUM,
    }
}

pub(super) fn trial_answer_read(
    trial_verdict: CourierAnswer,
    trial_case: &TrialCase,
    trial_location: &ManifestLocation,
) -> Result<TrialRow, ManifestRefusal> {
    let trial_output = manifest_output_read(trial_verdict, trial_location)?;
    if trial_output.courier_output_code == 0 {
        return Ok(trial_row_finish(trial_case, None));
    }
    Ok(trial_row_finish(
        trial_case,
        Some(&format!(
            "exit {}: {}",
            trial_output.courier_output_code,
            manifest_diagnostic_read(&trial_output)
        )),
    ))
}

pub(super) fn trial_row_finish(trial_case: &TrialCase, trial_detail: Option<&str>) -> TrialRow {
    TrialRow {
        trial_row_family: trial_case.trial_case_family.clone(),
        trial_row_encoder: trial_case.trial_case_encoder.clone(),
        trial_row_success: trial_detail.is_none(),
        trial_row_detail: trial_detail.map(manifest_message_shorten),
    }
}

fn manifest_output_read(
    manifest_verdict: CourierAnswer,
    manifest_location: &ManifestLocation,
) -> Result<CourierOutput, ManifestRefusal> {
    match manifest_verdict {
        CourierAnswer::CourierAnswerCompletion(manifest_output) => Ok(manifest_output),
        CourierAnswer::CourierAnswerUnavailability(manifest_reason) => {
            Err(ManifestRefusal::ManifestUnavailabilityRefusal(
                manifest_reason,
                manifest_location.clone(),
            ))
        }
        CourierAnswer::CourierAnswerLimit(manifest_reason)
        | CourierAnswer::CourierAnswerTimeout(manifest_reason) => {
            Err(ManifestRefusal::ManifestRefusalExecution(
                manifest_message_shorten(&manifest_reason),
                manifest_location.clone(),
            ))
        }
        CourierAnswer::CourierAnswerCancellation => {
            Err(ManifestRefusal::ManifestCancellationRefusal)
        }
        CourierAnswer::CourierAnswerCleanup(manifest_cleanup) => {
            if manifest_cleanup.courier_cleanup_fault == CourierFault::CourierFaultCancellation {
                return Err(ManifestRefusal::ManifestCancellationRefusal);
            }
            Err(ManifestRefusal::ManifestRefusalExecution(
                manifest_message_shorten(&manifest_cleanup.courier_cleanup_reason),
                manifest_location.clone(),
            ))
        }
    }
}

fn manifest_diagnostic_read(manifest_output: &CourierOutput) -> String {
    let manifest_content = if manifest_output.courier_output_diagnostic.trim().is_empty() {
        &manifest_output.courier_output_stdout
    } else {
        &manifest_output.courier_output_diagnostic
    };
    manifest_message_shorten(manifest_content.replace(['\r', '\n'], " ").trim())
}

fn manifest_message_shorten(manifest_content: &str) -> String {
    let manifest_end = manifest_content
        .char_indices()
        .map(|(manifest_index, _)| manifest_index)
        .chain(core::iter::once(manifest_content.len()))
        .take_while(|manifest_index| *manifest_index <= MANIFEST_MESSAGE_MAXIMUM)
        .last()
        .unwrap_or(0);
    String::from(
        manifest_content
            .get(..manifest_end)
            .unwrap_or(manifest_content),
    )
}
