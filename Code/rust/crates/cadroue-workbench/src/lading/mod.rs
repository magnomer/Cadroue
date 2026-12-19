pub mod contract;
mod relay;
mod session;

use alloc::collections::{BTreeMap, BTreeSet};
use alloc::{boxed::Box, string::String, sync::Arc, vec::Vec};
use core::sync::atomic::{AtomicU64, Ordering};

use cadroue_application::depot::{
    DepotEntrance,
    contract::{DepotContract, DepotSealTable},
};
use cadroue_application::lading::{
    LadingEntrance as LadingFolder, contract::LadingContract as LadingApplication,
};
use cadroue_application::mintage::{MintageEntrance, contract::MintageContract};
use cadroue_application::picket::contract::PicketContract;
use cadroue_application::wayfinder::{WayfinderEntrance, contract::WayfinderContract};

use crate::lading::contract::*;

pub struct LadingRack {
    wayfinder_entrance: WayfinderEntrance,
    lading_folder: LadingFolder,
    lading_depot: DepotEntrance,
    mintage_entrance: MintageEntrance,
    lading_table: BTreeMap<[u8; 16], session::LadingSession>,
    lading_acceptance: Arc<AtomicU64>,
    lading_attachment: Option<Box<dyn Send>>,
    pub lading_relay_state: LadingRelayState,
}

pub struct LadingEntrance;

