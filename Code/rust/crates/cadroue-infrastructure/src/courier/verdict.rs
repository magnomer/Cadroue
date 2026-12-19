use alloc::borrow::ToOwned;
use alloc::format;
use alloc::string::String;

use cadroue_domain::forge::contract::job_process::{
    JobProcessAnswer, JobProcessLoudness, JobProcessStatus,
};

use crate::courier::contract::{CourierExecutableTarget, CourierStreamEnd, CourierStreamEvidence};

use super::answer::courier_message_append;
use super::tail::CourierTail;

pub(super) fn courier_answer_read(
    job_evidence: CourierStreamEvidence,
    job_tail: CourierTail,
    job_analysis_flag: bool,
) -> JobProcessAnswer {
    let CourierStreamEvidence {
        courier_stream_end,
        courier_stream_exit,
        courier_stream_cleanup,
        courier_stream_output,
        courier_stream_diagnostic,
    } = job_evidence;
    let job_diagnostic = job_tail.courier_tail_read();
    let (job_status, job_cancellation, job_exit_code, mut job_message) = match courier_stream_end {
        CourierStreamEnd::CourierStreamExit(0)
            if courier_stream_output.is_none()
                && courier_stream_diagnostic.is_none()
                && courier_stream_cleanup.is_none() =>
        {
            let job_loudness = if job_analysis_flag {
                courier_loudness_read(&job_diagnostic)
            } else {
                None
            };
            return JobProcessAnswer::JobAnswerCompletion(job_loudness);
        }
        CourierStreamEnd::CourierStreamExit(job_code) => (
            JobProcessStatus::JobProcessExit,
            false,
            Some(job_code),
            String::new(),
        ),
        CourierStreamEnd::CourierStreamRefusal(job_message) => (
            JobProcessStatus::JobProcessRefusal,
            false,
            None,
            job_message,
        ),
        CourierStreamEnd::CourierStreamStoppage => (
            courier_status_read(courier_stream_exit),
            true,
            None,
            String::new(),
        ),
        CourierStreamEnd::CourierStreamUncertainty(courier_message) => (
            courier_status_read(courier_stream_exit),
            false,
            None,
            courier_message,
        ),
    };
    if !job_diagnostic.is_empty() {
        job_message = courier_message_append(&job_message, &job_diagnostic);
    }
    if let Some(job_failure) = courier_stream_output {
        job_message = courier_message_append(
            &job_message,
            &format!("the progress stream could not be read: {job_failure}"),
        );
    }
    if let Some(job_failure) = courier_stream_diagnostic {
        job_message = courier_message_append(
            &job_message,
            &format!("the standard error could not be read: {job_failure}"),
        );
    }
    if let Some(job_cleanup) = courier_stream_cleanup {
        job_message = courier_message_append(&job_message, &job_cleanup);
    }
    match (job_status, job_exit_code) {
        (JobProcessStatus::JobProcessExit, Some(job_code)) if !job_cancellation => {
            JobProcessAnswer::JobAnswerUnavailability {
                job_process_code: job_code,
                job_process_reason: job_message,
            }
        }
        (JobProcessStatus::JobProcessExit, _) if job_cancellation && job_message.is_empty() => {
            JobProcessAnswer::JobAnswerCancellation
        }
        (job_status, _) => JobProcessAnswer::JobAnswerInterruption {
            job_process_status: job_status,
            job_process_cancellation: job_cancellation,
            job_process_reason: job_message,
        },
    }
}

fn courier_status_read(courier_stream_exit: bool) -> JobProcessStatus {
    if courier_stream_exit {
        JobProcessStatus::JobProcessExit
    } else {
        JobProcessStatus::JobProcessUncertainty
    }
}

