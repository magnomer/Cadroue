pub mod contract;
mod conversion;
mod plan;
mod policy;

use alloc::{collections::BTreeMap, string::String, vec::Vec};

use cadroue_application::marshal::contract::MarshalToken;
use cadroue_application::roundsman::RoundsmanEntrance as RoundsmanUnit;
use cadroue_application::roundsman::contract::{
    RoundsmanContract as RoundsmanSource, RoundsmanOrder, RoundsmanRefusal,
};

use crate::roundsman::contract::{
    RoundsmanCaseCompletion, RoundsmanCaseDenial, RoundsmanCaseOrder, RoundsmanCaseReading,
    RoundsmanCaseSettlement, RoundsmanCaseStream, RoundsmanCompletion, RoundsmanContract,
    RoundsmanDenial, RoundsmanReading, RoundsmanResult, RoundsmanSnapshot, RoundsmanWake,
};

use self::plan::RoundsmanCaseDraft;
use self::policy::{RoundsmanActiveOperation, RoundsmanStanding};

const ROUNDSMAN_DRAIN_TIMEOUT: u64 = 5_000;

pub struct RoundsmanSession {
    roundsman_unit: RoundsmanUnit,
    roundsman_wake: Option<RoundsmanWake>,
    roundsman_serial_counter: u64,
    roundsman_standing: RoundsmanStanding,
    roundsman_cases: BTreeMap<[u8; 16], RoundsmanCaseDraft>,
    roundsman_probe_completions: BTreeMap<u64, RoundsmanCompletion>,
}

#[must_use]
pub struct RoundsmanDrain {
    roundsman_drain_unit: RoundsmanUnit,
    roundsman_drain_tokens: Vec<MarshalToken>,
}

pub struct RoundsmanEntrance;

impl RoundsmanEntrance {
    pub fn roundsman_probe_record(
        &self,
        roundsman_session: &mut RoundsmanSession,
        roundsman_serial: u64,
        roundsman_completion: RoundsmanCompletion,
    ) {
        roundsman_session
            .roundsman_probe_completions
            .insert(roundsman_serial, roundsman_completion);
    }
    pub fn roundsman_case_record(
        &self,
        roundsman_session: &mut RoundsmanSession,
        roundsman_serial: u64,
        roundsman_completion: RoundsmanCaseCompletion,
    ) {
        plan::roundsman_completion_record(
            &mut roundsman_session.roundsman_cases,
            roundsman_serial,
            roundsman_completion,
        );
    }
    fn roundsman_operation_start(
        &self,
        roundsman_session: &mut RoundsmanSession,
        roundsman_folder: &str,
    ) -> Result<RoundsmanActiveOperation, RoundsmanDenial> {
        let roundsman_serial =
            policy::roundsman_serial_create(&mut roundsman_session.roundsman_serial_counter)
                .ok_or(RoundsmanDenial::RoundsmanDenialExhaustion)?;
        let roundsman_wake = conversion::roundsman_wake_build(
            &roundsman_session.roundsman_wake,
            roundsman_serial,
            None,
        );
        let roundsman_order = RoundsmanOrder::RoundsmanProbeOrder {
            roundsman_order_folder: String::from(roundsman_folder),
        };
        let roundsman_token = RoundsmanSource::roundsman_work_start(
            &roundsman_session.roundsman_unit,
            roundsman_order,
            roundsman_wake,
        )
        .map_err(|_| RoundsmanDenial::RoundsmanDenialWorker)?;
        Ok(RoundsmanActiveOperation {
            roundsman_active_serial: roundsman_serial,
            roundsman_active_folder: String::from(roundsman_folder),
            roundsman_active_token: roundsman_token,
        })
    }
    fn roundsman_probe_start(
        &self,
        roundsman_session: &mut RoundsmanSession,
        roundsman_folder: &str,
        roundsman_history: Option<RoundsmanSnapshot>,
    ) -> Result<(), RoundsmanDenial> {
        if let Some(roundsman_operation) =
            policy::roundsman_standing_reset(&mut roundsman_session.roundsman_standing)
        {
            self.roundsman_active_cancel(roundsman_session, roundsman_operation);
        }
        let roundsman_result = self.roundsman_operation_start(roundsman_session, roundsman_folder);
        policy::roundsman_probe_set(
            &mut roundsman_session.roundsman_standing,
            roundsman_folder,
            roundsman_history,
            roundsman_result,
        )
    }
    fn roundsman_active_cancel(
        &self,
        roundsman_session: &mut RoundsmanSession,
        roundsman_operation: RoundsmanActiveOperation,
    ) {
        roundsman_session
            .roundsman_probe_completions
            .remove(&roundsman_operation.roundsman_active_serial);
        let _ = RoundsmanSource::roundsman_work_cancel(
            &roundsman_session.roundsman_unit,
            roundsman_operation.roundsman_active_token,
        );
        let _ = RoundsmanSource::roundsman_work_clear(
            &roundsman_session.roundsman_unit,
            roundsman_operation.roundsman_active_token,
        );
    }
}