impl LadingContract for LadingEntrance {
    fn lading_create(
        &self,
        wayfinder_entrance: WayfinderEntrance,
        lading_folder: LadingFolder,
        lading_depot: DepotEntrance,
        mintage_entrance: MintageEntrance,
    ) -> LadingRack {
        LadingRack {
            wayfinder_entrance,
            lading_folder,
            lading_depot,
            mintage_entrance,
            lading_table: BTreeMap::new(),
            lading_acceptance: Arc::new(AtomicU64::new(0)),
            lading_attachment: None,
            lading_relay_state: LadingRelayState::default(),
        }
    }
    fn lading_attachment_start(
        &self,
        lading_rack: &mut LadingRack,
        lading_watcher: LadingWatcher,
        lading_notice: LadingNoticePort,
    ) -> bool {
        const LADING_INTERVAL: u64 = 250;
        let lading_acceptance = Arc::clone(&lading_rack.lading_acceptance);
        let lading_revision = PicketContract::picket_revision_read(&lading_watcher.lading_picket);
        lading_acceptance.store(lading_revision, Ordering::Release);
        let lading_observer = lading_watcher.lading_picket.clone();
        lading_rack.lading_attachment = PicketContract::picket_start(
            &lading_watcher.lading_picket,
            LADING_INTERVAL,
            Box::new(move || {
                let lading_revision = PicketContract::picket_revision_read(&lading_observer);
                if lading_revision != lading_acceptance.swap(lading_revision, Ordering::AcqRel) {
                    lading_notice(lading_revision);
                }
            }),
        );
        lading_rack.lading_attachment.is_some()
    }
    fn lading_origin_read(
        &self,
        lading_rack: &LadingRack,
    ) -> BTreeMap<[u8; 16], BTreeMap<String, [u8; 16]>> {
        lading_rack
            .lading_table
            .iter()
            .map(|(&lading_tab, lading_session)| {
                (lading_tab, session::lading_origin_read(lading_session))
            })
            .collect()
    }
    fn lading_tab_add(&self, lading_rack: &mut LadingRack, lading_tab: [u8; 16]) {
        lading_rack
            .lading_table
            .insert(lading_tab, session::LadingSession::default());
    }
    fn lading_tab_remove(&self, lading_rack: &mut LadingRack, lading_tab: [u8; 16]) {
        lading_rack.lading_table.remove(&lading_tab);
    }
    fn lading_read(
        &self,
        lading_rack: &LadingRack,
        lading_tab: [u8; 16],
    ) -> Result<Option<LadingReading>, LadingRefusal> {
        Ok(session::lading_rack_read(
            lading_rack,
            lading_tab,
            &lading_seals_load(&lading_rack.lading_depot)?,
        ))
    }
    fn lading_pending_clear(&self, lading_rack: &mut LadingRack, lading_tab: [u8; 16]) {
        session::lading_pending_clear(lading_rack, lading_tab);
    }
    fn lading_selection_read(
        &self,
        lading_rack: &LadingRack,
        lading_tab: [u8; 16],
    ) -> LadingSelection {
        session::lading_selection_read(lading_rack, lading_tab)
    }
    fn lading_selection_save(
        &self,
        lading_rack: &mut LadingRack,
        lading_tab: [u8; 16],
        lading_selection: LadingSelection,
    ) {
        let lading_preview_key = lading_selection
            .lading_preview
            .as_deref()
            .map(|lading_path| {
                WayfinderContract::wayfinder_key_read(&lading_rack.wayfinder_entrance, lading_path)
            });
        session::lading_selection_save(
            lading_rack,
            lading_tab,
            lading_selection,
            lading_preview_key,
        );
    }
    fn lading_dispatch_read<'rack>(
        &self,
        lading_rack: &'rack LadingRack,
        lading_tab: [u8; 16],
    ) -> (LadingSnapshot, Option<&'rack str>) {
        session::lading_dispatch_read(lading_rack, lading_tab)
    }
    fn lading_add(
        &self,
        lading_rack: &mut LadingRack,
        lading_tab: [u8; 16],
        lading_paths: &[String],
    ) -> Result<Option<(LadingReading, bool)>, LadingRefusal> {
        Ok(session::lading_rack_insert(
            lading_rack,
            lading_tab,
            lading_candidates_resolve(lading_paths, lading_rack),
            MintageContract::mintage_id_create(&lading_rack.mintage_entrance)
                .map_err(|_| LadingRefusal::LadingRefusalUnavailability)?,
            &lading_seals_load(&lading_rack.lading_depot)?,
        ))
    }
    fn lading_remove(
        &self,
        lading_rack: &mut LadingRack,
        lading_tab: [u8; 16],
        lading_numbers: &[u64],
    ) -> Result<Option<LadingReading>, LadingRefusal> {
        lading_removal_run(lading_rack, lading_tab, Some(lading_numbers))
    }
    fn lading_clear(
        &self,
        lading_rack: &mut LadingRack,
        lading_tab: [u8; 16],
    ) -> Result<Option<LadingReading>, LadingRefusal> {
        lading_removal_run(lading_rack, lading_tab, None)
    }
    fn lading_drop_check(
        &self,
        lading_rack: &LadingRack,
        lading_tab: [u8; 16],
        lading_paths: &[String],
    ) -> bool {
        lading_rack.lading_table.contains_key(&lading_tab)
            && lading_candidates_read(
                lading_paths,
                &lading_rack.lading_folder,
                &lading_rack.lading_depot,
            )
            .next()
            .is_some()
    }
    fn lading_relay_run(
        &self,
        lading_rack: &mut LadingRack,
        lading_relay: &LadingRelayComposition,
    ) -> LadingRelaySummary {
        if lading_relay.lading_relay_output.is_empty()
            && lading_relay.lading_relay_source.is_empty()
            && lading_relay.lading_relay_item.is_empty()
        {
            return LadingRelaySummary::default();
        }
        let lading_seals = (!lading_relay.lading_relay_output.is_empty())
            .then(|| lading_seals_load(&lading_rack.lading_depot).ok())
            .flatten();
        let lading_replacement = (!lading_relay.lading_relay_item.is_empty())
            .then(|| MintageContract::mintage_id_create(&lading_rack.mintage_entrance).ok())
            .flatten();
        let lading_outputs = lading_relay
            .lading_relay_output
            .iter()
            .map(
                |(lading_work, lading_batch, lading_target, lading_output)| {
                    relay::LadingRelayWork {
                        lading_work_id: *lading_work,
                        lading_work_batch: *lading_batch,
                        lading_work_target: *lading_target,
                        lading_work_path: lading_output.clone(),
                        lading_work_key: WayfinderContract::wayfinder_key_read(
                            &lading_rack.wayfinder_entrance,
                            lading_output,
                        ),
                        lading_work_leaf: String::from(WayfinderContract::wayfinder_leaf_read(
                            &lading_rack.wayfinder_entrance,
                            lading_output.trim(),
                        )),
                        lading_work_flag: DepotContract::depot_file_exist(
                            &lading_rack.lading_depot,
                            lading_output,
                        ),
                    }
                },
            )
            .collect();
        relay::lading_relay_apply(
            lading_rack,
            &lading_relay.lading_relay_title,
            lading_seals.as_ref(),
            lading_replacement,
            lading_outputs,
            lading_rows_read(&lading_relay.lading_relay_item, lading_rack),
            lading_rows_read(&lading_relay.lading_relay_source, lading_rack),
        )
    }
    fn lading_delivery_apply(
        &self,
        lading_rack: &mut LadingRack,
        lading_tab: [u8; 16],
        lading_path: &str,
        lading_batch: [u8; 16],
    ) -> Result<bool, LadingRelayRefusal> {
        let Some(lading_seals) =
            DepotContract::depot_file_exist(&lading_rack.lading_depot, lading_path)
                .then(|| lading_seals_load(&lading_rack.lading_depot).ok())
                .flatten()
        else {
            return Err(LadingRelayRefusal::LadingRelayRejection);
        };
        let lading_key =
            WayfinderContract::wayfinder_key_read(&lading_rack.wayfinder_entrance, lading_path);
        session::lading_delivery_apply(
            lading_rack,
            lading_tab,
            &lading_seals,
            String::from(lading_path),
            lading_key,
            lading_batch,
        )
    }
    fn lading_source_remove(
        &self,
        lading_rack: &mut LadingRack,
        lading_tab: [u8; 16],
        lading_paths: &[String],
    ) -> usize {
        let lading_keys = lading_keys_read(lading_paths, &lading_rack.wayfinder_entrance);
        session::lading_source_remove(lading_rack, lading_tab, &lading_keys)
    }
    fn lading_cohort_read(&self, lading_rack: &LadingRack) -> Vec<([u8; 16], [u8; 16])> {
        session::lading_cohort_read(lading_rack)
    }
    fn lading_path_check(&self, lading_rack: &LadingRack, lading_path: &str) -> bool {
        DepotContract::depot_file_exist(&lading_rack.lading_depot, lading_path)
    }
}

