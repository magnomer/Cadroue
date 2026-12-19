use alloc::{collections::BTreeSet, string::String, vec::Vec};

use cadroue_application::covey::contract::{CoveyGroup, CoveyMatchMode, CoveyNaming};
use cadroue_application::depot::contract::{
    DepotFailure, DepotRowState, DepotWorkEnding, DepotWorkEntry, DepotWorkOrder, DepotWorkResult,
};
use cadroue_application::marshal::contract::MarshalAnswer;

use crate::formulary::contract::FormularyEntry;
use crate::lading::contract::LadingEntry;
use crate::sortie::contract::{
    SortieChainKind, SortieChainNaming, SortieGesture, SortieKind, SortieRefusal, SortieRowStatus,
    SortieSkip, SortieStageResult, SortieTrack, SortieWorkEnding, SortieWorkReceipt, SortieWorkRow,
    SortieWorkSummary,
};

use super::conversion::{
    SortieStageOrder, sortie_item_build, sortie_member_build, sortie_metadata_build,
    sortie_metadata_create,
};
use super::intent::SortieIntent;
use super::plan::SortieDelivery;

pub(super) fn sortie_failure_convert(sortie_failure: DepotFailure) -> SortieRefusal {
    match sortie_failure {
        DepotFailure::DepotRefusal => SortieRefusal::SortieRefusalDestination,
        DepotFailure::DepotConflict
        | DepotFailure::DepotCorruption
        | DepotFailure::DepotUnavailability
        | DepotFailure::DepotUncertainty
        | DepotFailure::DepotExhaustion => SortieRefusal::SortieRefusalUnavailability,
    }
}

pub(super) const fn sortie_stage_resolve(sortie_kind: SortieChainKind) -> Option<SortieKind> {
    match sortie_kind {
        SortieChainKind::SortieChainDivision => Some(SortieKind::SortieKindDivision),
        SortieChainKind::SortieChainEdit => Some(SortieKind::SortieKindEdit),
        SortieChainKind::SortieChainFix => Some(SortieKind::SortieKindFix),
        SortieChainKind::SortieChainAudio => Some(SortieKind::SortieKindAudio),
        SortieChainKind::SortieChainConversion => Some(SortieKind::SortieKindConversion),
        SortieChainKind::SortieChainCombination => Some(SortieKind::SortieKindCombination),
        SortieChainKind::SortieChainChannel => None,
    }
}

pub(super) const fn sortie_mode_convert(sortie_strictness: bool) -> CoveyMatchMode {
    if sortie_strictness {
        CoveyMatchMode::CoveyStrictMode
    } else {
        CoveyMatchMode::CoveyLooseMode
    }
}

pub(super) const fn sortie_group_convert(sortie_naming: SortieChainNaming) -> CoveyNaming {
    match sortie_naming {
        SortieChainNaming::SortieChainBase => CoveyNaming::CoveyNamingBase,
        SortieChainNaming::SortieChainStem => CoveyNaming::CoveyFirstNaming,
    }
}

pub(super) fn sortie_order_convert(
    sortie_delivery: &SortieDelivery,
    sortie_members: &[(usize, &LadingEntry, SortieIntent, Option<Vec<SortieTrack>>)],
) -> DepotWorkOrder {
    let depot_order_entries = sortie_members
        .iter()
        .map(
            |(sortie_ordinal, sortie_entry, sortie_intent, sortie_tracks)| {
                let (depot_entry_order, depot_entry_metadata) =
                    match &sortie_delivery.sortie_delivery_selection {
                        Some(sortie_selection) => {
                            let sortie_draft = sortie_member_build(
                                sortie_delivery,
                                sortie_entry,
                                sortie_selection,
                                sortie_intent.clone(),
                                sortie_tracks.clone(),
                            );
                            (
                                Some(sortie_item_build(&sortie_draft)),
                                sortie_metadata_build(&sortie_draft),
                            )
                        }
                        None => (None, sortie_metadata_create()),
                    };
                DepotWorkEntry {
                    depot_entry_ordinal: *sortie_ordinal,
                    depot_entry_path: sortie_entry.lading_entry_path.clone(),
                    depot_entry_batch: sortie_entry.lading_entry_batch,
                    depot_entry_seal: sortie_entry.lading_entry_seal,
                    depot_entry_order,
                    depot_entry_metadata,
                    depot_entry_group: None,
                }
            },
        )
        .collect();
    DepotWorkOrder {
        depot_order_origin: sortie_delivery.sortie_delivery_origin,
        depot_order_seal: true,
        depot_order_entirety: false,
        depot_order_entries,
    }
}

