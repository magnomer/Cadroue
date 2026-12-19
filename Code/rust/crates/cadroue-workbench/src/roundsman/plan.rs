use alloc::{collections::BTreeMap, vec::Vec};

use cadroue_application::marshal::contract::MarshalToken;

use crate::roundsman::contract::{
    RoundsmanCaseAnswer, RoundsmanCaseCompletion, RoundsmanCaseFault, RoundsmanCaseNotice,
    RoundsmanCaseReading, RoundsmanCaseRefusal, RoundsmanCaseResult, RoundsmanCaseSettlement,
    RoundsmanCaseStream,
};

#[derive(Default)]
pub(super) struct RoundsmanCaseDraft {
    roundsman_draft_operation: Option<RoundsmanCaseOperation>,
    roundsman_draft_picture: Option<RoundsmanCaseStock>,
    roundsman_draft_sound: Option<RoundsmanCaseStock>,
}

pub(super) struct RoundsmanCaseOperation {
    roundsman_operation_serial: u64,
    roundsman_operation_revision: u64,
    roundsman_operation_stream: RoundsmanCaseStream,
    roundsman_operation_completion: Option<RoundsmanCaseCompletion>,
    pub(super) roundsman_operation_token: MarshalToken,
}

struct RoundsmanCaseStock {
    roundsman_stock_revision: u64,
    roundsman_stock_answer: Option<RoundsmanCaseAnswer>,
    roundsman_stock_failure: bool,
    roundsman_stock_cancellation: bool,
}

pub(super) fn roundsman_operation_read(
    roundsman_records: &BTreeMap<[u8; 16], RoundsmanCaseDraft>,
    roundsman_key: [u8; 16],
) -> Option<&RoundsmanCaseOperation> {
    roundsman_records
        .get(&roundsman_key)?
        .roundsman_draft_operation
        .as_ref()
}

pub(super) fn roundsman_operation_record(
    roundsman_records: &mut BTreeMap<[u8; 16], RoundsmanCaseDraft>,
    roundsman_key: [u8; 16],
    roundsman_serial: u64,
    roundsman_revision: u64,
    roundsman_stream: RoundsmanCaseStream,
    roundsman_token: MarshalToken,
) {
    roundsman_records
        .entry(roundsman_key)
        .or_default()
        .roundsman_draft_operation = Some(RoundsmanCaseOperation {
        roundsman_operation_serial: roundsman_serial,
        roundsman_operation_revision: roundsman_revision,
        roundsman_operation_stream: roundsman_stream,
        roundsman_operation_completion: None,
        roundsman_operation_token: roundsman_token,
    });
}

pub(super) fn roundsman_completion_record(
    roundsman_records: &mut BTreeMap<[u8; 16], RoundsmanCaseDraft>,
    roundsman_serial: u64,
    roundsman_completion: RoundsmanCaseCompletion,
) {
    if let Some(roundsman_operation) = roundsman_records
        .values_mut()
        .filter_map(|roundsman_draft| roundsman_draft.roundsman_draft_operation.as_mut())
        .find(|roundsman_operation| {
            roundsman_operation.roundsman_operation_serial == roundsman_serial
        })
    {
        roundsman_operation.roundsman_operation_completion = Some(roundsman_completion);
    }
}

pub(super) fn roundsman_serial_find(
    roundsman_records: &BTreeMap<[u8; 16], RoundsmanCaseDraft>,
    roundsman_serial: u64,
) -> Option<[u8; 16]> {
    roundsman_records
        .iter()
        .find_map(|(roundsman_key, roundsman_draft)| {
            roundsman_draft
                .roundsman_draft_operation
                .as_ref()
                .and_then(|roundsman_operation| {
                    (roundsman_operation.roundsman_operation_serial == roundsman_serial)
                        .then_some(*roundsman_key)
                })
        })
}

