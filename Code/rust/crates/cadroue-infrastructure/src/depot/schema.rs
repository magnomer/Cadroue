use super::contract::DepotWorldFailure;
use super::representation::*;
use alloc::{vec, vec::Vec};
use cadroue_domain::depot::contract::{
    DepotEntry, DepotFailure, DepotMeasurement, DepotOwner, DepotPhase, DepotPriority, DepotRelay,
    DepotRevision, DepotSnapshot, DepotTarget,
};
use serde_json::Value;

const DEPOT_FORMAT_TAG: &str = "Cadroue.Depot";
const DEPOT_FORMAT_NUMBER: u32 = 3;

pub(super) fn depot_failure_convert(depot_failure: DepotWorldFailure) -> DepotFailure {
    match depot_failure {
        DepotWorldFailure::DepotConflict => DepotFailure::DepotConflict,
        DepotWorldFailure::DepotCorruption => DepotFailure::DepotCorruption,
        DepotWorldFailure::DepotUnavailability => DepotFailure::DepotUnavailability,
        DepotWorldFailure::DepotUncertainty => DepotFailure::DepotUncertainty,
        DepotWorldFailure::DepotExhaustion => DepotFailure::DepotExhaustion,
        DepotWorldFailure::DepotRefusal => DepotFailure::DepotRefusal,
    }
}

pub(super) fn depot_snapshot_format(
    depot_snapshot: &DepotSnapshot,
) -> Result<Vec<u8>, DepotFailure> {
    let depot_value = depot_content_format(depot_snapshot).ok_or(DepotFailure::DepotRefusal)?;
    serde_json::to_vec(&(DEPOT_FORMAT_TAG, DEPOT_FORMAT_NUMBER, depot_value))
        .map_err(|_| DepotFailure::DepotRefusal)
}

pub(super) fn depot_snapshot_parse(depot_bytes: &[u8]) -> Result<DepotSnapshot, DepotFailure> {
    let depot_failure = DepotFailure::DepotCorruption;
    let (depot_tag, depot_number, depot_value): (&str, u32, Value) =
        serde_json::from_slice(depot_bytes).map_err(|_| depot_failure)?;
    if depot_tag != DEPOT_FORMAT_TAG || depot_number != DEPOT_FORMAT_NUMBER {
        return Err(depot_failure);
    }
    depot_content_parse(depot_value).ok_or(depot_failure)
}

depot_record_build!(
    depot_revision_format,
    depot_revision_parse,
    DepotRevision {
        depot_workspace: scalar,
        depot_epoch: scalar,
        depot_number: option_scalar,
    }
);

depot_variant_build!(
    depot_priority_format,
    depot_priority_parse,
    DepotPriority,
    [DepotStandardPriority, DepotHighPriority,]
);

fn depot_target_format(depot_item: &DepotTarget) -> Option<Value> {
    Some(Value::Array(match depot_item {
        DepotTarget::DepotTargetAbsence => vec!["DepotTargetAbsence".into()],
        DepotTarget::DepotTargetEnding => vec!["DepotTargetEnding".into()],
        DepotTarget::DepotTargetTab(depot_value) => {
            vec!["DepotTargetTab".into(), depot_scalar_format(depot_value)?]
        }
    }))
}

fn depot_target_parse(depot_value: Value) -> Option<DepotTarget> {
    let mut depot_list = depot_array_read(depot_value)?;
    let depot_item = match depot_list.next()?.as_str()? {
        "DepotTargetAbsence" => DepotTarget::DepotTargetAbsence,
        "DepotTargetEnding" => DepotTarget::DepotTargetEnding,
        "DepotTargetTab" => DepotTarget::DepotTargetTab(depot_scalar_parse(depot_list.next()?)?),
        _ => return None,
    };
    depot_list.next().is_none().then_some(depot_item)
}

depot_record_build!(
    depot_relay_format,
    depot_relay_parse,
    DepotRelay {
        depot_identity: scalar,
        depot_target: (depot_target_format, depot_target_parse),
        depot_process: fact_scalar,
        depot_stamp: fact_scalar,
    }
);

depot_record_build!(
    depot_owner_format,
    depot_owner_parse,
    DepotOwner {
        depot_runner: scalar,
        depot_process: scalar,
        depot_creation: scalar,
        depot_renewal: (
            super::item::depot_moment_format,
            super::item::depot_moment_parse
        ),
    }
);

