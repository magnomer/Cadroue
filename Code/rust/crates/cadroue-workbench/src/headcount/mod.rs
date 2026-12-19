pub mod contract;
mod convert;
mod pick;
mod snapshot;

use alloc::{
    boxed::Box,
    collections::{BTreeMap, BTreeSet},
    string::String,
    vec::Vec,
};

use cadroue_application::depot::{DepotEntrance, contract::DepotContract};
use cadroue_application::headcount::{
    HeadcountEntrance as HeadcountApplication,
    contract::{self as application, HeadcountSnapshot},
};
use cadroue_application::timekeeper::{TimekeeperEntrance, contract::TimekeeperContract};
use cadroue_application::wayfinder::{WayfinderEntrance, contract::WayfinderContract};

use crate::foreman::ForemanEntrance;
use crate::foreman::contract::{ForemanContract, ForemanSession};
use crate::headcount::contract::{
    HeadcountAdvance, HeadcountCondition, HeadcountContract, HeadcountDetail, HeadcountObservation,
    HeadcountOffer, HeadcountRack, HeadcountReading, HeadcountRefusal, HeadcountView,
};

#[derive(Clone)]
pub struct HeadcountSession {
    headcount_application: HeadcountApplication,
    headcount_depot: DepotEntrance,
    wayfinder_entrance: WayfinderEntrance,
    headcount_timekeeper: TimekeeperEntrance,
    headcount_snapshot: HeadcountSnapshot,
    headcount_reading: HeadcountReading,
    headcount_current: Option<[u8; 16]>,
    headcount_chosen: BTreeSet<[u8; 16]>,
    headcount_batch: Option<[u8; 16]>,
    headcount_advance: Vec<HeadcountAdvance>,
    headcount_name_table: BTreeMap<String, String>,
}

pub struct HeadcountEntrance;

impl HeadcountContract for HeadcountEntrance {
    fn headcount_create(
        &self,
        headcount_application: HeadcountApplication,
        headcount_depot: DepotEntrance,
        wayfinder_entrance: WayfinderEntrance,
        headcount_timekeeper: TimekeeperEntrance,
    ) -> HeadcountSession {
        HeadcountSession {
            headcount_application,
            headcount_depot,
            wayfinder_entrance,
            headcount_timekeeper,
            headcount_snapshot: HeadcountSnapshot::default(),
            headcount_reading: HeadcountReading::default(),
            headcount_current: None,
            headcount_chosen: BTreeSet::new(),
            headcount_batch: None,
            headcount_advance: Vec::new(),
            headcount_name_table: BTreeMap::new(),
        }
    }

    fn headcount_observation_read(
        &self,
        headcount_foreman: &ForemanSession,
        headcount_tab: [u8; 16],
    ) -> HeadcountObservation {
        HeadcountObservation {
            headcount_sharing: ForemanEntrance.foreman_sharing_read(headcount_foreman),
            headcount_crew: ForemanEntrance
                .foreman_runner_read(headcount_foreman, headcount_tab)
                .into_iter()
                .collect(),
            headcount_siblings: ForemanEntrance
                .foreman_board_read(headcount_foreman)
                .foreman_board_stations
                .into_iter()
                .map(|headcount_station| headcount_station.foreman_station_runner)
                .collect(),
            headcount_advance: ForemanEntrance
                .foreman_snapshot_read(headcount_foreman)
                .into_iter()
                .map(|headcount_snapshot| HeadcountAdvance {
                    headcount_identity: headcount_snapshot.foreman_snapshot_work,
                    headcount_fraction: headcount_snapshot.foreman_snapshot_fraction,
                    headcount_message: headcount_snapshot.foreman_snapshot_message,
                })
                .collect(),
        }
    }