fn lading_removal_run(
    lading_rack: &mut LadingRack,
    lading_tab: [u8; 16],
    lading_numbers: Option<&[u64]>,
) -> Result<Option<LadingReading>, LadingRefusal> {
    let lading_seals = lading_seals_load(&lading_rack.lading_depot)?;
    Ok(lading_rack
        .lading_table
        .get_mut(&lading_tab)
        .map(|lading_session| {
            session::lading_removal_apply(lading_session, lading_tab, lading_numbers, &lading_seals)
        }))
}

fn lading_seals_load(lading_depot: &DepotEntrance) -> Result<DepotSealTable, LadingRefusal> {
    DepotContract::depot_seals_read(lading_depot)
        .map_err(|_| LadingRefusal::LadingRefusalUnavailability)
}

fn lading_rows_read<Key: Copy, Value: Copy>(
    lading_rows: &[(Key, Vec<String>, Value)],
    lading_rack: &LadingRack,
) -> Vec<(Key, BTreeSet<String>, Value)> {
    lading_rows
        .iter()
        .map(|(lading_id, lading_paths, lading_value)| {
            (
                *lading_id,
                lading_keys_read(lading_paths, &lading_rack.wayfinder_entrance),
                *lading_value,
            )
        })
        .collect()
}

fn lading_candidates_read<'input>(
    lading_paths: &[String],
    lading_folder: &LadingFolder,
    lading_depot: &'input DepotEntrance,
) -> impl Iterator<Item = String> + 'input {
    LadingApplication::lading_folder_read(lading_folder, lading_paths)
        .into_iter()
        .filter(|lading_path| DepotContract::depot_file_exist(lading_depot, lading_path))
}

fn lading_candidates_resolve(
    lading_paths: &[String],
    lading_rack: &LadingRack,
) -> Vec<(String, String)> {
    lading_candidates_read(
        lading_paths,
        &lading_rack.lading_folder,
        &lading_rack.lading_depot,
    )
    .map(|lading_path| {
        let lading_key =
            WayfinderContract::wayfinder_key_read(&lading_rack.wayfinder_entrance, &lading_path);
        (lading_path, lading_key)
    })
    .collect()
}

fn lading_keys_read(
    lading_paths: &[String],
    wayfinder_entrance: &WayfinderEntrance,
) -> BTreeSet<String> {
    lading_paths
        .iter()
        .map(|lading_path| WayfinderContract::wayfinder_key_read(wayfinder_entrance, lading_path))
        .collect()
}
