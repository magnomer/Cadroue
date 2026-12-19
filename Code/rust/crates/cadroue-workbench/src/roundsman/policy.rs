use alloc::string::String;

use cadroue_application::marshal::contract::MarshalToken;

use crate::roundsman::contract::{
    RoundsmanDenial, RoundsmanReading, RoundsmanResult, RoundsmanSnapshot,
};

pub(super) enum RoundsmanStanding {
    RoundsmanStandingAbsence,
    RoundsmanStandingOperation(RoundsmanActiveOperation, Option<RoundsmanSnapshot>),
    RoundsmanStandingSnapshot(RoundsmanSnapshot),
    RoundsmanStandingDenial(String, RoundsmanDenial),
}

pub(super) struct RoundsmanActiveOperation {
    pub(super) roundsman_active_serial: u64,
    pub(super) roundsman_active_folder: String,
    pub(super) roundsman_active_token: MarshalToken,
}

pub(super) fn roundsman_serial_create(roundsman_counter: &mut u64) -> Option<u64> {
    let roundsman_value = roundsman_counter.checked_add(1)?;
    *roundsman_counter = roundsman_value;
    Some(roundsman_value)
}

pub(super) fn roundsman_reuse_check(roundsman_snapshot: &RoundsmanSnapshot) -> bool {
    let roundsman_revision = roundsman_snapshot
        .roundsman_snapshot_reading
        .roundsman_reading_revision
        .as_deref();
    roundsman_snapshot.roundsman_snapshot_completion
        && roundsman_revision.is_some_and(|roundsman_version| !roundsman_version.trim().is_empty())
}

pub(super) fn roundsman_result_build(
    roundsman_standing: &RoundsmanStanding,
    roundsman_folder: &str,
) -> RoundsmanResult {
    match roundsman_standing {
        RoundsmanStanding::RoundsmanStandingOperation(roundsman_operation, _) => {
            if roundsman_operation.roundsman_active_folder == roundsman_folder {
                RoundsmanResult::RoundsmanResultProbe
            } else {
                RoundsmanResult::RoundsmanResultAbsence
            }
        }
        RoundsmanStanding::RoundsmanStandingSnapshot(roundsman_snapshot) => {
            if roundsman_snapshot.roundsman_snapshot_folder != roundsman_folder {
                RoundsmanResult::RoundsmanResultAbsence
            } else if roundsman_reuse_check(roundsman_snapshot) {
                RoundsmanResult::RoundsmanResultSuccess(
                    roundsman_snapshot.roundsman_snapshot_reading.clone(),
                )
            } else {
                RoundsmanResult::RoundsmanResultFailure(
                    roundsman_snapshot.roundsman_snapshot_reading.clone(),
                )
            }
        }
        RoundsmanStanding::RoundsmanStandingDenial(roundsman_denied_folder, roundsman_denial) => {
            if roundsman_denied_folder == roundsman_folder {
                RoundsmanResult::RoundsmanResultDenial(*roundsman_denial)
            } else {
                RoundsmanResult::RoundsmanResultAbsence
            }
        }
        RoundsmanStanding::RoundsmanStandingAbsence => RoundsmanResult::RoundsmanResultAbsence,
    }
}

pub(super) fn roundsman_probe_set(
    roundsman_standing: &mut RoundsmanStanding,
    roundsman_folder: &str,
    roundsman_history: Option<RoundsmanSnapshot>,
    roundsman_result: Result<RoundsmanActiveOperation, RoundsmanDenial>,
) -> Result<(), RoundsmanDenial> {
    match roundsman_result {
        Ok(roundsman_operation) => {
            *roundsman_standing = RoundsmanStanding::RoundsmanStandingOperation(
                roundsman_operation,
                roundsman_history,
            );
            Ok(())
        }
        Err(roundsman_denial) => {
            *roundsman_standing = RoundsmanStanding::RoundsmanStandingDenial(
                String::from(roundsman_folder),
                roundsman_denial,
            );
            Err(roundsman_denial)
        }
    }
}

pub(super) fn roundsman_standing_reset(
    roundsman_standing: &mut RoundsmanStanding,
) -> Option<RoundsmanActiveOperation> {
    match core::mem::replace(
        roundsman_standing,
        RoundsmanStanding::RoundsmanStandingAbsence,
    ) {
        RoundsmanStanding::RoundsmanStandingOperation(roundsman_operation, _) => {
            Some(roundsman_operation)
        }
        _ => None,
    }
}

pub(super) fn roundsman_standing_cancel(
    roundsman_standing: &mut RoundsmanStanding,
) -> Option<RoundsmanActiveOperation> {
    match core::mem::replace(
        roundsman_standing,
        RoundsmanStanding::RoundsmanStandingAbsence,
    ) {
        RoundsmanStanding::RoundsmanStandingOperation(roundsman_operation, roundsman_history) => {
            if let Some(roundsman_snapshot) = roundsman_history {
                *roundsman_standing =
                    RoundsmanStanding::RoundsmanStandingSnapshot(roundsman_snapshot);
            }
            Some(roundsman_operation)
        }
        RoundsmanStanding::RoundsmanStandingSnapshot(roundsman_snapshot) => {
            *roundsman_standing = RoundsmanStanding::RoundsmanStandingSnapshot(roundsman_snapshot);
            None
        }
        _ => None,
    }
}

pub(super) fn roundsman_active_check(
    roundsman_standing: &RoundsmanStanding,
    roundsman_serial: u64,
) -> bool {
    match roundsman_standing {
        RoundsmanStanding::RoundsmanStandingOperation(roundsman_operation, _) => {
            roundsman_operation.roundsman_active_serial == roundsman_serial
        }
        _ => false,
    }
}

pub(super) fn roundsman_snapshot_read(
    roundsman_standing: &RoundsmanStanding,
) -> Option<RoundsmanReading> {
    match roundsman_standing {
        RoundsmanStanding::RoundsmanStandingSnapshot(roundsman_snapshot)
        | RoundsmanStanding::RoundsmanStandingOperation(_, Some(roundsman_snapshot)) => {
            Some(roundsman_snapshot.roundsman_snapshot_reading.clone())
        }
        _ => None,
    }
}