pub(super) fn roundsman_case_clear(
    roundsman_records: &mut BTreeMap<[u8; 16], RoundsmanCaseDraft>,
    roundsman_keys: &[[u8; 16]],
) -> Vec<MarshalToken> {
    let mut roundsman_tokens = Vec::new();
    for roundsman_key in roundsman_keys {
        if let Some(roundsman_draft) = roundsman_records.remove(roundsman_key)
            && let Some(roundsman_operation) = roundsman_draft.roundsman_draft_operation
        {
            roundsman_tokens.push(roundsman_operation.roundsman_operation_token);
        }
    }
    roundsman_tokens
}

pub(super) fn roundsman_cases_clear(
    roundsman_records: &mut BTreeMap<[u8; 16], RoundsmanCaseDraft>,
) -> Vec<MarshalToken> {
    core::mem::take(roundsman_records)
        .into_values()
        .filter_map(|roundsman_draft| {
            let roundsman_operation = roundsman_draft.roundsman_draft_operation?;
            Some(roundsman_operation.roundsman_operation_token)
        })
        .collect()
}

pub(super) fn roundsman_reading_build(
    roundsman_draft: Option<&RoundsmanCaseDraft>,
    roundsman_stream: RoundsmanCaseStream,
) -> RoundsmanCaseReading {
    let Some(roundsman_draft) = roundsman_draft else {
        return RoundsmanCaseReading::default();
    };
    let roundsman_stock = match roundsman_stream {
        RoundsmanCaseStream::RoundsmanCasePicture => {
            roundsman_draft.roundsman_draft_picture.as_ref()
        }
        RoundsmanCaseStream::RoundsmanCaseSound => roundsman_draft.roundsman_draft_sound.as_ref(),
    };
    RoundsmanCaseReading {
        roundsman_case_running: roundsman_draft
            .roundsman_draft_operation
            .as_ref()
            .is_some_and(|roundsman_operation| {
                roundsman_operation.roundsman_operation_stream == roundsman_stream
            }),
        roundsman_case_failure: roundsman_stock
            .is_some_and(|roundsman_stock| roundsman_stock.roundsman_stock_failure),
        roundsman_case_cancellation: roundsman_stock
            .is_some_and(|roundsman_stock| roundsman_stock.roundsman_stock_cancellation),
        roundsman_case_rows: roundsman_stock
            .and_then(|roundsman_stock| roundsman_stock.roundsman_stock_answer.as_ref())
            .map(|roundsman_answer| roundsman_answer.roundsman_answer_rows.clone())
            .unwrap_or_default(),
        roundsman_case_revision: roundsman_stock
            .map(|roundsman_stock| roundsman_stock.roundsman_stock_revision),
    }
}

fn roundsman_case_apply(
    roundsman_draft: &mut RoundsmanCaseDraft,
    roundsman_operation: &RoundsmanCaseOperation,
    roundsman_current: Option<u64>,
    roundsman_completion: Option<RoundsmanCaseCompletion>,
) -> Option<RoundsmanCaseFault> {
    let roundsman_cancellation = roundsman_completion
        .as_ref()
        .is_some_and(|roundsman_completion| roundsman_completion.roundsman_completion_cancellation);
    let roundsman_result = roundsman_completion
        .and_then(|roundsman_completion| roundsman_completion.roundsman_completion_result);
    let roundsman_fault = roundsman_fault_read(roundsman_result.as_ref());
    let roundsman_revision = roundsman_operation.roundsman_operation_revision;
    if roundsman_current != Some(roundsman_revision) {
        return roundsman_fault;
    }
    let roundsman_answer = roundsman_result
        .filter(|roundsman_result| {
            !roundsman_cancellation
                && roundsman_result.roundsman_result_revision == roundsman_revision
        })
        .and_then(|roundsman_result| roundsman_result.roundsman_result_answer.ok());
    roundsman_stock_apply(
        roundsman_draft,
        roundsman_operation.roundsman_operation_stream,
        roundsman_revision,
        roundsman_answer,
        roundsman_cancellation,
    );
    roundsman_fault
}

