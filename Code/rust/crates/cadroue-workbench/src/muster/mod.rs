pub mod contract;

use crate::foreman::{
    ForemanEntrance as ForemanWork,
    contract::{ForemanAction, ForemanBoard, ForemanContract as _, ForemanSession},
};
use crate::muster::contract::MusterContract;

pub struct MusterEntrance;

impl MusterContract for MusterEntrance {
    fn muster_execution_start(&self, foreman_session: &mut ForemanSession, muster_urgency: bool) {
        ForemanWork.foreman_summary_update(foreman_session);
        if !muster_urgency {
            return;
        }
        let foreman_board = ForemanWork.foreman_board_read(foreman_session);
        if let Some(foreman_station) = muster_station_select(&foreman_board) {
            let _ = ForemanWork.foreman_control_apply(
                foreman_session,
                foreman_station,
                ForemanAction::ForemanStartAction,
            );
        }
    }
}

fn muster_station_select(foreman_board: &ForemanBoard) -> Option<[u8; 16]> {
    let foreman_activity = foreman_board
        .foreman_board_stations
        .iter()
        .any(|foreman_station| {
            foreman_station.foreman_station_running
                && !foreman_station.foreman_station_respite
                && !foreman_station.foreman_station_suspension
        });
    if foreman_activity {
        return None;
    }
    foreman_board
        .foreman_board_stations
        .iter()
        .find(|foreman_station| !foreman_station.foreman_station_running)
        .or_else(|| {
            foreman_board
                .foreman_board_stations
                .iter()
                .find(|foreman_station| {
                    foreman_station.foreman_station_respite
                        || foreman_station.foreman_station_suspension
                })
        })
        .map(|foreman_station| foreman_station.foreman_station_id)
}