depot_variant_build!(
    depot_phase_format,
    depot_phase_parse,
    DepotPhase,
    [DepotStartup, DepotEncoding,]
);

depot_record_build!(
    depot_measurement_format,
    depot_measurement_parse,
    DepotMeasurement {
        depot_completion: scalar,
        depot_keyframe: fact_float,
        depot_loudness: fact_float,
    }
);

fn depot_entry_format(depot_item: &DepotEntry) -> Option<Value> {
    Some(Value::Array(vec![
        super::item::depot_item_format(&depot_item.depot_item)?,
        depot_scalar_format(&depot_item.depot_partition)?,
        depot_scalar_format(&depot_item.depot_admission)?,
        depot_fact_format(&depot_item.depot_tab, depot_scalar_format)?,
        depot_fact_format(&depot_item.depot_title, depot_scalar_format)?,
        depot_fact_format(&depot_item.depot_priority, depot_priority_format)?,
        depot_fact_format(&depot_item.depot_stage, depot_scalar_format)?,
        depot_fact_format(&depot_item.depot_relay, depot_relay_format)?,
        depot_fact_format(&depot_item.depot_owner, depot_owner_format)?,
        depot_scalar_format(&depot_item.depot_generation)?,
        depot_fact_format(&depot_item.depot_attempt, depot_scalar_format)?,
        depot_fact_format(&depot_item.depot_phase, depot_phase_format)?,
        depot_fact_format(&depot_item.depot_merge_seconds, depot_float_format)?,
        depot_fact_format(&depot_item.depot_source_fact, depot_measurement_format)?,
        depot_fact_format(&depot_item.depot_output_fact, depot_measurement_format)?,
    ]))
}

fn depot_entry_parse(depot_value: Value) -> Option<DepotEntry> {
    let mut depot_list = depot_array_read(depot_value)?;
    let depot_item = DepotEntry {
        depot_item: super::item::depot_item_parse(depot_list.next()?)?,
        depot_partition: depot_scalar_parse(depot_list.next()?)?,
        depot_admission: depot_scalar_parse(depot_list.next()?)?,
        depot_tab: depot_fact_parse(depot_list.next()?, depot_scalar_parse)?,
        depot_title: depot_fact_parse(depot_list.next()?, depot_scalar_parse)?,
        depot_priority: depot_fact_parse(depot_list.next()?, depot_priority_parse)?,
        depot_stage: depot_fact_parse(depot_list.next()?, depot_scalar_parse)?,
        depot_relay: depot_fact_parse(depot_list.next()?, depot_relay_parse)?,
        depot_owner: depot_fact_parse(depot_list.next()?, depot_owner_parse)?,
        depot_generation: depot_scalar_parse(depot_list.next()?)?,
        depot_attempt: depot_fact_parse(depot_list.next()?, depot_scalar_parse)?,
        depot_phase: depot_fact_parse(depot_list.next()?, depot_phase_parse)?,
        depot_merge_seconds: depot_fact_parse(depot_list.next()?, depot_float_parse)?,
        depot_source_fact: depot_fact_parse(depot_list.next()?, depot_measurement_parse)?,
        depot_output_fact: depot_fact_parse(depot_list.next()?, depot_measurement_parse)?,
    };
    depot_list.next().is_none().then_some(depot_item)
}

fn depot_content_format(depot_item: &DepotSnapshot) -> Option<Value> {
    Some(Value::Array(vec![
        depot_revision_format(&depot_item.depot_revision)?,
        Value::Array(
            depot_item
                .depot_list
                .iter()
                .map(depot_entry_format)
                .collect::<Option<Vec<_>>>()?,
        ),
    ]))
}

fn depot_content_parse(depot_value: Value) -> Option<DepotSnapshot> {
    let mut depot_list = depot_array_read(depot_value)?;
    let depot_item = DepotSnapshot {
        depot_revision: depot_revision_parse(depot_list.next()?)?,
        depot_list: depot_array_read(depot_list.next()?)?
            .map(depot_entry_parse)
            .collect::<Option<Vec<_>>>()?,
    };
    depot_list.next().is_none().then_some(depot_item)
}