pub(super) fn roundsman_stock_apply(
    roundsman_draft: &mut RoundsmanCaseDraft,
    roundsman_stream: RoundsmanCaseStream,
    roundsman_revision: u64,
    roundsman_answer: Option<RoundsmanCaseAnswer>,
    roundsman_cancellation: bool,
) {
    let (roundsman_slot, roundsman_sibling) = match roundsman_stream {
        RoundsmanCaseStream::RoundsmanCasePicture => (
            &mut roundsman_draft.roundsman_draft_picture,
            &mut roundsman_draft.roundsman_draft_sound,
        ),
        RoundsmanCaseStream::RoundsmanCaseSound => (
            &mut roundsman_draft.roundsman_draft_sound,
            &mut roundsman_draft.roundsman_draft_picture,
        ),
    };
    let roundsman_failure = roundsman_answer.is_none() && !roundsman_cancellation;
    if let Some(roundsman_answer) = &roundsman_answer
        && let Some(roundsman_stock) = roundsman_sibling
        && let Some(roundsman_history) = &roundsman_stock.roundsman_stock_answer
        && roundsman_history.roundsman_answer_evidence != roundsman_answer.roundsman_answer_evidence
    {
        if roundsman_stock.roundsman_stock_failure || roundsman_stock.roundsman_stock_cancellation {
            roundsman_stock.roundsman_stock_answer = None;
        } else {
            *roundsman_sibling = None;
        }
    }
    *roundsman_slot = Some(RoundsmanCaseStock {
        roundsman_stock_revision: roundsman_revision,
        roundsman_stock_failure: roundsman_failure,
        roundsman_stock_cancellation: roundsman_cancellation,
        roundsman_stock_answer: roundsman_answer.or_else(|| {
            roundsman_slot
                .take()
                .filter(|roundsman_stock| {
                    roundsman_stock.roundsman_stock_revision == roundsman_revision
                })
                .and_then(|roundsman_stock| roundsman_stock.roundsman_stock_answer)
        }),
    });
}

fn roundsman_fault_read(
    roundsman_result: Option<&RoundsmanCaseResult>,
) -> Option<RoundsmanCaseFault> {
    use RoundsmanCaseRefusal::{
        RoundsmanCaseCancellation, RoundsmanCaseDrift, RoundsmanCaseExecution,
        RoundsmanCaseUnavailability,
    };

    match roundsman_result.map(|roundsman_result| &roundsman_result.roundsman_result_answer) {
        None => Some(RoundsmanCaseFault::RoundsmanFaultAbsence),
        Some(Err(
            RoundsmanCaseExecution(roundsman_message)
            | RoundsmanCaseUnavailability(roundsman_message),
        )) => Some(RoundsmanCaseFault::RoundsmanFaultDetail(
            roundsman_message.clone(),
        )),
        Some(Err(RoundsmanCaseDrift)) => Some(RoundsmanCaseFault::RoundsmanFaultDrift),
        Some(Err(RoundsmanCaseCancellation) | Ok(_)) => None,
    }
}

pub(super) fn roundsman_settlement_create(
    roundsman_records: &mut BTreeMap<[u8; 16], RoundsmanCaseDraft>,
    roundsman_serial: u64,
    roundsman_key: [u8; 16],
    roundsman_availability: bool,
    roundsman_current: Option<u64>,
) -> Option<RoundsmanCaseSettlement> {
    let roundsman_draft = roundsman_records.get_mut(&roundsman_key)?;
    let mut roundsman_operation =
        roundsman_draft
            .roundsman_draft_operation
            .take_if(|roundsman_operation| {
                roundsman_operation.roundsman_operation_serial == roundsman_serial
            })?;
    let roundsman_completion = roundsman_operation.roundsman_operation_completion.take();
    let roundsman_fault = roundsman_case_apply(
        roundsman_draft,
        &roundsman_operation,
        roundsman_current,
        roundsman_completion,
    );
    Some(RoundsmanCaseSettlement {
        roundsman_settlement_notice: roundsman_availability.then_some(RoundsmanCaseNotice {
            roundsman_notice_key: roundsman_key,
            roundsman_notice_stream: roundsman_operation.roundsman_operation_stream,
        }),
        roundsman_settlement_fault: roundsman_fault,
    })
}