pub(super) fn sortie_result_convert(
    sortie_answer: MarshalAnswer<DepotWorkResult>,
) -> SortieWorkReceipt {
    let DepotWorkResult {
        depot_result_rows,
        depot_result_ending,
    } = match sortie_answer {
        MarshalAnswer::MarshalAnswerValue(sortie_result) => sortie_result,
        MarshalAnswer::MarshalAnswerCancellation => {
            return sortie_receipt_build(Vec::new(), SortieWorkEnding::SortieEndingHalt, None);
        }
        MarshalAnswer::MarshalAnswerPanic => {
            return sortie_receipt_build(
                Vec::new(),
                SortieWorkEnding::SortieEndingFailure,
                Some(SortieRefusal::SortieRefusalUnavailability),
            );
        }
    };
    let mut sortie_previous_ordinal = None;
    let mut sortie_rows: Vec<SortieWorkRow> = depot_result_rows
        .into_iter()
        .enumerate()
        .map(|(sortie_index, sortie_row)| {
            let sortie_credit = sortie_previous_ordinal.replace(sortie_row.depot_row_ordinal)
                != Some(sortie_row.depot_row_ordinal);
            let (sortie_row_status, sortie_row_jobs, sortie_row_reason) =
                match sortie_row.depot_row_state {
                    DepotRowState::DepotRowAcceptance => (
                        SortieRowStatus::SortieRowAcceptance,
                        usize::from(sortie_credit),
                        None,
                    ),
                    DepotRowState::DepotRowSibling => (
                        SortieRowStatus::SortieRowSkip(SortieSkip::SortieSkipSibling),
                        0,
                        None,
                    ),
                    DepotRowState::DepotRowSeal => (
                        SortieRowStatus::SortieRowSkip(SortieSkip::SortieSkipSeal),
                        0,
                        None,
                    ),
                    DepotRowState::DepotRowAbsence => (
                        SortieRowStatus::SortieRowSkip(SortieSkip::SortieSkipAbsence),
                        0,
                        None,
                    ),
                    DepotRowState::DepotRowVacancy => (
                        SortieRowStatus::SortieRowRefusal(SortieRefusal::SortieRefusalVacancy),
                        0,
                        Some(SortieRefusal::SortieRefusalVacancy),
                    ),
                    DepotRowState::DepotRowDestination(_) => (
                        SortieRowStatus::SortieRowRefusal(SortieRefusal::SortieRefusalDestination),
                        0,
                        Some(SortieRefusal::SortieRefusalDestination),
                    ),
                };
            SortieWorkRow {
                sortie_row_ordinal: sortie_index,
                sortie_row_group: sortie_row.depot_row_group,
                sortie_row_path: sortie_row.depot_row_path,
                sortie_row_status,
                sortie_row_jobs,
                sortie_row_reason,
            }
        })
        .collect();
    match depot_result_ending {
        DepotWorkEnding::DepotEndingCompletion => {
            sortie_receipt_build(sortie_rows, SortieWorkEnding::SortieEndingCompletion, None)
        }
        DepotWorkEnding::DepotEndingCancellation => {
            sortie_rows.retain(|sortie_row| {
                !matches!(
                    sortie_row.sortie_row_status,
                    SortieRowStatus::SortieRowAcceptance
                )
            });
            sortie_receipt_build(sortie_rows, SortieWorkEnding::SortieEndingHalt, None)
        }
        DepotWorkEnding::DepotEndingFailure(sortie_failure) => {
            let sortie_reason = sortie_failure_convert(sortie_failure);
            for sortie_row in &mut sortie_rows {
                if matches!(
                    sortie_row.sortie_row_status,
                    SortieRowStatus::SortieRowAcceptance
                ) {
                    sortie_row.sortie_row_status = SortieRowStatus::SortieRowUncertainty;
                    sortie_row.sortie_row_jobs = 0;
                    sortie_row.sortie_row_reason = Some(sortie_reason);
                }
            }
            sortie_receipt_build(
                sortie_rows,
                SortieWorkEnding::SortieEndingFailure,
                Some(sortie_reason),
            )
        }
    }
}

