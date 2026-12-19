use alloc::{string::String, vec::Vec};

use cadroue_domain::notary::contract::{NotaryObservation, NotaryRefusal};
use cadroue_domain::waybill::contract::{
    CheckupReading, CheckupRefusal, DiagnosisCount, DiagnosisFacts, DiagnosisFault, DiagnosisIndex,
    DiagnosisOpenedFacts, DiagnosisTruncation, PathologistTraversal, WaybillDirective,
    WaybillTiming,
};

const CHECKUP_ACCESS_PHRASE: [&str; 7] = [
    "no such file",
    "permission denied",
    "is a directory",
    "cannot find the file",
    "cannot find the path",
    "access is denied",
    "invalid argument",
];

const CHECKUP_TAIL_PHRASE: [&str; 6] = [
    "truncated",
    "invalid data found",
    "premature end",
    "unexpected end",
    "truncating",
    "partial file",
];

const CHECKUP_FINAL_PHRASE: [&str; 1] = ["moov atom not found"];

const CHECKUP_OFFSET_LABEL: [&str; 3] = ["offset", "pos", "at"];

pub(super) struct CheckupOutcome {
    pub(super) checkup_stream_flag: bool,
    pub(super) checkup_stream_detail: String,
    pub(super) checkup_linear_flag: bool,
    pub(super) checkup_boundary_flag: bool,
    pub(super) checkup_boundary_detail: String,
    pub(super) checkup_secondary_flag: bool,
    pub(super) checkup_coded_flag: bool,
    pub(super) checkup_slice_flag: bool,
}

pub(super) fn checkup_video_check(checkup_observation: &NotaryObservation) -> bool {
    checkup_observation
        .notary_observation_streams
        .iter()
        .any(|checkup_stream| checkup_stream.notary_stream_video.is_some())
}

pub(super) fn checkup_slice_check(checkup_observation: &NotaryObservation) -> bool {
    checkup_observation
        .notary_observation_streams
        .iter()
        .filter_map(|checkup_stream| checkup_stream.notary_stream_video.as_ref())
        .filter_map(|checkup_video| checkup_video.notary_video_encoding.as_deref())
        .any(|checkup_coding| checkup_coding.eq_ignore_ascii_case("ffv1"))
}

fn checkup_configuration_read(checkup_observation: &NotaryObservation) -> Option<DiagnosisFault> {
    let checkup_coding_absence =
        checkup_observation
            .notary_observation_streams
            .iter()
            .any(|checkup_stream| {
                let checkup_video_absence = checkup_stream
                    .notary_stream_video
                    .as_ref()
                    .is_some_and(|checkup_video| checkup_video.notary_video_encoding.is_none());
                let checkup_audio_absence = checkup_stream
                    .notary_stream_audio
                    .as_ref()
                    .is_some_and(|checkup_audio| checkup_audio.notary_audio_encoding.is_none());
                checkup_video_absence || checkup_audio_absence
            });
    checkup_coding_absence.then_some(DiagnosisFault::PathologistUnknownLocation)
}

fn checkup_timing_read(checkup_observation: &NotaryObservation) -> Vec<u32> {
    checkup_observation
        .notary_observation_streams
        .iter()
        .filter(|checkup_stream| {
            checkup_stream
                .notary_stream_timing
                .notary_timing_base
                .is_none()
                && checkup_stream
                    .notary_stream_timing
                    .notary_timing_decimal
                    .is_none()
        })
        .map(|checkup_stream| checkup_stream.notary_stream_index)
        .collect()
}

