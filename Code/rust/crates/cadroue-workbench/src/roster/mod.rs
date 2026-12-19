pub mod contract;

use crate::foreman::ForemanEntrance;
use crate::foreman::contract::{
    ForemanAction, ForemanContract as _, ForemanSession, ForemanVerdict,
};
use crate::headcount::HeadcountEntrance;
use crate::headcount::contract::{HeadcountContract, HeadcountRack};
use crate::quire::QuireEntrance;
use crate::quire::contract::{QuireContract as _, QuireSession};
use crate::roster::contract::{RosterContract, RosterOverview};

pub struct RosterEntrance;

impl RosterContract for RosterEntrance {
    fn roster_overview_read(
        &self,
        foreman_session: &ForemanSession,
        headcount_rack: &HeadcountRack,
        quire_session: &QuireSession,
        roster_station: [u8; 16],
    ) -> Option<RosterOverview> {
        let roster_station = if roster_station == [0; 16] {
            ForemanEntrance
                .foreman_board_read(foreman_session)
                .foreman_board_stations
                .into_iter()
                .find(|roster_entry| roster_entry.foreman_station_tab.is_none())?
                .foreman_station_id
        } else {
            roster_station
        };
        let roster_status = ForemanEntrance.foreman_status_read(foreman_session, roster_station)?;
        let roster_removal = roster_status
            .foreman_status_tab
            .and_then(|roster_tab| headcount_rack.get(&roster_tab))
            .is_some_and(|headcount_board| {
                !HeadcountContract::headcount_selection_read(&HeadcountEntrance, headcount_board)
                    .is_empty()
            });
        let (roster_name, roster_ordinal) = roster_status
            .foreman_status_tab
            .and_then(|roster_tab| {
                QuireEntrance
                    .quire_titles_read(quire_session)
                    .into_iter()
                    .find(|quire_title| quire_title.quire_tab.quire_identity == roster_tab)
                    .map(|quire_title| {
                        (quire_title.quire_tab.quire_name, quire_title.quire_ordinal)
                    })
            })
            .unwrap_or((None, None));
        Some(RosterOverview {
            roster_overview_status: roster_status,
            roster_overview_removal: roster_removal,
            roster_overview_name: roster_name,
            roster_overview_ordinal: roster_ordinal,
        })
    }

    fn roster_selection_remove(
        &self,
        foreman_session: &mut ForemanSession,
        headcount_rack: &mut HeadcountRack,
        roster_station: [u8; 16],
    ) -> ForemanVerdict {
        let roster_list = ForemanEntrance
            .foreman_status_read(foreman_session, roster_station)
            .and_then(|roster_status| roster_status.foreman_status_tab)
            .and_then(|roster_tab| headcount_rack.get(&roster_tab))
            .map(|headcount_board| {
                HeadcountContract::headcount_selection_read(&HeadcountEntrance, headcount_board)
            })
            .unwrap_or_default();
        let roster_action = ForemanAction::ForemanRemoveAction {
            foreman_action_list: roster_list.clone(),
        };
        roster_remove_apply(
            foreman_session,
            headcount_rack,
            roster_station,
            roster_action,
            &roster_list,
        )
    }

    fn roster_batch_remove(
        &self,
        foreman_session: &mut ForemanSession,
        headcount_rack: &mut HeadcountRack,
        roster_tab: [u8; 16],
        roster_batch: [u8; 16],
        roster_confirmation: bool,
    ) -> ForemanVerdict {
        let roster_list = headcount_rack
            .get(&roster_tab)
            .map(|headcount_board| {
                HeadcountContract::headcount_batch_read(
                    &HeadcountEntrance,
                    headcount_board,
                    roster_batch,
                )
            })
            .unwrap_or_default();
        let roster_station = roster_station_find(foreman_session, roster_tab);
        let roster_action = ForemanAction::ForemanBatchAction {
            foreman_action_list: roster_list.clone(),
            foreman_action_confirmation: roster_confirmation,
        };
        roster_remove_apply(
            foreman_session,
            headcount_rack,
            roster_station,
            roster_action,
            &roster_list,
        )
    }

    fn roster_work_reset(
        &self,
        foreman_session: &mut ForemanSession,
        headcount_rack: &HeadcountRack,
        roster_tab: [u8; 16],
        roster_item: [u8; 16],
    ) -> ForemanVerdict {
        let roster_list = headcount_rack
            .get(&roster_tab)
            .map(|headcount_board| {
                HeadcountContract::headcount_restart_read(
                    &HeadcountEntrance,
                    headcount_board,
                    roster_item,
                )
            })
            .unwrap_or_default();
        let roster_station = roster_station_find(foreman_session, roster_tab);
        ForemanEntrance.foreman_control_apply(
            foreman_session,
            roster_station,
            ForemanAction::ForemanRetryAction {
                foreman_action_list: roster_list,
            },
        )
    }

