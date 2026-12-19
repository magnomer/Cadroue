use alloc::{
    collections::{BTreeMap, BTreeSet},
    string::String,
    vec::Vec,
};

use crate::convoy::contract::{ConvoyRelayTrace, ConvoyRunResult, ConvoyTraceEvent};
use crate::covey::contract::{CoveyGroup, CoveySkip};
use crate::lading::contract::{LadingReading, LadingRelayLevel};
use crate::quire::contract::QuireTitle;
use crate::sortie::contract::{
    SortieCohortGroup, SortieCohortMember, SortieRefusal, SortieRowStatus, SortieSkip,
    SortieWorkReceipt,
};

pub(super) fn convoy_locked_read(lading_reading: Option<&LadingReading>) -> Vec<String> {
    let Some(lading_reading) = lading_reading else {
        return Vec::new();
    };
    lading_reading
        .lading_reading_entries
        .iter()
        .filter(|lading_entry| lading_entry.lading_entry_seal)
        .map(|lading_entry| lading_entry.lading_entry_path.clone())
        .collect()
}

pub(super) fn convoy_skip_format(convoy_skips: &[CoveySkip]) -> Vec<ConvoyRelayTrace> {
    convoy_skips
        .iter()
        .map(|covey_skip| ConvoyRelayTrace {
            convoy_trace_level: LadingRelayLevel::LadingRelayCaution,
            convoy_trace_event: ConvoyTraceEvent::ConvoyTraceSkip {
                convoy_event_name: covey_skip.covey_skip_name.clone(),
                convoy_event_count: covey_skip.covey_skip_count,
                convoy_event_total: covey_skip.covey_skip_total,
            },
        })
        .collect()
}

pub(super) fn convoy_delivered_read(
    lading_reading: Option<&LadingReading>,
    convoy_batch: [u8; 16],
) -> Vec<String> {
    let Some(lading_reading) = lading_reading else {
        return Vec::new();
    };
    lading_reading
        .lading_reading_entries
        .iter()
        .filter(|lading_entry| {
            lading_entry.lading_entry_delivery && lading_entry.lading_entry_batch == convoy_batch
        })
        .map(|lading_entry| lading_entry.lading_entry_path.clone())
        .collect()
}

pub(super) fn convoy_cohort_build(
    convoy_groups: &[CoveyGroup],
    convoy_batch: [u8; 16],
) -> Vec<SortieCohortGroup> {
    convoy_groups
        .iter()
        .filter(|convoy_group| !convoy_group.covey_group_path.is_empty())
        .map(|convoy_group| SortieCohortGroup {
            sortie_group_name: convoy_group.covey_group_name.clone(),
            sortie_group_batch: convoy_batch,
            sortie_group_members: convoy_group
                .covey_group_path
                .iter()
                .map(|convoy_path| SortieCohortMember {
                    sortie_member_path: convoy_path.clone(),
                    sortie_member_batch: convoy_batch,
                    sortie_member_seal: false,
                })
                .collect(),
        })
        .collect()
}

pub(super) fn convoy_batch_resolve(
    convoy_groups: &[CoveyGroup],
    convoy_batches: &BTreeMap<String, ([u8; 16], bool)>,
    convoy_keys: &BTreeMap<String, String>,
    mut convoy_batch_source: impl FnMut() -> Result<[u8; 16], SortieRefusal>,
) -> Result<Vec<SortieCohortGroup>, SortieRefusal> {
    let mut convoy_shared_batch: Option<[u8; 16]> = None;
    let mut convoy_result = Vec::with_capacity(convoy_groups.len());
    for convoy_group in convoy_groups {
        if convoy_group.covey_group_path.is_empty() {
            continue;
        }
        let mut convoy_members = Vec::with_capacity(convoy_group.covey_group_path.len());
        let mut convoy_group_batch = [0; 16];
        for convoy_path in &convoy_group.covey_group_path {
            let (convoy_member_batch, convoy_member_seal) = convoy_keys
                .get(convoy_path)
                .and_then(|convoy_key| convoy_batches.get(convoy_key))
                .copied()
                .unwrap_or_default();
            if convoy_group_batch == [0; 16] && convoy_member_batch != [0; 16] {
                convoy_group_batch = convoy_member_batch;
            }
            convoy_members.push(SortieCohortMember {
                sortie_member_path: convoy_path.clone(),
                sortie_member_batch: convoy_member_batch,
                sortie_member_seal: convoy_member_seal,
            });
        }
        let sortie_group_batch = if convoy_group_batch != [0; 16] {
            convoy_group_batch
        } else if let Some(convoy_batch) = convoy_shared_batch {
            convoy_batch
        } else {
            let convoy_batch = convoy_batch_source()?;
            convoy_shared_batch = Some(convoy_batch);
            convoy_batch
        };
        convoy_result.push(SortieCohortGroup {
            sortie_group_name: convoy_group.covey_group_name.clone(),
            sortie_group_batch,
            sortie_group_members: convoy_members,
        });
    }
    Ok(convoy_result)
}