pub(super) fn checkup_refusal_resolve(
    checkup_refusal: NotaryRefusal,
) -> Result<String, CheckupRefusal> {
    match checkup_refusal {
        NotaryRefusal::NotaryRefusalCancellation(_) => {
            Err(CheckupRefusal::CheckupRefusalCancellation)
        }
        NotaryRefusal::NotaryRefusalCleanup(checkup_cleanup) => {
            if matches!(
                *checkup_cleanup.notary_cleanup_initiator,
                NotaryRefusal::NotaryRefusalCancellation(_)
            ) {
                Err(CheckupRefusal::CheckupRefusalCancellation)
            } else {
                Err(CheckupRefusal::CheckupRefusalFailure(
                    checkup_cleanup
                        .notary_cleanup_diagnostic
                        .notary_diagnostic_detail,
                ))
            }
        }
        NotaryRefusal::NotaryRefusalUnavailability(checkup_detail)
        | NotaryRefusal::NotaryRefusalInvocation(checkup_detail)
        | NotaryRefusal::NotaryRefusalTimeout(checkup_detail)
        | NotaryRefusal::NotaryRefusalLimit(checkup_detail)
        | NotaryRefusal::NotaryRefusalResponse(checkup_detail) => Err(
            CheckupRefusal::CheckupRefusalFailure(checkup_detail.notary_diagnostic_detail),
        ),
        NotaryRefusal::NotaryRefusalMedia(checkup_detail) => {
            if checkup_phrase_check(
                &checkup_detail.notary_diagnostic_detail,
                &CHECKUP_ACCESS_PHRASE,
            ) {
                Err(CheckupRefusal::CheckupRefusalFailure(
                    checkup_detail.notary_diagnostic_detail,
                ))
            } else {
                Ok(checkup_detail.notary_diagnostic_detail)
            }
        }
    }
}

fn checkup_phrase_check(checkup_detail: &str, checkup_phrases: &[&str]) -> bool {
    if checkup_detail.is_empty() {
        return false;
    }
    let checkup_lower = checkup_detail.to_ascii_lowercase();
    checkup_phrases
        .iter()
        .any(|checkup_phrase| checkup_lower.contains(checkup_phrase))
}

fn checkup_offset_read(checkup_detail: &str) -> Option<u64> {
    if checkup_detail.is_empty() {
        return None;
    }
    let checkup_lower = checkup_detail.to_ascii_lowercase();
    let checkup_bytes = checkup_lower.as_bytes();
    for checkup_cursor in 0..checkup_bytes.len() {
        if checkup_cursor
            .checked_sub(1)
            .and_then(|checkup_prior_index| checkup_bytes.get(checkup_prior_index))
            .is_some_and(u8::is_ascii_alphabetic)
        {
            continue;
        }
        let Some(checkup_rest) = checkup_bytes.get(checkup_cursor..) else {
            break;
        };
        for checkup_label in CHECKUP_OFFSET_LABEL {
            if !checkup_rest.starts_with(checkup_label.as_bytes()) {
                continue;
            }
            let mut checkup_index = checkup_cursor + checkup_label.len();
            if matches!(checkup_bytes.get(checkup_index), Some(b':' | b'=')) {
                checkup_index += 1;
            }
            while matches!(
                checkup_bytes.get(checkup_index),
                Some(b' ' | b'\t' | b'\r' | b'\n')
            ) {
                checkup_index += 1;
            }
            let checkup_origin = checkup_index;
            while checkup_bytes
                .get(checkup_index)
                .is_some_and(u8::is_ascii_digit)
            {
                checkup_index += 1;
            }
            if checkup_index - checkup_origin >= 2
                && let Some(checkup_digits) = checkup_lower.get(checkup_origin..checkup_index)
                && let Ok(checkup_offset) = checkup_digits.parse::<u64>()
            {
                return Some(checkup_offset);
            }
        }
    }
    None
}

fn checkup_fault_read(checkup_detail: &str) -> DiagnosisFault {
    checkup_offset_read(checkup_detail).map_or(
        DiagnosisFault::PathologistUnknownLocation,
        DiagnosisFault::DiagnosisFaultByte,
    )
}

fn checkup_truncation_read(
    checkup_probe_detail: &str,
    checkup_stream_detail: &str,
) -> DiagnosisTruncation {
    if checkup_phrase_check(checkup_stream_detail, &CHECKUP_TAIL_PHRASE) {
        return DiagnosisTruncation::DiagnosisTruncationTail(checkup_fault_read(
            checkup_stream_detail,
        ));
    }
    if checkup_phrase_check(checkup_probe_detail, &CHECKUP_TAIL_PHRASE) {
        return DiagnosisTruncation::DiagnosisTruncationTail(checkup_fault_read(
            checkup_probe_detail,
        ));
    }
    if checkup_phrase_check(checkup_probe_detail, &CHECKUP_FINAL_PHRASE)
        || checkup_phrase_check(checkup_stream_detail, &CHECKUP_FINAL_PHRASE)
    {
        return DiagnosisTruncation::DiagnosisFinalTruncation;
    }
    DiagnosisTruncation::DiagnosisTruncationAbsence
}