    fn roster_work_cancel(
        &self,
        foreman_session: &mut ForemanSession,
        headcount_rack: &HeadcountRack,
        roster_tab: [u8; 16],
        roster_item: [u8; 16],
    ) -> ForemanVerdict {
        let (roster_backlog, roster_running) = headcount_rack
            .get(&roster_tab)
            .map(|headcount_board| {
                HeadcountContract::headcount_cancel_read(
                    &HeadcountEntrance,
                    headcount_board,
                    roster_item,
                )
            })
            .unwrap_or_default();
        let roster_station = roster_station_find(foreman_session, roster_tab);
        ForemanEntrance.foreman_control_apply(
            foreman_session,
            roster_station,
            ForemanAction::ForemanRecallAction {
                foreman_action_backlog: roster_backlog,
                foreman_action_running: roster_running,
            },
        )
    }

    fn roster_board_clear(
        &self,
        foreman_session: &mut ForemanSession,
        headcount_rack: &mut HeadcountRack,
        roster_station: [u8; 16],
        roster_confirmation: bool,
    ) -> ForemanVerdict {
        roster_clear_apply(
            foreman_session,
            headcount_rack,
            roster_station,
            ForemanAction::ForemanDeleteAction {
                foreman_action_confirmation: roster_confirmation,
            },
        )
    }

    fn roster_done_clear(
        &self,
        foreman_session: &mut ForemanSession,
        headcount_rack: &mut HeadcountRack,
        roster_station: [u8; 16],
        roster_confirmation: bool,
    ) -> ForemanVerdict {
        roster_clear_apply(
            foreman_session,
            headcount_rack,
            roster_station,
            ForemanAction::ForemanClearAction {
                foreman_action_confirmation: roster_confirmation,
            },
        )
    }

    fn roster_line_select(
        &self,
        _foreman_session: &ForemanSession,
        headcount_rack: &mut HeadcountRack,
        roster_tab: [u8; 16],
        roster_identity: [u8; 16],
        roster_range: bool,
        roster_inversion: bool,
        roster_order: &[[u8; 16]],
    ) -> bool {
        headcount_rack
            .get_mut(&roster_tab)
            .is_some_and(|headcount_board| {
                HeadcountContract::headcount_select(
                    &HeadcountEntrance,
                    headcount_board,
                    roster_identity,
                    roster_range,
                    roster_inversion,
                    roster_order,
                )
            })
    }

    fn roster_batch_select(
        &self,
        _foreman_session: &ForemanSession,
        headcount_rack: &mut HeadcountRack,
        roster_tab: [u8; 16],
        roster_batch: [u8; 16],
    ) -> bool {
        headcount_rack
            .get_mut(&roster_tab)
            .is_some_and(|headcount_board| {
                HeadcountContract::headcount_batch_select(
                    &HeadcountEntrance,
                    headcount_board,
                    roster_batch,
                )
            })
    }
}

fn roster_remove_apply(
    foreman_session: &mut ForemanSession,
    headcount_rack: &mut HeadcountRack,
    roster_station: [u8; 16],
    roster_action: ForemanAction,
    roster_list: &[[u8; 16]],
) -> ForemanVerdict {
    let roster_verdict =
        ForemanEntrance.foreman_control_apply(foreman_session, roster_station, roster_action);
    if matches!(
        roster_verdict,
        ForemanVerdict::ForemanAcceptance | ForemanVerdict::ForemanAdvisory(_)
    ) {
        for headcount_board in headcount_rack.values_mut() {
            HeadcountContract::headcount_selection_remove(
                &HeadcountEntrance,
                headcount_board,
                roster_list,
            );
        }
    }
    roster_verdict
}

fn roster_clear_apply(
    foreman_session: &mut ForemanSession,
    headcount_rack: &mut HeadcountRack,
    roster_station: [u8; 16],
    roster_action: ForemanAction,
) -> ForemanVerdict {
    let roster_verdict =
        ForemanEntrance.foreman_control_apply(foreman_session, roster_station, roster_action);
    if roster_verdict == ForemanVerdict::ForemanAcceptance {
        for headcount_board in headcount_rack.values_mut() {
            HeadcountContract::headcount_selection_clear(&HeadcountEntrance, headcount_board);
        }
    }
    roster_verdict
}

fn roster_station_find(foreman_session: &ForemanSession, roster_tab: [u8; 16]) -> [u8; 16] {
    ForemanEntrance
        .foreman_board_read(foreman_session)
        .foreman_board_stations
        .into_iter()
        .find(|foreman_station| foreman_station.foreman_station_tab == Some(roster_tab))
        .map_or([0u8; 16], |foreman_station| {
            foreman_station.foreman_station_id
        })
}
