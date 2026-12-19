use alloc::vec::Vec;
use core::sync::atomic::Ordering;

use cadroue_application::depot::contract::{DepotStoredFact, DepotStoredSnapshot, DepotTicket};
use cadroue_application::sentinel::contract::SentinelIdentity;
use cadroue_application::wharf::contract::WharfState;

use crate::atelier::contract::{AtelierCell, AtelierCloseAnswer, AtelierGate, AtelierSession};
use crate::atelier::hold;
use crate::footage::contract::FootageSession;

pub(super) fn atelier_drain_start(
    atelier_cell: &AtelierCell,
    atelier_session: &mut AtelierSession,
    atelier_gate: Option<&AtelierGate>,
) -> Result<Vec<FootageSession>, AtelierCloseAnswer> {
    if atelier_cell.atelier_occupancy.swap(true, Ordering::Acquire) {
        return Err(AtelierCloseAnswer::AtelierCloseOccupancy);
    }
    if let Some(atelier_gate) = atelier_gate
        && !hold::atelier_gate_close(atelier_gate)
    {
        atelier_cell
            .atelier_occupancy
            .store(false, Ordering::SeqCst);
        return Err(AtelierCloseAnswer::AtelierCloseOccupancy);
    }
    if atelier_session.atelier_drain_flag {
        return Err(atelier_drain_finish(atelier_session));
    }
    atelier_session.atelier_drain_flag = true;
    let atelier_stalls = core::mem::take(&mut atelier_session.atelier_rack.atelier_stall_list)
        .into_iter()
        .map(|(_, footage_session)| footage_session)
        .collect();
    let _ = atelier_session
        .atelier_rack
        .formulary_hold
        .formulary_blueprint
        .take();
    Ok(atelier_stalls)
}

pub(super) fn atelier_drain_finish(_atelier_session: &mut AtelierSession) -> AtelierCloseAnswer {
    AtelierCloseAnswer::AtelierCloseAcceptance
}

pub(super) fn atelier_stale_read(
    depot_snapshot: &DepotStoredSnapshot,
) -> Vec<(DepotTicket, SentinelIdentity)> {
    depot_snapshot
        .depot_list
        .iter()
        .filter_map(|depot_entry| {
            if depot_entry.depot_item.wharf_run_state.wharf_state != WharfState::WharfStateRunning {
                return None;
            }
            let DepotStoredFact::DepotValue(depot_owner) = depot_entry.depot_owner else {
                return None;
            };
            Some((
                DepotTicket {
                    depot_revision: depot_snapshot.depot_revision,
                    depot_partition: depot_entry.depot_partition,
                    depot_work: depot_entry.depot_item.wharf_identity,
                    depot_admission: depot_entry.depot_admission,
                    depot_generation: depot_entry.depot_generation,
                    depot_owner: depot_entry.depot_owner,
                },
                SentinelIdentity {
                    sentinel_pid: depot_owner.depot_process,
                    sentinel_creation: depot_owner.depot_creation,
                },
            ))
        })
        .collect()
}