pub(super) fn convoy_title_read(quire_titles: &[QuireTitle], convoy_tab: [u8; 16]) -> String {
    quire_titles
        .iter()
        .find(|quire_title| quire_title.quire_tab.quire_identity == convoy_tab)
        .and_then(|quire_title| quire_title.quire_tab.quire_name.clone())
        .unwrap_or_default()
}

fn convoy_refusal_format(convoy_reason: SortieRefusal) -> &'static str {
    match convoy_reason {
        SortieRefusal::SortieRefusalVacancy => "No export preset selected",
        SortieRefusal::SortieRefusalAbsence => "File missing",
        SortieRefusal::SortieRefusalIncompatibility => "Incompatible settings",
        SortieRefusal::SortieRefusalDestination => "Output destination unavailable",
        SortieRefusal::SortieRefusalEmptiness => "No eligible group",
        SortieRefusal::SortieRefusalSource => "Source unavailable",
        SortieRefusal::SortieRefusalRestriction => "Submission restricted",
        SortieRefusal::SortieRefusalIdentifier => "Invalid tab",
        SortieRefusal::SortieRefusalUnavailability => "Queue unavailable",
    }
}

pub(super) fn convoy_result_resolve(
    convoy_outcome: Result<SortieWorkReceipt, SortieRefusal>,
    mut convoy_trace: Vec<ConvoyRelayTrace>,
    convoy_event_tab: [u8; 16],
) -> ConvoyRunResult {
    let mut convoy_count = 0;
    let mut convoy_fault_add = |convoy_event_detail| {
        convoy_trace.push(ConvoyRelayTrace {
            convoy_trace_level: LadingRelayLevel::LadingRelayCaution,
            convoy_trace_event: ConvoyTraceEvent::ConvoyTraceRefusal {
                convoy_event_tab,
                convoy_event_detail,
            },
        })
    };
    match convoy_outcome {
        Err(convoy_reason) => convoy_fault_add(String::from(convoy_refusal_format(convoy_reason))),
        Ok(sortie_part) => {
            let convoy_receipt = sortie_part.sortie_receipt_summary;
            convoy_count = convoy_receipt.sortie_summary_jobs;
            let mut convoy_flag = false;
            for sortie_row in sortie_part.sortie_receipt_rows {
                let convoy_reason = match sortie_row.sortie_row_status {
                    SortieRowStatus::SortieRowAcceptance
                    | SortieRowStatus::SortieRowSkip(SortieSkip::SortieSkipSibling) => continue,
                    SortieRowStatus::SortieRowSkip(SortieSkip::SortieSkipSeal) => "File locked",
                    SortieRowStatus::SortieRowSkip(SortieSkip::SortieSkipAbsence) => "File missing",
                    SortieRowStatus::SortieRowRefusal(sortie_reason) => {
                        convoy_refusal_format(sortie_reason)
                    }
                    SortieRowStatus::SortieRowUncertainty => "Queue commit uncertain",
                };
                convoy_flag = true;
                convoy_fault_add(alloc::format!(
                    "{} - {} - {}",
                    sortie_row.sortie_row_group.as_deref().unwrap_or_default(),
                    sortie_row.sortie_row_path,
                    convoy_reason
                ));
            }
            if !convoy_flag && convoy_count == 0 {
                convoy_fault_add(String::from(
                    convoy_receipt
                        .sortie_summary_reason
                        .map(convoy_refusal_format)
                        .unwrap_or("No group committed"),
                ));
            }
        }
    }
    ConvoyRunResult {
        convoy_run_count: convoy_count,
        convoy_run_trace: convoy_trace,
    }
}

pub(super) fn convoy_gone_filter(
    convoy_pairs: &[(String, String)],
    convoy_keys: &BTreeSet<String>,
) -> Vec<String> {
    convoy_pairs
        .iter()
        .filter(|(_, convoy_key)| !convoy_keys.contains(convoy_key))
        .map(|(convoy_path, _)| convoy_path.clone())
        .collect()
}