    fn headcount_load(
        &self,
        headcount_session: &mut HeadcountSession,
        headcount_observation: HeadcountObservation,
    ) -> Result<(), HeadcountRefusal> {
        headcount_session.headcount_advance = headcount_observation.headcount_advance;
        let Some((headcount_snapshot, headcount_reading)) = headcount_reading_load(
            headcount_session,
            headcount_observation.headcount_crew,
            headcount_observation.headcount_siblings,
            headcount_observation.headcount_sharing,
        ) else {
            return Err(HeadcountRefusal::HeadcountUnavailability);
        };
        headcount_session.headcount_snapshot = headcount_snapshot;
        headcount_session.headcount_reading = headcount_reading;
        Ok(())
    }
    fn headcount_view_read(
        &self,
        headcount_rack: &HeadcountRack,
        headcount_foreman: &ForemanSession,
        headcount_tab: [u8; 16],
    ) -> Result<(bool, HeadcountView), HeadcountRefusal> {
        let headcount_board = headcount_rack
            .get(&headcount_tab)
            .ok_or(HeadcountRefusal::HeadcountAbsence)?;
        Ok((
            ForemanEntrance.foreman_sharing_read(headcount_foreman),
            snapshot::headcount_view_read(headcount_board),
        ))
    }
    fn headcount_select(
        &self,
        headcount_session: &mut HeadcountSession,
        headcount_identity: [u8; 16],
        headcount_range: bool,
        headcount_inversion: bool,
        headcount_order: &[[u8; 16]],
    ) -> bool {
        pick::headcount_select(
            headcount_session,
            headcount_identity,
            headcount_range,
            headcount_inversion,
            headcount_order,
        )
    }

    fn headcount_batch_select(
        &self,
        headcount_session: &mut HeadcountSession,
        headcount_batch: [u8; 16],
    ) -> bool {
        pick::headcount_batch_select(headcount_session, headcount_batch)
    }

    fn headcount_detail_read(
        &self,
        headcount_rack: &HeadcountRack,
        headcount_tab: [u8; 16],
    ) -> Result<HeadcountDetail, HeadcountRefusal> {
        use HeadcountRefusal::*;
        let headcount_session = headcount_rack.get(&headcount_tab).ok_or(HeadcountAbsence)?;
        let headcount_target = match pick::headcount_target_read(headcount_session) {
            pick::HeadcountTarget::HeadcountTargetLine(headcount_identity) => {
                application::HeadcountTarget::HeadcountTargetLine(headcount_identity)
            }
            pick::HeadcountTarget::HeadcountTargetBatch(headcount_batch) => {
                application::HeadcountTarget::HeadcountTargetBatch(headcount_batch)
            }
            pick::HeadcountTarget::HeadcountTargetAbsence => return Err(HeadcountAbsence),
        };
        let headcount_moment =
            TimekeeperContract::timekeeper_moment_read(&headcount_session.headcount_timekeeper)
                .ok_or(HeadcountUnavailability)?;
        let headcount_detail = application::HeadcountContract::headcount_detail_read(
            &headcount_session.headcount_application,
            &headcount_session.headcount_snapshot,
            headcount_target,
            convert::headcount_moment_convert(headcount_moment),
        )
        .ok_or(HeadcountAbsence)?;
        Ok(match headcount_detail {
            application::HeadcountDetail::HeadcountDetailLine(
                headcount_identity,
                headcount_job,
            ) => {
                let mut headcount_job = convert::headcount_job_convert(*headcount_job);
                if headcount_job.headcount_condition
                    == HeadcountCondition::HeadcountConditionRunning
                    && let Some(headcount_advance) =
                        snapshot::headcount_advance_find(headcount_session, headcount_identity)
                {
                    headcount_job.headcount_message = headcount_advance.headcount_message.clone();
                }
                HeadcountDetail::HeadcountDetailLine(Box::new(headcount_job))
            }
            application::HeadcountDetail::HeadcountDetailBatch(headcount_batch) => {
                HeadcountDetail::HeadcountDetailBatch(convert::headcount_batch_convert(
                    headcount_batch,
                ))
            }
        })
    }
    fn headcount_selection_read(&self, headcount_session: &HeadcountSession) -> Vec<[u8; 16]> {
        pick::headcount_selection_read(headcount_session)
    }

    fn headcount_selection_remove(
        &self,
        headcount_session: &mut HeadcountSession,
        headcount_list: &[[u8; 16]],
    ) {
        pick::headcount_selection_remove(headcount_session, headcount_list);
    }

    fn headcount_selection_clear(&self, headcount_session: &mut HeadcountSession) {
        pick::headcount_selection_clear(headcount_session);
    }

    fn headcount_batch_read(
        &self,
        headcount_session: &HeadcountSession,
        headcount_batch: [u8; 16],
    ) -> Vec<[u8; 16]> {
        pick::headcount_batch_read(headcount_session, headcount_batch)
    }