fn sortie_receipt_build(
    sortie_rows: Vec<SortieWorkRow>,
    sortie_ending: SortieWorkEnding,
    sortie_reason: Option<SortieRefusal>,
) -> SortieWorkReceipt {
    let (mut sortie_jobs, mut sortie_omission, mut sortie_refusal, mut sortie_uncertainty) =
        (0, 0, 0, 0);
    let (mut sortie_summary_reason, mut sortie_summary_ordinal, mut sortie_summary_path) =
        (sortie_reason, None, None);
    for sortie_row in &sortie_rows {
        let sortie_reason = match sortie_row.sortie_row_status {
            SortieRowStatus::SortieRowAcceptance => {
                sortie_jobs += sortie_row.sortie_row_jobs;
                continue;
            }
            SortieRowStatus::SortieRowSkip(sortie_skip) => {
                sortie_omission += 1;
                match sortie_skip {
                    SortieSkip::SortieSkipSibling => continue,
                    SortieSkip::SortieSkipAbsence => SortieRefusal::SortieRefusalAbsence,
                    SortieSkip::SortieSkipSeal => SortieRefusal::SortieRefusalRestriction,
                }
            }
            SortieRowStatus::SortieRowRefusal(sortie_code) => {
                sortie_refusal += 1;
                sortie_code
            }
            SortieRowStatus::SortieRowUncertainty => {
                sortie_uncertainty += 1;
                sortie_row
                    .sortie_row_reason
                    .unwrap_or(SortieRefusal::SortieRefusalUnavailability)
            }
        };
        if sortie_summary_ordinal.is_none()
            && (sortie_summary_reason.is_none() || sortie_summary_reason == Some(sortie_reason))
        {
            sortie_summary_reason = Some(sortie_reason);
            sortie_summary_ordinal = Some(sortie_row.sortie_row_ordinal);
            sortie_summary_path = Some(sortie_row.sortie_row_path.clone());
        }
    }
    let sortie_row_count = sortie_rows.len();
    SortieWorkReceipt {
        sortie_receipt_summary: SortieWorkSummary {
            sortie_summary_serial: 0,
            sortie_summary_gesture: SortieGesture::SortieGestureTotality,
            sortie_summary_tab: [0; 16],
            sortie_summary_jobs: sortie_jobs,
            sortie_summary_omission: sortie_omission,
            sortie_summary_refusal: sortie_refusal,
            sortie_summary_uncertainty: sortie_uncertainty,
            sortie_summary_rows: sortie_row_count,
            sortie_summary_ending: sortie_ending,
            sortie_summary_reason,
            sortie_summary_ordinal,
            sortie_summary_path,
        },
        sortie_receipt_rows: sortie_rows,
    }
}

fn sortie_wording_build(sortie_wording: &str) -> SortieStageResult {
    SortieStageResult {
        sortie_stage_count: 0,
        sortie_stage_path: Vec::new(),
        sortie_stage_wording: alloc::vec![String::from(sortie_wording)],
    }
}

pub(super) fn sortie_stage_prepare<'order>(
    sortie_order: &'order SortieStageOrder<'order>,
) -> Result<(SortieKind, &'order FormularyEntry), SortieStageResult> {
    let sortie_stage = sortie_order.sortie_stage_item;
    let Some(sortie_kind) = sortie_stage_resolve(sortie_stage.sortie_stage_kind) else {
        return Err(SortieStageResult::default());
    };
    let Some(sortie_selection) = sortie_stage.sortie_stage_selection.as_ref() else {
        return Err(sortie_wording_build("Stage preset selection is absent."));
    };
    Ok((sortie_kind, sortie_selection))
}