impl RoundsmanContract for RoundsmanEntrance {
    fn roundsman_create(
        &self,
        roundsman_unit: RoundsmanUnit,
        roundsman_wake: Option<RoundsmanWake>,
    ) -> RoundsmanSession {
        RoundsmanSession {
            roundsman_unit,
            roundsman_wake,
            roundsman_serial_counter: 0,
            roundsman_standing: RoundsmanStanding::RoundsmanStandingAbsence,
            roundsman_cases: BTreeMap::new(),
            roundsman_probe_completions: BTreeMap::new(),
        }
    }
    fn roundsman_open(
        &self,
        roundsman_session: &mut RoundsmanSession,
        roundsman_folder: &str,
    ) -> Result<Option<RoundsmanReading>, RoundsmanDenial> {
        let roundsman_history = match &roundsman_session.roundsman_standing {
            RoundsmanStanding::RoundsmanStandingSnapshot(roundsman_snapshot)
                if roundsman_snapshot.roundsman_snapshot_folder == roundsman_folder =>
            {
                if policy::roundsman_reuse_check(roundsman_snapshot) {
                    return Ok(Some(roundsman_snapshot.roundsman_snapshot_reading.clone()));
                }
                Some(roundsman_snapshot.clone())
            }
            RoundsmanStanding::RoundsmanStandingOperation(roundsman_operation, _)
                if roundsman_operation.roundsman_active_folder == roundsman_folder =>
            {
                return Ok(policy::roundsman_snapshot_read(
                    &roundsman_session.roundsman_standing,
                ));
            }
            _ => None,
        };
        self.roundsman_probe_start(roundsman_session, roundsman_folder, roundsman_history)?;
        Ok(policy::roundsman_snapshot_read(
            &roundsman_session.roundsman_standing,
        ))
    }