pub(super) fn checkup_facts_build(
    checkup_input: Option<(&NotaryObservation, &CheckupOutcome)>,
    checkup_probe_detail: &str,
    checkup_stream_detail: &str,
) -> CheckupReading {
    let checkup_truncation = checkup_truncation_read(checkup_probe_detail, checkup_stream_detail);
    let Some((checkup_observation, checkup_outcome)) = checkup_input else {
        let checkup_fault = checkup_offset_read(checkup_stream_detail)
            .or_else(|| checkup_offset_read(checkup_probe_detail))
            .map_or(
                DiagnosisFault::PathologistUnknownLocation,
                DiagnosisFault::DiagnosisFaultByte,
            );
        return CheckupReading {
            checkup_reading_facts: DiagnosisFacts {
                diagnosis_container: Some(checkup_fault),
                diagnosis_truncation: checkup_truncation,
                diagnosis_opened_facts: None,
            },
            checkup_reading_directive: WaybillDirective::WaybillDirectiveAbsence,
            checkup_reading_timing: WaybillTiming::default(),
        };
    };

    let checkup_stream_fault = checkup_fault_read(&checkup_outcome.checkup_stream_detail);
    let (checkup_traversal, checkup_container, checkup_address) = match (
        checkup_outcome.checkup_stream_flag,
        checkup_outcome.checkup_linear_flag,
    ) {
        (true, true) => (
            PathologistTraversal::PathologistTraversalSuccess,
            None,
            None,
        ),
        (false, true) => (
            PathologistTraversal::PathologistSequentialFault,
            None,
            Some(checkup_stream_fault),
        ),
        (true, false) => (PathologistTraversal::PathologistIgnoredFault, None, None),
        (false, false) => (
            PathologistTraversal::PathologistTraversalFailure,
            Some(checkup_stream_fault),
            None,
        ),
    };
    let checkup_boundary = (!checkup_outcome.checkup_boundary_flag)
        .then(|| checkup_fault_read(&checkup_outcome.checkup_boundary_detail));

    let checkup_count =
        u32::try_from(checkup_observation.notary_observation_streams.len()).unwrap_or(u32::MAX);
    let checkup_configuration = checkup_configuration_read(checkup_observation);
    let checkup_timing_streams = checkup_timing_read(checkup_observation);
    let checkup_reading_timing = if checkup_timing_streams.is_empty() {
        WaybillTiming::default()
    } else {
        WaybillTiming {
            waybill_timing_discard: false,
            waybill_timing_presentation: true,
            waybill_timing_decoding: false,
            waybill_timing_tolerance: false,
        }
    };

    CheckupReading {
        checkup_reading_facts: DiagnosisFacts {
            diagnosis_container: checkup_container,
            diagnosis_truncation: checkup_truncation,
            diagnosis_opened_facts: Some(DiagnosisOpenedFacts {
                diagnosis_opened_carriage: None,
                diagnosis_opened_metadata: DiagnosisCount {
                    diagnosis_declared_count: None,
                    diagnosis_observed_count: checkup_count,
                },
                diagnosis_opened_index: DiagnosisIndex {
                    pathologist_address_result: checkup_address,
                    diagnosis_index_traversal: checkup_traversal,
                    diagnosis_index_boundary: checkup_boundary,
                },
                diagnosis_opened_framing: None,
                diagnosis_opened_configuration: checkup_configuration,
                diagnosis_configuration_storage: false,
                diagnosis_timing_streams: checkup_timing_streams,
                diagnosis_secondary_damage: !checkup_outcome.checkup_secondary_flag,
                diagnosis_slice_damage: !checkup_outcome.checkup_slice_flag,
                diagnosis_coded_damage: !checkup_outcome.checkup_coded_flag,
            }),
        },
        checkup_reading_directive: WaybillDirective::WaybillDirectiveAbsence,
        checkup_reading_timing,
    }
}
