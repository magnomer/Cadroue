use alloc::string::String;

use crate::foreman::contract::{ForemanSession, ForemanStatus, ForemanVerdict};
use crate::headcount::contract::HeadcountRack;
use crate::quire::contract::QuireSession;

#[derive(Clone, Debug, PartialEq)]
pub struct RosterOverview {
    pub roster_overview_status: ForemanStatus,
    pub roster_overview_removal: bool,
    pub roster_overview_name: Option<String>,
    pub roster_overview_ordinal: Option<u32>,
}

pub trait RosterContract {
    fn roster_overview_read(
        &self,
        foreman_session: &ForemanSession,
        headcount_rack: &HeadcountRack,
        quire_session: &QuireSession,
        roster_station: [u8; 16],
    ) -> Option<RosterOverview>;

    fn roster_selection_remove(
        &self,
        foreman_session: &mut ForemanSession,
        headcount_rack: &mut HeadcountRack,
        roster_station: [u8; 16],
    ) -> ForemanVerdict;

    fn roster_batch_remove(
        &self,
        foreman_session: &mut ForemanSession,
        headcount_rack: &mut HeadcountRack,
        roster_tab: [u8; 16],
        roster_batch: [u8; 16],
        roster_confirmation: bool,
    ) -> ForemanVerdict;

    fn roster_work_reset(
        &self,
        foreman_session: &mut ForemanSession,
        headcount_rack: &HeadcountRack,
        roster_tab: [u8; 16],
        roster_item: [u8; 16],
    ) -> ForemanVerdict;

    fn roster_work_cancel(
        &self,
        foreman_session: &mut ForemanSession,
        headcount_rack: &HeadcountRack,
        roster_tab: [u8; 16],
        roster_item: [u8; 16],
    ) -> ForemanVerdict;

    fn roster_board_clear(
        &self,
        foreman_session: &mut ForemanSession,
        headcount_rack: &mut HeadcountRack,
        roster_station: [u8; 16],
        roster_confirmation: bool,
    ) -> ForemanVerdict;

    fn roster_done_clear(
        &self,
        foreman_session: &mut ForemanSession,
        headcount_rack: &mut HeadcountRack,
        roster_station: [u8; 16],
        roster_confirmation: bool,
    ) -> ForemanVerdict;

    fn roster_line_select(
        &self,
        foreman_session: &ForemanSession,
        headcount_rack: &mut HeadcountRack,
        roster_tab: [u8; 16],
        roster_identity: [u8; 16],
        roster_range: bool,
        roster_inversion: bool,
        roster_order: &[[u8; 16]],
    ) -> bool;

    fn roster_batch_select(
        &self,
        foreman_session: &ForemanSession,
        headcount_rack: &mut HeadcountRack,
        roster_tab: [u8; 16],
        roster_batch: [u8; 16],
    ) -> bool;
}