    fn roundsman_read(&self, roundsman_session: &RoundsmanSession) -> Option<RoundsmanReading> {
        policy::roundsman_snapshot_read(&roundsman_session.roundsman_standing)
    }
    fn roundsman_result_read(
        &self,
        roundsman_session: &RoundsmanSession,
        roundsman_folder: &str,
    ) -> RoundsmanResult {
        policy::roundsman_result_build(&roundsman_session.roundsman_standing, roundsman_folder)
    }
    fn roundsman_check(
        &self,
        roundsman_session: &mut RoundsmanSession,
        roundsman_folder: &str,
    ) -> Result<(), RoundsmanDenial> {
        self.roundsman_probe_start(roundsman_session, roundsman_folder, None)
    }
    fn roundsman_cancel(&self, roundsman_session: &mut RoundsmanSession) {
        if let Some(roundsman_operation) =
            policy::roundsman_standing_cancel(&mut roundsman_session.roundsman_standing)
        {
            self.roundsman_active_cancel(roundsman_session, roundsman_operation);
        }
    }
    fn roundsman_finish(
        &self,
        roundsman_session: &mut RoundsmanSession,
        roundsman_serial: u64,
        roundsman_folder: Option<&str>,
    ) -> Option<RoundsmanSnapshot> {
        if !policy::roundsman_active_check(&roundsman_session.roundsman_standing, roundsman_serial)
        {
            roundsman_session
                .roundsman_probe_completions
                .remove(&roundsman_serial);
            return None;
        }
        let roundsman_completion = roundsman_session
            .roundsman_probe_completions
            .remove(&roundsman_serial)?;
        let roundsman_operation =
            policy::roundsman_standing_cancel(&mut roundsman_session.roundsman_standing)?;
        if roundsman_completion.roundsman_completion_cancellation {
            return None;
        }
        let roundsman_settlement = match roundsman_completion.roundsman_completion_result {
            Ok(roundsman_settlement) => roundsman_settlement,
            Err(RoundsmanRefusal::RoundsmanRefusalCancellation) => return None,
            Err(RoundsmanRefusal::RoundsmanRefusalDrift) => {
                conversion::roundsman_settlement_convert(RoundsmanSource::roundsman_absence_create(
                    &roundsman_session.roundsman_unit,
                ))
            }
        };
        if roundsman_folder.is_some_and(|roundsman_folder| {
            roundsman_folder != roundsman_operation.roundsman_active_folder
        }) {
            roundsman_session.roundsman_standing = RoundsmanStanding::RoundsmanStandingAbsence;
            return None;
        }
        let roundsman_snapshot = RoundsmanSnapshot {
            roundsman_snapshot_folder: roundsman_operation.roundsman_active_folder,
            roundsman_snapshot_completion: roundsman_settlement.roundsman_settlement_completion,
            roundsman_snapshot_reading: roundsman_settlement.roundsman_settlement_reading,
        };
        roundsman_session.roundsman_standing =
            RoundsmanStanding::RoundsmanStandingSnapshot(roundsman_snapshot.clone());
        Some(roundsman_snapshot)
    }

    fn roundsman_case_start(
        &self,
        roundsman_session: &mut RoundsmanSession,
        roundsman_key: [u8; 16],
        roundsman_order: RoundsmanCaseOrder,
    ) -> Result<(), RoundsmanCaseDenial> {
        if plan::roundsman_operation_read(&roundsman_session.roundsman_cases, roundsman_key)
            .is_some()
        {
            return Err(RoundsmanCaseDenial::RoundsmanCaseRunning);
        }
        let roundsman_serial =
            policy::roundsman_serial_create(&mut roundsman_session.roundsman_serial_counter)
                .ok_or(RoundsmanCaseDenial::RoundsmanCaseExhaustion)?;
        let roundsman_revision = roundsman_order.roundsman_order_revision;
        let roundsman_stream = roundsman_order.roundsman_order_stream;
        let roundsman_wake = conversion::roundsman_wake_build(
            &roundsman_session.roundsman_wake,
            roundsman_serial,
            Some(roundsman_revision),
        );
        let roundsman_token = RoundsmanSource::roundsman_work_start(
            &roundsman_session.roundsman_unit,
            RoundsmanOrder::RoundsmanCaseOrder {
                roundsman_order_folder: roundsman_order.roundsman_order_folder,
                roundsman_order_revision: roundsman_revision,
                roundsman_order_group: conversion::roundsman_group_convert(roundsman_stream),
                roundsman_order_encoder: roundsman_order.roundsman_order_encoder,
            },
            roundsman_wake,
        )
        .map_err(|_| {
            plan::roundsman_stock_apply(
                roundsman_session
                    .roundsman_cases
                    .entry(roundsman_key)
                    .or_default(),
                roundsman_stream,
                roundsman_revision,
                None,
                false,
            );
            RoundsmanCaseDenial::RoundsmanCaseWorker
        })?;
        plan::roundsman_operation_record(
            &mut roundsman_session.roundsman_cases,
            roundsman_key,
            roundsman_serial,
            roundsman_revision,
            roundsman_stream,
            roundsman_token,
        );
        Ok(())
    }

