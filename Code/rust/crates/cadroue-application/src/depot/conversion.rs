use super::contract::*;
use cadroue_domain::{
    depot::contract as domain, sentinel::contract::SentinelIdentity, waybill::contract::WaybillItem,
};
use core::num::NonZeroU64;

macro_rules! depot_kind_convert {
    (
        $depot_read:ident, $depot_convert:ident,
        $depot_domain:path, $depot_contract:path,
        $($depot_variant:ident),+ $(,)?
    ) => {
        fn $depot_read(depot_value: $depot_domain) -> $depot_contract {
            match depot_value {
                $(<$depot_domain>::$depot_variant => <$depot_contract>::$depot_variant,)+
            }
        }
        fn $depot_convert(depot_value: $depot_contract) -> $depot_domain {
            match depot_value {
                $(<$depot_contract>::$depot_variant => <$depot_domain>::$depot_variant,)+
            }
        }
    };
}

depot_kind_convert!(
    depot_priority_read,
    depot_priority_convert,
    domain::DepotPriority,
    DepotStoredPriority,
    DepotStandardPriority,
    DepotHighPriority,
);
depot_kind_convert!(
    depot_phase_read,
    depot_phase_convert,
    domain::DepotPhase,
    DepotStoredPhase,
    DepotStartup,
    DepotEncoding,
);

pub(super) fn depot_failure_read(depot_value: domain::DepotFailure) -> DepotFailure {
    match depot_value {
        domain::DepotFailure::DepotConflict => DepotFailure::DepotConflict,
        domain::DepotFailure::DepotCorruption => DepotFailure::DepotCorruption,
        domain::DepotFailure::DepotUnavailability => DepotFailure::DepotUnavailability,
        domain::DepotFailure::DepotUncertainty => DepotFailure::DepotUncertainty,
        domain::DepotFailure::DepotExhaustion => DepotFailure::DepotExhaustion,
        domain::DepotFailure::DepotRefusal => DepotFailure::DepotRefusal,
    }
}

pub(super) fn depot_revision_read(depot_value: domain::DepotRevision) -> DepotStoredRevision {
    DepotStoredRevision {
        depot_workspace: depot_value.depot_workspace,
        depot_epoch: depot_value.depot_epoch,
        depot_number: depot_value.depot_number,
    }
}

pub(super) fn depot_revision_convert(depot_value: DepotStoredRevision) -> domain::DepotRevision {
    domain::DepotRevision {
        depot_workspace: depot_value.depot_workspace,
        depot_epoch: depot_value.depot_epoch,
        depot_number: depot_value.depot_number,
    }
}

fn depot_target_read(depot_value: domain::DepotTarget) -> DepotStoredTarget {
    match depot_value {
        domain::DepotTarget::DepotTargetAbsence => DepotStoredTarget::DepotTargetAbsence,
        domain::DepotTarget::DepotTargetEnding => DepotStoredTarget::DepotTargetEnding,
        domain::DepotTarget::DepotTargetTab(depot_tab) => {
            DepotStoredTarget::DepotTargetTab(depot_tab)
        }
    }
}

fn depot_target_convert(depot_value: DepotStoredTarget) -> domain::DepotTarget {
    match depot_value {
        DepotStoredTarget::DepotTargetAbsence => domain::DepotTarget::DepotTargetAbsence,
        DepotStoredTarget::DepotTargetEnding => domain::DepotTarget::DepotTargetEnding,
        DepotStoredTarget::DepotTargetTab(depot_tab) => {
            domain::DepotTarget::DepotTargetTab(depot_tab)
        }
    }
}

fn depot_relay_read(depot_value: domain::DepotRelay) -> DepotStoredRelay {
    DepotStoredRelay {
        depot_identity: depot_value.depot_identity,
        depot_target: depot_target_read(depot_value.depot_target),
        depot_process: depot_fact_copy(depot_value.depot_process),
        depot_stamp: depot_fact_copy(depot_value.depot_stamp),
    }
}

fn depot_relay_convert(depot_value: DepotStoredRelay) -> domain::DepotRelay {
    domain::DepotRelay {
        depot_identity: depot_value.depot_identity,
        depot_target: depot_target_convert(depot_value.depot_target),
        depot_process: depot_fact_convert(depot_value.depot_process, |depot_value| depot_value),
        depot_stamp: depot_fact_convert(depot_value.depot_stamp, |depot_value| depot_value),
    }
}

fn depot_measurement_read(depot_value: domain::DepotMeasurement) -> DepotStoredMeasurement {
    DepotStoredMeasurement {
        depot_completion: depot_value.depot_completion,
        depot_keyframe: depot_fact_copy(depot_value.depot_keyframe),
        depot_loudness: depot_fact_copy(depot_value.depot_loudness),
    }
}

pub(super) fn depot_measurement_convert(
    depot_value: DepotStoredMeasurement,
) -> domain::DepotMeasurement {
    domain::DepotMeasurement {
        depot_completion: depot_value.depot_completion,
        depot_keyframe: depot_fact_convert(depot_value.depot_keyframe, |depot_value| depot_value),
        depot_loudness: depot_fact_convert(depot_value.depot_loudness, |depot_value| depot_value),
    }
}

