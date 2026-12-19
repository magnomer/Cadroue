use crate::foreman::contract::{ForemanRunnerNotice, ForemanSnapshot};

use super::ForemanSession;
use super::session::{
    foreman_notice_send, foreman_snapshot_find, foreman_snapshot_remove, foreman_snapshot_set,
};

pub(super) fn foreman_runner_apply(
    foreman_session: &mut ForemanSession,
    foreman_token: u64,
    foreman_notice: ForemanRunnerNotice,
) -> Option<[u8; 16]> {
    let foreman_entry = foreman_session
        .foreman_stations
        .iter_mut()
        .find(|foreman_entry| foreman_entry.foreman_entry_token == Some(foreman_token))?;
    let foreman_station = foreman_entry.foreman_entry_id;
    let mut foreman_continuation = None;
    match foreman_notice {
        ForemanRunnerNotice::ForemanStateNotice(foreman_state) => {
            let foreman_item = foreman_entry.foreman_entry_item.take();
            foreman_entry.foreman_entry_respite |= foreman_state.foreman_state_respite;
            foreman_entry.foreman_entry_running =
                foreman_state.foreman_state_running && !foreman_entry.foreman_entry_respite;
            foreman_entry.foreman_entry_item = foreman_state.foreman_state_item;
            if !foreman_state.foreman_state_running {
                foreman_entry.foreman_entry_caution = None;
                foreman_entry.foreman_entry_fault = foreman_state.foreman_state_fault;
                if foreman_entry.foreman_entry_fault.is_none()
                    && !foreman_entry.foreman_entry_respite
                {
                    foreman_continuation = Some(foreman_station);
                }
                foreman_entry.foreman_entry_token = None;
                if let Some(foreman_work) = foreman_item {
                    foreman_snapshot_remove(foreman_session, foreman_work);
                }
            } else if let Some(foreman_work) = foreman_item
                .filter(|foreman_work| Some(*foreman_work) != foreman_state.foreman_state_item)
            {
                foreman_snapshot_remove(foreman_session, foreman_work);
            }
            foreman_notice_send(foreman_session);
        }
        ForemanRunnerNotice::ForemanRunningNotice(foreman_work) => {
            foreman_entry.foreman_entry_item = Some(foreman_work);
            foreman_snapshot_set(
                foreman_session,
                ForemanSnapshot {
                    foreman_snapshot_work: foreman_work,
                    ..ForemanSnapshot::default()
                },
            );
            foreman_notice_send(foreman_session);
        }
        ForemanRunnerNotice::ForemanAdvanceNotice(foreman_advance) => {
            let (foreman_output, foreman_message) =
                foreman_snapshot_find(foreman_session, foreman_advance.foreman_advance_work)
                    .map(|foreman_snapshot| {
                        (
                            foreman_snapshot.foreman_snapshot_output.clone(),
                            foreman_snapshot.foreman_snapshot_message.clone(),
                        )
                    })
                    .unwrap_or_default();
            foreman_snapshot_set(
                foreman_session,
                ForemanSnapshot {
                    foreman_snapshot_work: foreman_advance.foreman_advance_work,
                    foreman_snapshot_output: foreman_output,
                    foreman_snapshot_stage: foreman_advance.foreman_advance_stage,
                    foreman_snapshot_fraction: foreman_advance.foreman_advance_fraction,
                    foreman_snapshot_message: foreman_message,
                    foreman_snapshot_suspension: false,
                    ..ForemanSnapshot::default()
                },
            );
            foreman_notice_send(foreman_session);
        }
    }
    foreman_continuation
}