    fn roundsman_case_read(
        &self,
        roundsman_session: &RoundsmanSession,
        roundsman_key: [u8; 16],
        roundsman_availability: bool,
        roundsman_stream: RoundsmanCaseStream,
    ) -> Result<RoundsmanCaseReading, RoundsmanCaseDenial> {
        if !roundsman_availability {
            return Err(RoundsmanCaseDenial::RoundsmanCaseAbsence);
        }
        Ok(plan::roundsman_reading_build(
            roundsman_session.roundsman_cases.get(&roundsman_key),
            roundsman_stream,
        ))
    }

    fn roundsman_case_cancel(
        &self,
        roundsman_session: &mut RoundsmanSession,
        roundsman_key: [u8; 16],
    ) {
        if let Some(roundsman_operation) =
            plan::roundsman_operation_read(&roundsman_session.roundsman_cases, roundsman_key)
        {
            let _ = RoundsmanSource::roundsman_work_cancel(
                &roundsman_session.roundsman_unit,
                roundsman_operation.roundsman_operation_token,
            );
        }
    }

    fn roundsman_case_find(
        &self,
        roundsman_session: &RoundsmanSession,
        roundsman_serial: u64,
    ) -> Option<[u8; 16]> {
        plan::roundsman_serial_find(&roundsman_session.roundsman_cases, roundsman_serial)
    }

    fn roundsman_case_finish(
        &self,
        roundsman_session: &mut RoundsmanSession,
        roundsman_serial: u64,
        roundsman_key: [u8; 16],
        roundsman_availability: bool,
        roundsman_current: Option<u64>,
    ) -> Option<RoundsmanCaseSettlement> {
        plan::roundsman_settlement_create(
            &mut roundsman_session.roundsman_cases,
            roundsman_serial,
            roundsman_key,
            roundsman_availability,
            roundsman_current,
        )
    }

    fn roundsman_case_remove(
        &self,
        roundsman_session: &mut RoundsmanSession,
        roundsman_keys: &[[u8; 16]],
    ) -> RoundsmanDrain {
        let roundsman_tokens =
            plan::roundsman_case_clear(&mut roundsman_session.roundsman_cases, roundsman_keys);
        roundsman_drain_create(roundsman_session.roundsman_unit.clone(), roundsman_tokens)
    }
    fn roundsman_close(&self, mut roundsman_session: RoundsmanSession) -> RoundsmanDrain {
        let mut roundsman_tokens = Vec::new();
        if let Some(roundsman_operation) =
            policy::roundsman_standing_reset(&mut roundsman_session.roundsman_standing)
        {
            roundsman_tokens.push(roundsman_operation.roundsman_active_token);
        }
        roundsman_tokens.extend(plan::roundsman_cases_clear(
            &mut roundsman_session.roundsman_cases,
        ));
        roundsman_drain_create(roundsman_session.roundsman_unit, roundsman_tokens)
    }
    fn roundsman_drain_run(&self, roundsman_drain: RoundsmanDrain) {
        if !roundsman_drain.roundsman_drain_tokens.is_empty() {
            let _ = RoundsmanSource::roundsman_drain_run(
                &roundsman_drain.roundsman_drain_unit,
                &roundsman_drain.roundsman_drain_tokens,
                ROUNDSMAN_DRAIN_TIMEOUT,
            );
        }
    }
}

fn roundsman_drain_create(
    roundsman_unit: RoundsmanUnit,
    roundsman_tokens: Vec<MarshalToken>,
) -> RoundsmanDrain {
    for &roundsman_token in &roundsman_tokens {
        let _ = RoundsmanSource::roundsman_work_cancel(&roundsman_unit, roundsman_token);
    }
    RoundsmanDrain {
        roundsman_drain_unit: roundsman_unit,
        roundsman_drain_tokens: roundsman_tokens,
    }
}