pub(super) fn depot_relay_apply(
    depot_metadata: &mut DepotMetadata,
    depot_instance: Option<SentinelIdentity>,
    depot_pid: i32,
) {
    let DepotStoredFact::DepotValue(depot_relay) = &mut depot_metadata.depot_relay else {
        return;
    };
    let depot_process = depot_instance
        .map(|depot_identity| depot_identity.sentinel_pid)
        .filter(|&depot_value| depot_value > 0)
        .or_else(|| (depot_pid > 0).then_some(depot_pid));
    if depot_relay.depot_process == DepotStoredFact::DepotAbsence
        && let Some(depot_process) = depot_process
    {
        depot_relay.depot_process = DepotStoredFact::DepotValue(depot_process);
    }
    if depot_relay.depot_stamp == DepotStoredFact::DepotAbsence
        && let Some(depot_stamp) = depot_instance
            .and_then(|depot_identity| i64::try_from(depot_identity.sentinel_creation).ok())
    {
        depot_relay.depot_stamp = DepotStoredFact::DepotValue(depot_stamp);
    }
}

pub(super) fn depot_metadata_read(depot_entry: &domain::DepotEntry) -> DepotMetadata {
    DepotMetadata {
        depot_tab: depot_fact_copy(depot_entry.depot_tab),
        depot_title: depot_fact_copy(depot_entry.depot_title.clone()),
        depot_priority: depot_fact_read(depot_entry.depot_priority, depot_priority_read),
        depot_stage: depot_fact_copy(depot_entry.depot_stage),
        depot_relay: depot_fact_read(depot_entry.depot_relay, depot_relay_read),
        depot_attempt: depot_fact_copy(depot_entry.depot_attempt),
        depot_phase: depot_fact_read(depot_entry.depot_phase, depot_phase_read),
        depot_merge_seconds: depot_fact_copy(depot_entry.depot_merge_seconds),
        depot_source_fact: depot_fact_read(depot_entry.depot_source_fact, depot_measurement_read),
        depot_output_fact: depot_fact_read(depot_entry.depot_output_fact, depot_measurement_read),
    }
}

pub(super) fn depot_entry_build(
    depot_metadata: DepotMetadata,
    depot_item: WaybillItem,
    depot_partition: [u8; 16],
    depot_admission: NonZeroU64,
) -> domain::DepotEntry {
    domain::DepotEntry {
        depot_item,
        depot_partition,
        depot_admission,
        depot_owner: domain::DepotFact::DepotAbsence,
        depot_generation: 0,
        depot_tab: depot_fact_convert(depot_metadata.depot_tab, |depot_value| depot_value),
        depot_title: depot_fact_convert(depot_metadata.depot_title, |depot_value| depot_value),
        depot_priority: depot_fact_convert(depot_metadata.depot_priority, depot_priority_convert),
        depot_stage: depot_fact_convert(depot_metadata.depot_stage, |depot_value| depot_value),
        depot_relay: depot_fact_convert(depot_metadata.depot_relay, depot_relay_convert),
        depot_attempt: depot_fact_convert(depot_metadata.depot_attempt, |depot_value| depot_value),
        depot_phase: depot_fact_convert(depot_metadata.depot_phase, depot_phase_convert),
        depot_merge_seconds: depot_fact_convert(
            depot_metadata.depot_merge_seconds,
            |depot_value| depot_value,
        ),
        depot_source_fact: depot_fact_convert(
            depot_metadata.depot_source_fact,
            depot_measurement_convert,
        ),
        depot_output_fact: depot_fact_convert(
            depot_metadata.depot_output_fact,
            depot_measurement_convert,
        ),
    }
}

fn depot_fact_copy<Value>(depot_fact: domain::DepotFact<Value>) -> DepotStoredFact<Value> {
    depot_fact_read(depot_fact, |depot_value| depot_value)
}

pub(super) fn depot_fact_read<Source, Target>(
    depot_fact: domain::DepotFact<Source>,
    depot_conversion: fn(Source) -> Target,
) -> DepotStoredFact<Target> {
    match depot_fact {
        domain::DepotFact::DepotUnknownState => DepotStoredFact::DepotUnknownState,
        domain::DepotFact::DepotAbsence => DepotStoredFact::DepotAbsence,
        domain::DepotFact::DepotValue(depot_value) => {
            DepotStoredFact::DepotValue(depot_conversion(depot_value))
        }
    }
}

fn depot_fact_convert<Source, Target>(
    depot_fact: DepotStoredFact<Source>,
    depot_conversion: fn(Source) -> Target,
) -> domain::DepotFact<Target> {
    match depot_fact {
        DepotStoredFact::DepotUnknownState => domain::DepotFact::DepotUnknownState,
        DepotStoredFact::DepotAbsence => domain::DepotFact::DepotAbsence,
        DepotStoredFact::DepotValue(depot_value) => {
            domain::DepotFact::DepotValue(depot_conversion(depot_value))
        }
    }
}

pub(super) fn depot_receipt_create(
    depot_ticket: DepotTicket,
    depot_revision: domain::DepotRevision,
) -> DepotReceipt {
    DepotReceipt {
        depot_exclusions: Default::default(),
        depot_ticket: DepotTicket {
            depot_revision: depot_revision_read(depot_revision),
            ..depot_ticket
        },
    }
}