pub(super) fn courier_executable_parse(
    courier_executable_path: &str,
    courier_arguments: &[String],
) -> Result<CourierExecutableTarget, String> {
    let courier_trimmed_path = courier_executable_path.trim();
    if courier_trimmed_path.is_empty() {
        return Err("the request names no executable".to_owned());
    }
    if courier_executable_path.contains('\0')
        || courier_arguments
            .iter()
            .any(|courier_argument| courier_argument.contains('\0'))
    {
        return Err("the request holds an embedded null character".to_owned());
    }
    if courier_path_check(courier_trimmed_path) {
        if !courier_extension_check(courier_trimmed_path) {
            return Err(format!(
                "the program is not a directly executable image: {courier_trimmed_path}"
            ));
        }
        return Ok(CourierExecutableTarget::CourierTargetPath(
            courier_trimmed_path.to_owned(),
        ));
    }
    if courier_trimmed_path.contains(['\\', '/', ':']) {
        return Err(format!(
            "the executable path is not absolute: {courier_trimmed_path}"
        ));
    }
    if !courier_trimmed_path.contains('.') {
        return Ok(CourierExecutableTarget::CourierTargetName(format!(
            "{courier_trimmed_path}.exe"
        )));
    }
    if !courier_extension_check(courier_trimmed_path) {
        return Err(format!(
            "the program is not a directly executable image: {courier_trimmed_path}"
        ));
    }
    Ok(CourierExecutableTarget::CourierTargetName(
        courier_trimmed_path.to_owned(),
    ))
}

fn courier_path_check(courier_executable_path: &str) -> bool {
    let courier_drive = matches!(
        courier_executable_path.as_bytes(),
        [courier_letter, b':', b'\\' | b'/', ..] if courier_letter.is_ascii_alphabetic()
    );
    courier_drive
        || courier_executable_path.starts_with(r"\\")
        || courier_executable_path.starts_with("//")
}

fn courier_extension_check(courier_executable_path: &str) -> bool {
    let courier_name = courier_executable_path
        .rsplit(['\\', '/'])
        .next()
        .unwrap_or("");
    courier_name
        .rsplit_once('.')
        .is_some_and(|(courier_stem, courier_extension)| {
            !courier_stem.is_empty() && courier_extension.eq_ignore_ascii_case("exe")
        })
}

fn courier_loudness_read(job_diagnostic: &str) -> Option<JobProcessLoudness> {
    for (job_end, _) in job_diagnostic.rmatch_indices('}') {
        let Some(job_prefix) = job_diagnostic.get(..job_end) else {
            continue;
        };
        let Some(job_origin) = job_prefix.rfind('{') else {
            continue;
        };
        if job_prefix
            .get(job_origin..)
            .is_some_and(|job_slice| job_slice.contains('}'))
        {
            continue;
        }
        let Some(job_block) = job_diagnostic.get(job_origin..=job_end) else {
            continue;
        };
        if let Some(job_loudness) = courier_block_read(job_block) {
            return Some(job_loudness);
        }
    }
    None
}

fn courier_block_read(job_block: &str) -> Option<JobProcessLoudness> {
    Some(JobProcessLoudness {
        job_loudness_level: String::from(courier_field_read(job_block, "input_i")?),
        job_loudness_peak: String::from(courier_field_read(job_block, "input_tp")?),
        job_loudness_range: String::from(courier_field_read(job_block, "input_lra")?),
        job_loudness_threshold: String::from(courier_field_read(job_block, "input_thresh")?),
        job_loudness_offset: String::from(courier_field_read(job_block, "target_offset")?),
    })
}

fn courier_field_read<'input>(job_block: &'input str, job_key: &str) -> Option<&'input str> {
    let job_pattern = format!("\"{job_key}\"");
    let job_position = job_block.find(&job_pattern)?;
    let job_after_key = job_block.get(job_position + job_pattern.len()..)?;
    let job_colon = job_after_key.find(':')?;
    let job_value = job_after_key.get(job_colon + 1..)?.trim_start();
    let job_number = if let Some(job_slice) = job_value.strip_prefix('"') {
        let job_end_index = job_slice.find('"')?;
        job_slice.get(..job_end_index)?.trim()
    } else {
        let job_limit = job_value
            .find([',', '}', '\r', '\n'])
            .unwrap_or(job_value.len());
        job_value.get(..job_limit)?.trim()
    };
    job_number
        .parse::<f64>()
        .ok()
        .is_some_and(f64::is_finite)
        .then_some(job_number)
}
