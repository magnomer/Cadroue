use alloc::boxed::Box;

use cadroue_domain::notary::contract::{
    NotaryCleanup, NotaryDiagnostic, NotaryObservation, NotaryRefusal,
};

use super::response;
use crate::courier::contract::{CourierAnswer, CourierCleanup, CourierFault, CourierOutput};

pub(super) const NOTARY_OUTPUT_MAXIMUM: usize = 4 * 1024 * 1024;
const NOTARY_FIELD_MAXIMUM: usize = 4096;
pub(super) const NOTARY_STREAM_EXCESS: &str =
    "the response holds more streams than the published bound";

pub(super) fn notary_refusal_create(
    notary_variant: fn(NotaryDiagnostic) -> NotaryRefusal,
    notary_string: &str,
) -> NotaryRefusal {
    notary_variant(notary_diagnostic_build(None, None, notary_string))
}

pub(super) fn notary_output_check(
    notary_output: &CourierOutput,
    notary_maximum: usize,
) -> Result<(), NotaryRefusal> {
    if notary_output.courier_output_stdout.len() > notary_maximum {
        return Err(notary_refusal_create(
            NotaryRefusal::NotaryRefusalLimit,
            "the captured output is over the published byte bound",
        ));
    }
    Ok(())
}

pub(super) fn notary_field_check(
    notary_string: &str,
    notary_stream: Option<u32>,
    notary_field: &str,
) -> Result<(), NotaryRefusal> {
    if notary_string.len() > NOTARY_FIELD_MAXIMUM {
        return Err(NotaryRefusal::NotaryRefusalLimit(notary_diagnostic_build(
            notary_stream,
            Some(notary_field),
            "the field text is over the published byte bound",
        )));
    }
    Ok(())
}

pub(super) fn notary_diagnostic_build(
    notary_stream: Option<u32>,
    notary_field: Option<&str>,
    notary_string: &str,
) -> NotaryDiagnostic {
    NotaryDiagnostic {
        notary_diagnostic_stream: notary_stream,
        notary_diagnostic_field: notary_field.map(str::to_owned),
        notary_diagnostic_detail: notary_prefix_read(notary_string),
    }
}

fn notary_prefix_read(notary_string: &str) -> String {
    let mut notary_end = notary_string.len().min(NOTARY_FIELD_MAXIMUM);
    while !notary_string.is_char_boundary(notary_end) {
        notary_end -= 1;
    }
    if notary_end == notary_string.len() {
        return notary_string.to_owned();
    }
    match notary_string.get(..notary_end) {
        Some(notary_prefix) => format!("{notary_prefix} [truncated]"),
        None => notary_string.to_owned(),
    }
}

pub(super) fn notary_cancellation_check(
    notary_stop_signal: &dyn Fn() -> bool,
    notary_string: &str,
) -> Result<(), NotaryRefusal> {
    if notary_stop_signal() {
        return Err(notary_refusal_create(
            NotaryRefusal::NotaryRefusalCancellation,
            notary_string,
        ));
    }
    Ok(())
}

pub(super) fn notary_answer_read(
    notary_verdict: CourierAnswer,
) -> Result<CourierOutput, NotaryRefusal> {
    match notary_verdict {
        CourierAnswer::CourierAnswerCompletion(notary_output) => Ok(notary_output),
        CourierAnswer::CourierAnswerUnavailability(notary_string) => Err(notary_fault_build(
            CourierFault::CourierFaultUnavailability,
            &notary_string,
        )),
        CourierAnswer::CourierAnswerLimit(notary_string) => Err(notary_fault_build(
            CourierFault::CourierFaultLimit,
            &notary_string,
        )),
        CourierAnswer::CourierAnswerTimeout(notary_string) => Err(notary_fault_build(
            CourierFault::CourierFaultTimeout,
            &notary_string,
        )),
        CourierAnswer::CourierAnswerCancellation => Err(notary_fault_build(
            CourierFault::CourierFaultCancellation,
            "the caller cancelled the run",
        )),
        CourierAnswer::CourierAnswerCleanup(notary_cleanup) => {
            Err(notary_cleanup_build(notary_cleanup))
        }
    }
}

pub(super) fn notary_exit_check(notary_output: &CourierOutput) -> Result<(), NotaryRefusal> {
    if notary_output.courier_output_code != 0 {
        return Err(notary_refusal_create(
            NotaryRefusal::NotaryRefusalMedia,
            &notary_output.courier_output_diagnostic,
        ));
    }
    Ok(())
}

pub(super) fn notary_output_read(
    notary_output: CourierOutput,
    notary_stop_signal: &dyn Fn() -> bool,
) -> Result<NotaryObservation, NotaryRefusal> {
    notary_output_check(&notary_output, NOTARY_OUTPUT_MAXIMUM)?;
    if notary_output.courier_output_code != 0 {
        let notary_detail = response::notary_failure_read(&notary_output.courier_output_stdout)?;
        return Err(notary_refusal_create(
            NotaryRefusal::NotaryRefusalMedia,
            notary_detail
                .as_deref()
                .unwrap_or(&notary_output.courier_output_diagnostic),
        ));
    }
    response::notary_response_read(&notary_output.courier_output_stdout, notary_stop_signal)
}

fn notary_cleanup_build(notary_cleanup: CourierCleanup) -> NotaryRefusal {
    NotaryRefusal::NotaryRefusalCleanup(NotaryCleanup {
        notary_cleanup_initiator: Box::new(notary_fault_build(
            notary_cleanup.courier_cleanup_fault,
            &notary_cleanup.courier_cleanup_reason,
        )),
        notary_cleanup_diagnostic: notary_diagnostic_build(
            None,
            None,
            &notary_cleanup.courier_cleanup_reason,
        ),
    })
}

fn notary_fault_build(notary_fault: CourierFault, notary_string: &str) -> NotaryRefusal {
    let notary_diagnostic = notary_diagnostic_build(None, None, notary_string);
    match notary_fault {
        CourierFault::CourierFaultUnavailability => {
            NotaryRefusal::NotaryRefusalUnavailability(notary_diagnostic)
        }
        CourierFault::CourierFaultLimit => NotaryRefusal::NotaryRefusalLimit(notary_diagnostic),
        CourierFault::CourierFaultTimeout => NotaryRefusal::NotaryRefusalTimeout(notary_diagnostic),
        CourierFault::CourierFaultCancellation => {
            NotaryRefusal::NotaryRefusalCancellation(notary_diagnostic)
        }
    }
}
