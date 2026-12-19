use super::contract::*;
use alloc::{collections::BTreeSet, string::String, vec::Vec};

pub(super) const WHARF_CLAIM_SUFFIX: &str = ".cadclaim";

pub(super) fn wharf_reason_format(
    mut wharf_reason: String,
    wharf_remove_reason: Option<String>,
    wharf_latch_reason: Option<String>,
) -> String {
    for wharf_detail in [wharf_remove_reason, wharf_latch_reason]
        .into_iter()
        .flatten()
    {
        wharf_reason.push_str("; ");
        wharf_reason.push_str(&wharf_detail);
    }
    wharf_reason
}

pub(super) fn wharf_cleanup_create(wharf_allocation: &WharfAllocation) -> WharfCleanup {
    WharfCleanup {
        wharf_cleanup_attempt: Some(WharfAttempt {
            wharf_attempt_stage: wharf_allocation.wharf_allocation_target.clone(),
            wharf_attempt_output: wharf_allocation.wharf_allocation_output.clone(),
            wharf_attempt_latch: wharf_allocation.wharf_allocation_latch.clone(),
            wharf_attempt_destination: wharf_allocation.wharf_allocation_destination,
        }),
        ..WharfCleanup::default()
    }
}

pub(super) fn wharf_cleanup_read(wharf_cleanup: &WharfCleanup) -> Vec<(WharfArtifact, String)> {
    use WharfArtifact::*;
    let mut wharf_list = Vec::new();
    if let Some(wharf_attempt) = &wharf_cleanup.wharf_cleanup_attempt {
        if !wharf_attempt.wharf_attempt_stage.is_empty() {
            wharf_list.push((
                WharfStageArtifact,
                wharf_attempt.wharf_attempt_stage.clone(),
            ));
        }
        if wharf_attempt.wharf_attempt_destination == WharfDestination::WharfReservedOutput {
            wharf_list.push((
                WharfReservationArtifact,
                wharf_attempt.wharf_attempt_output.clone(),
            ));
        }
    }
    wharf_list.extend(
        wharf_cleanup
            .wharf_cleanup_stages
            .iter()
            .cloned()
            .map(|wharf_path| (WharfAuxiliaryArtifact, wharf_path)),
    );
    if let Some(wharf_path) = &wharf_cleanup.wharf_cleanup_scratch {
        wharf_list.push((WharfScratchArtifact, wharf_path.clone()));
    }
    if let Some(wharf_attempt) = &wharf_cleanup.wharf_cleanup_attempt
        && !wharf_attempt.wharf_attempt_latch.is_empty()
    {
        wharf_list.push((
            WharfClaimArtifact,
            wharf_attempt.wharf_attempt_latch.clone(),
        ));
    }
    wharf_list
}

pub(super) fn wharf_allocation_create(
    wharf_preparation: WharfPreparation,
    wharf_output: String,
    wharf_latch: String,
    wharf_target: String,
    wharf_destination: WharfDestination,
) -> WharfAllocation {
    let wharf_inspection = wharf_preparation.wharf_preparation_inspection;
    WharfAllocation {
        wharf_allocation_registry: wharf_preparation.wharf_preparation_registry,
        wharf_allocation_work: wharf_inspection.wharf_inspection_work,
        wharf_allocation_output: wharf_output,
        wharf_allocation_latch: wharf_latch,
        wharf_allocation_target: wharf_target,
        wharf_allocation_destination: wharf_destination,
        wharf_allocation_folder: wharf_inspection.wharf_inspection_folder,
        wharf_allocation_base: wharf_inspection.wharf_inspection_base,
        wharf_allocation_extension: wharf_inspection.wharf_inspection_extension,
        wharf_allocation_suffix: wharf_inspection.wharf_inspection_suffix,
        wharf_allocation_sources: wharf_preparation.wharf_preparation_sources,
    }
}

pub(super) fn wharf_key_check(
    wharf_paths: &mut BTreeSet<String>,
    wharf_key: Option<String>,
) -> Result<(), String> {
    let Some(wharf_entry) = wharf_key.filter(|wharf_value| !wharf_value.is_empty()) else {
        return Err(String::from("Could not reserve a free output path."));
    };
    if !wharf_paths.insert(wharf_entry) {
        return Err(String::from("Could not reserve a free output path."));
    }
    Ok(())
}