pub(super) fn sortie_admission_read(
    sortie_result: &DepotWorkResult,
    sortie_strictness: bool,
) -> Result<(usize, Vec<String>), SortieRefusal> {
    match sortie_result.depot_result_ending {
        DepotWorkEnding::DepotEndingFailure(sortie_failure) => {
            return Err(sortie_failure_convert(sortie_failure));
        }
        DepotWorkEnding::DepotEndingCancellation => {
            return Err(SortieRefusal::SortieRefusalUnavailability);
        }
        DepotWorkEnding::DepotEndingCompletion => {}
    }
    let (mut sortie_ordinals, mut sortie_paths) = (BTreeSet::new(), Vec::new());
    let mut sortie_first_refusal = None;
    for sortie_row in &sortie_result.depot_result_rows {
        let sortie_refusal = match sortie_row.depot_row_state {
            DepotRowState::DepotRowAcceptance => {
                sortie_ordinals.insert(sortie_row.depot_row_ordinal);
                sortie_paths.push(sortie_row.depot_row_path.clone());
                continue;
            }
            DepotRowState::DepotRowSibling => continue,
            DepotRowState::DepotRowSeal => SortieRefusal::SortieRefusalRestriction,
            DepotRowState::DepotRowAbsence => SortieRefusal::SortieRefusalAbsence,
            DepotRowState::DepotRowVacancy => SortieRefusal::SortieRefusalVacancy,
            DepotRowState::DepotRowDestination(_) => SortieRefusal::SortieRefusalDestination,
        };
        if sortie_strictness {
            return Err(sortie_refusal);
        }
        if sortie_first_refusal.is_none() {
            sortie_first_refusal = Some(sortie_refusal);
        }
    }
    if sortie_ordinals.is_empty() {
        return Err(sortie_first_refusal.unwrap_or(SortieRefusal::SortieRefusalEmptiness));
    }
    Ok((sortie_ordinals.len(), sortie_paths))
}

pub(super) fn sortie_stage_finish(sortie_result: &DepotWorkResult) -> SortieStageResult {
    let sortie_rows = &sortie_result.depot_result_rows;
    if sortie_rows
        .iter()
        .any(|sortie_row| sortie_row.depot_row_state == DepotRowState::DepotRowSeal)
    {
        return sortie_wording_build("Batch is actively sealed.");
    }
    let mut sortie_wording: Vec<String> = sortie_rows
        .iter()
        .filter_map(|sortie_row| match &sortie_row.depot_row_state {
            DepotRowState::DepotRowDestination(sortie_reason) => Some(sortie_reason.clone()),
            _ => None,
        })
        .collect();
    sortie_wording.dedup();
    let (sortie_stage_count, sortie_stage_path) = match sortie_admission_read(sortie_result, false)
    {
        Ok(sortie_pair) => sortie_pair,
        Err(SortieRefusal::SortieRefusalEmptiness) => (0, Vec::new()),
        Err(_) if sortie_rows.is_empty() => {
            return sortie_wording_build("Queue state or clock is unavailable.");
        }
        Err(_) => {
            sortie_wording.push(String::from("Queue commit failed."));
            (0, Vec::new())
        }
    };
    SortieStageResult {
        sortie_stage_count,
        sortie_stage_path,
        sortie_stage_wording: sortie_wording,
    }
}

pub(super) fn sortie_batches_build(
    sortie_kind: SortieKind,
    sortie_paths: Vec<String>,
    sortie_groups: Option<Vec<CoveyGroup>>,
) -> Vec<(Vec<String>, Option<String>)> {
    if sortie_kind != SortieKind::SortieKindCombination {
        return sortie_paths
            .into_iter()
            .map(|sortie_path| (alloc::vec![sortie_path], None))
            .collect();
    }
    match sortie_groups {
        Some(sortie_groups) => sortie_groups
            .into_iter()
            .map(|sortie_group| {
                (
                    sortie_group.covey_group_path,
                    Some(sortie_group.covey_group_name),
                )
            })
            .collect(),
        None => alloc::vec![(sortie_paths, Some(String::new()))],
    }
}