    fn headcount_offer_read(
        &self,
        headcount_session: &HeadcountSession,
        headcount_identity: [u8; 16],
    ) -> HeadcountOffer {
        let headcount_offer = pick::headcount_offer_read(headcount_session, headcount_identity);
        if headcount_offer != HeadcountOffer::HeadcountOfferAbsence {
            return headcount_offer;
        }
        let headcount_paths =
            Self::headcount_relay_read(self, headcount_session, headcount_identity);
        if headcount_paths.is_empty() {
            HeadcountOffer::HeadcountOfferAbsence
        } else {
            HeadcountOffer::HeadcountOfferRelay(headcount_paths.len())
        }
    }

    fn headcount_relay_read(
        &self,
        headcount_session: &HeadcountSession,
        headcount_identity: [u8; 16],
    ) -> Vec<String> {
        let mut headcount_keys = BTreeSet::new();
        let mut headcount_paths = Vec::new();
        for headcount_item in pick::headcount_relay_read(headcount_session, headcount_identity) {
            let Some(headcount_line) =
                snapshot::headcount_lines_read(&headcount_session.headcount_reading, None)
                    .find(|headcount_line| headcount_line.headcount_identity == headcount_item)
            else {
                continue;
            };
            let headcount_path = headcount_line.headcount_line_destination.trim();
            if headcount_path.is_empty()
                || !DepotContract::depot_file_exist(
                    &headcount_session.headcount_depot,
                    headcount_path,
                )
            {
                continue;
            }
            let headcount_key = headcount_session
                .wayfinder_entrance
                .wayfinder_key_read(headcount_path);
            if headcount_keys.insert(headcount_key) {
                headcount_paths.push(String::from(headcount_path));
            }
        }
        headcount_paths
    }

    fn headcount_restart_read(
        &self,
        headcount_session: &HeadcountSession,
        headcount_identity: [u8; 16],
    ) -> Vec<[u8; 16]> {
        pick::headcount_restart_read(headcount_session, headcount_identity)
    }

    fn headcount_cancel_read(
        &self,
        headcount_session: &HeadcountSession,
        headcount_identity: [u8; 16],
    ) -> (Vec<[u8; 16]>, Vec<[u8; 16]>) {
        pick::headcount_cancel_read(headcount_session, headcount_identity)
    }
}

fn headcount_reading_load(
    headcount_session: &mut HeadcountSession,
    headcount_crew: Vec<[u8; 16]>,
    headcount_siblings: Vec<[u8; 16]>,
    headcount_sharing: bool,
) -> Option<(HeadcountSnapshot, HeadcountReading)> {
    let depot_snapshot =
        DepotContract::depot_snapshot_read(&headcount_session.headcount_depot).ok()?;
    let (headcount_snapshot, headcount_reading) =
        application::HeadcountContract::headcount_reading_read(
            &headcount_session.headcount_application,
            depot_snapshot,
            &headcount_crew,
            &headcount_siblings,
            headcount_sharing,
        )?;
    let mut headcount_reading = convert::headcount_reading_convert(headcount_reading);
    headcount_names_resolve(headcount_session, &mut headcount_reading);
    Some((headcount_snapshot, headcount_reading))
}

fn headcount_names_resolve(
    headcount_session: &mut HeadcountSession,
    headcount_reading: &mut HeadcountReading,
) {
    let wayfinder_entrance = &headcount_session.wayfinder_entrance;
    let headcount_name_table = &mut headcount_session.headcount_name_table;
    for headcount_sheet in &mut headcount_reading.headcount_reading_sheets {
        for headcount_folio in &mut headcount_sheet.headcount_folios {
            for headcount_line in &mut headcount_folio.headcount_lines {
                if headcount_line.headcount_name.is_some() {
                    continue;
                }
                let headcount_destination = headcount_line.headcount_line_destination.trim();
                if headcount_destination.is_empty() {
                    continue;
                }
                let headcount_key = wayfinder_entrance.wayfinder_key_read(headcount_destination);
                let headcount_leaf = headcount_name_table
                    .entry(headcount_key)
                    .or_insert_with(|| {
                        String::from(wayfinder_entrance.wayfinder_leaf_read(headcount_destination))
                    })
                    .clone();
                if !headcount_leaf.is_empty() {
                    headcount_line.headcount_name = Some(headcount_leaf);
                }
            }
        }
    }
}
