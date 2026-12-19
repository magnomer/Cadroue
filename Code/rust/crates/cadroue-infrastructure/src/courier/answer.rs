use alloc::{borrow::ToOwned, format, string::String};

use crate::courier::contract::{
    CourierAnswer, CourierCleanup, CourierEnd, CourierEvidence, CourierFault, CourierOutput,
    CourierStream,
};

pub(super) fn courier_evidence_create(courier_end: CourierEnd) -> CourierEvidence {
    CourierEvidence {
        courier_evidence_end: courier_end,
        courier_evidence_cleanup: None,
        courier_evidence_output: None,
        courier_evidence_diagnostic: None,
    }
}

pub(super) fn courier_answer_read(
    courier_bounds: (u64, usize, usize),
    courier_evidence: CourierEvidence,
) -> CourierAnswer {
    let CourierEvidence {
        courier_evidence_end,
        courier_evidence_cleanup,
        courier_evidence_output,
        courier_evidence_diagnostic,
    } = courier_evidence;
    if !matches!(courier_evidence_end, CourierEnd::CourierEndExit(_))
        && let Some(courier_message) = courier_evidence_cleanup
    {
        let courier_cleanup_reason = match &courier_evidence_end {
            CourierEnd::CourierEndRefusal(courier_refusal)
            | CourierEnd::CourierEndUncertainty(courier_refusal) => {
                courier_message_append(courier_refusal, &courier_message)
            }
            _ => courier_message,
        };
        return CourierAnswer::CourierAnswerCleanup(CourierCleanup {
            courier_cleanup_fault: courier_fault_read(&courier_evidence_end),
            courier_cleanup_reason,
        });
    }
    match courier_evidence_end {
        CourierEnd::CourierEndExit(courier_code) => {
            let courier_answer = courier_output_read(
                courier_bounds,
                courier_code,
                courier_evidence_output,
                courier_evidence_diagnostic,
            );
            match courier_evidence_cleanup {
                Some(courier_message) => courier_cleanup_append(courier_answer, &courier_message),
                None => courier_answer,
            }
        }
        CourierEnd::CourierEndRefusal(courier_message)
        | CourierEnd::CourierEndUncertainty(courier_message) => {
            CourierAnswer::CourierAnswerUnavailability(courier_message)
        }
        CourierEnd::CourierEndStoppage => CourierAnswer::CourierAnswerCancellation,
        CourierEnd::CourierEndDeadline => CourierAnswer::CourierAnswerTimeout(format!(
            "the run passed its {} millisecond deadline",
            courier_bounds.0
        )),
        CourierEnd::CourierEndLimit => CourierAnswer::CourierAnswerLimit(
            courier_limit_read(
                courier_bounds,
                &courier_evidence_output,
                &courier_evidence_diagnostic,
            )
            .unwrap_or_else(|| "a stream reached its byte bound".to_owned()),
        ),
    }
}

fn courier_fault_read(courier_end: &CourierEnd) -> CourierFault {
    match courier_end {
        CourierEnd::CourierEndStoppage => CourierFault::CourierFaultCancellation,
        CourierEnd::CourierEndDeadline => CourierFault::CourierFaultTimeout,
        CourierEnd::CourierEndLimit => CourierFault::CourierFaultLimit,
        CourierEnd::CourierEndRefusal(_)
        | CourierEnd::CourierEndUncertainty(_)
        | CourierEnd::CourierEndExit(_) => CourierFault::CourierFaultUnavailability,
    }
}

fn courier_limit_read(
    courier_bounds: (u64, usize, usize),
    courier_output: &Option<CourierStream>,
    courier_diagnostic: &Option<CourierStream>,
) -> Option<String> {
    let courier_stream_check = |courier_stream: &Option<CourierStream>| {
        courier_stream
            .as_ref()
            .is_some_and(|courier_stream| courier_stream.courier_stream_limit)
    };
    if courier_stream_check(courier_output) {
        return Some(format!(
            "the standard output reached its {} byte bound",
            courier_bounds.1
        ));
    }
    if courier_stream_check(courier_diagnostic) {
        return Some(format!(
            "the standard error reached its {} byte bound",
            courier_bounds.2
        ));
    }
    None
}

fn courier_output_read(
    courier_bounds: (u64, usize, usize),
    courier_code: i32,
    courier_output: Option<CourierStream>,
    courier_diagnostic: Option<CourierStream>,
) -> CourierAnswer {
    if let Some(courier_message) =
        courier_limit_read(courier_bounds, &courier_output, &courier_diagnostic)
    {
        return CourierAnswer::CourierAnswerLimit(courier_message);
    }
    let (Some(courier_output), Some(courier_diagnostic)) = (courier_output, courier_diagnostic)
    else {
        return CourierAnswer::CourierAnswerUnavailability(
            "a stream reading was not kept".to_owned(),
        );
    };
    if let Some(courier_message) = courier_output
        .courier_stream_failure
        .or(courier_diagnostic.courier_stream_failure)
    {
        return CourierAnswer::CourierAnswerUnavailability(format!(
            "the run could not be read: {courier_message}"
        ));
    }
    match (
        String::from_utf8(courier_output.courier_stream_bytes),
        String::from_utf8(courier_diagnostic.courier_stream_bytes),
    ) {
        (Ok(courier_stdout), Ok(courier_trace)) => {
            CourierAnswer::CourierAnswerCompletion(CourierOutput {
                courier_output_code: courier_code,
                courier_output_stdout: courier_stdout,
                courier_output_diagnostic: courier_trace,
            })
        }
        (Err(_), _) => CourierAnswer::CourierAnswerUnavailability(
            "the standard output is not valid UTF-8".to_owned(),
        ),
        (_, Err(_)) => CourierAnswer::CourierAnswerUnavailability(
            "the standard error is not valid UTF-8".to_owned(),
        ),
    }
}

fn courier_cleanup_append(courier_answer: CourierAnswer, courier_cleanup: &str) -> CourierAnswer {
    match courier_answer {
        CourierAnswer::CourierAnswerCompletion(mut courier_output) => {
            courier_output.courier_output_diagnostic =
                courier_message_append(&courier_output.courier_output_diagnostic, courier_cleanup);
            CourierAnswer::CourierAnswerCompletion(courier_output)
        }
        CourierAnswer::CourierAnswerUnavailability(courier_message) => {
            CourierAnswer::CourierAnswerUnavailability(courier_message_append(
                &courier_message,
                courier_cleanup,
            ))
        }
        CourierAnswer::CourierAnswerLimit(courier_message) => CourierAnswer::CourierAnswerLimit(
            courier_message_append(&courier_message, courier_cleanup),
        ),
        CourierAnswer::CourierAnswerTimeout(courier_message) => {
            CourierAnswer::CourierAnswerTimeout(courier_message_append(
                &courier_message,
                courier_cleanup,
            ))
        }
        CourierAnswer::CourierAnswerCancellation => CourierAnswer::CourierAnswerCancellation,
        CourierAnswer::CourierAnswerCleanup(courier_cleanup_value) => {
            CourierAnswer::CourierAnswerCleanup(courier_cleanup_value)
        }
    }
}

pub(super) fn courier_message_append(courier_message: &str, courier_added_message: &str) -> String {
    if courier_message.is_empty() {
        courier_added_message.to_owned()
    } else {
        format!("{courier_message}; {courier_added_message}")
    }
}
