use crate::depot::contract::{
    DepotStoredEntry, DepotStoredFact, DepotStoredMeasurement, DepotStoredPhase,
    DepotStoredPriority, DepotStoredSnapshot,
};
pub mod contract;
mod detail;
mod reading;

use self::contract::*;
use crate::wayfinder::{WayfinderEntrance, contract::WayfinderContract as _};
use crate::wharf::WharfEntrance;
use alloc::{sync::Arc, vec::Vec};
use cadroue_domain::{
    forge::{ForgeEntrance, contract::ForgeContract as _},
    headcount::{HeadcountEntrance as HeadcountDomain, contract::HeadcountContract as _},
    outfitter::{
        OutfitterEntrance,
        contract::{OutfitterContract as _, OutfitterMode},
    },
    supply::DomainSupply,
    waybill::contract::{WaybillItem, WaybillState},
};

#[derive(Clone)]
pub struct HeadcountEntrance {
    headcount_supply: Arc<DomainSupply>,
    wayfinder_entrance: WayfinderEntrance,
}
impl HeadcountEntrance {
    pub(crate) fn headcount_entrance_create(domain_supply: Arc<DomainSupply>) -> Self {
        let wayfinder_entrance =
            WayfinderEntrance::wayfinder_entrance_create(Arc::clone(&domain_supply));
        Self {
            headcount_supply: domain_supply,
            wayfinder_entrance,
        }
    }
}

impl HeadcountContract for HeadcountEntrance {
    fn headcount_reading_read(
        &self,
        depot_snapshot: DepotStoredSnapshot,
        headcount_crew: &[[u8; 16]],
        headcount_siblings: &[[u8; 16]],
        headcount_sharing: bool,
    ) -> Option<(HeadcountSnapshot, HeadcountReading)> {
        let headcount_snapshot = HeadcountSnapshot {
            headcount_entry_list: depot_snapshot
                .depot_list
                .into_iter()
                .map(|depot_entry| {
                    headcount_entry_build(depot_entry, headcount_crew, headcount_siblings)
                })
                .filter(|headcount_entry| {
                    headcount_sharing
                        || matches!(
                            headcount_entry.headcount_keeper,
                            HeadcountKeeper::HeadcountKeeperStation
                                | HeadcountKeeper::HeadcountKeeperAbsence
                        )
                })
                .collect(),
        };
        let headcount_items = headcount_list_read(&headcount_snapshot, None);
        let headcount_port = self.headcount_supply.nomenclator_path_port.as_ref();
        let headcount_cards =
            HeadcountDomain::headcount_items_read(&headcount_items, headcount_port);
        let mut headcount_list = Vec::with_capacity(headcount_snapshot.headcount_entry_list.len());
        for (headcount_entry, headcount_item) in headcount_snapshot
            .headcount_entry_list
            .iter()
            .zip(&headcount_items)
        {
            let headcount_source = self
                .wayfinder_entrance
                .wayfinder_leaf_read(&headcount_item.waybill_source);
            let headcount_output = self
                .wayfinder_entrance
                .wayfinder_leaf_read(&headcount_item.waybill_output_path);
            let headcount_length = HeadcountDomain::headcount_length_read(
                headcount_item,
                headcount_entry.headcount_merge_seconds,
            );
            headcount_list.push((
                headcount_entry,
                headcount_length,
                headcount_source,
                headcount_output,
            ));
        }
        let headcount_reading =
            reading::headcount_reading_build(&headcount_cards, &headcount_list)?;
        Some((headcount_snapshot, headcount_reading))
    }
    fn headcount_detail_read(
        &self,
        headcount_snapshot: &HeadcountSnapshot,
        headcount_target: HeadcountTarget,
        headcount_moment: HeadcountMoment,
    ) -> Option<HeadcountDetail> {
        match headcount_target {
            HeadcountTarget::HeadcountTargetLine(headcount_identity) => self
                .headcount_job_read(headcount_snapshot, headcount_identity, headcount_moment)
                .map(alloc::boxed::Box::new)
                .map(|headcount_job| {
                    HeadcountDetail::HeadcountDetailLine(headcount_identity, headcount_job)
                }),
            HeadcountTarget::HeadcountTargetBatch(headcount_batch) => self
                .headcount_sheet_read(headcount_snapshot, headcount_batch, headcount_moment)
                .map(HeadcountDetail::HeadcountDetailBatch),
        }
    }
}
impl HeadcountEntrance {
    fn headcount_job_read(
        &self,
        headcount_snapshot: &HeadcountSnapshot,
        headcount_identity: [u8; 16],
        headcount_moment: HeadcountMoment,
    ) -> Option<HeadcountJob> {
        let headcount_entry =
            reading::headcount_entry_find(headcount_snapshot, headcount_identity)?;
        let headcount_item =
            WharfEntrance::wharf_item_convert(headcount_entry.headcount_item.clone());
        let headcount_items = core::slice::from_ref(&headcount_item);
        let headcount_cards = HeadcountDomain::headcount_items_read(
            headcount_items,
            self.headcount_supply.nomenclator_path_port.as_ref(),
        );
        let headcount_card = headcount_cards.first()?;
        let headcount_meter = HeadcountDomain::headcount_item_read(
            &headcount_item,
            detail::headcount_time_convert(headcount_moment),
        );
        let headcount_source = self
            .wayfinder_entrance
            .wayfinder_extension_read(&headcount_item.waybill_source);
        let headcount_output = self
            .wayfinder_entrance
            .wayfinder_extension_read(&headcount_item.waybill_output_path);
        let headcount_encoding = &headcount_item.waybill_output;
        let headcount_video = OutfitterEntrance::outfitter_mode_read(
            &headcount_encoding
                .waybill_encoding_video
                .waybill_video_stream
                .waybill_stream_mode,
        );
        let headcount_audio = OutfitterEntrance::outfitter_mode_read(
            &headcount_encoding
                .waybill_encoding_audio
                .waybill_audio_stream
                .waybill_stream_mode,
        );
        let headcount_exit = headcount_entry
            .headcount_item
            .wharf_run_state
            .wharf_run_code
            .map(ForgeEntrance::forge_exit_read);
        Some(detail::headcount_job_build(
            headcount_entry,
            headcount_meter,
            headcount_source,
            headcount_output,
            headcount_card.headcount_summary.headcount_source_total,
            (
                headcount_video == OutfitterMode::OutfitterModeConversion,
                headcount_audio == OutfitterMode::OutfitterModeConversion,
            ),
            headcount_exit,
        ))
    }
    fn headcount_sheet_read(
        &self,
        headcount_snapshot: &HeadcountSnapshot,
        headcount_batch: [u8; 16],
        headcount_moment: HeadcountMoment,
    ) -> Option<HeadcountBatch> {
        let headcount_items: Vec<WaybillItem> =
            headcount_list_read(headcount_snapshot, Some(headcount_batch));
        let headcount_port = self.headcount_supply.nomenclator_path_port.as_ref();
        let headcount_cards =
            HeadcountDomain::headcount_items_read(&headcount_items, headcount_port);
        let headcount_card = headcount_cards.first()?;
        let headcount_meter = HeadcountDomain::headcount_batch_read(
            headcount_card,
            &headcount_items,
            detail::headcount_time_convert(headcount_moment),
        );
        let mut headcount_source = Vec::new();
        let mut headcount_output = Vec::new();
        for headcount_item in &headcount_items {
            for headcount_path in reading::headcount_source_read(headcount_item) {
                if !headcount_path.trim().is_empty() {
                    headcount_source.push((
                        self.wayfinder_entrance
                            .wayfinder_key_read(headcount_path.trim()),
                        headcount_path,
                    ));
                }
            }
            let headcount_path = &headcount_item.waybill_output_path;
            if headcount_item.waybill_run_state.waybill_state != WaybillState::WaybillPendingState
                && !headcount_path.trim().is_empty()
            {
                headcount_output.push((
                    self.wayfinder_entrance
                        .wayfinder_key_read(headcount_path.trim()),
                    headcount_path.as_str(),
                ));
            }
        }
        Some(reading::headcount_batch_build(
            headcount_card,
            headcount_meter,
            headcount_source,
            headcount_output,
        ))
    }
}

fn headcount_list_read(
    headcount_snapshot: &HeadcountSnapshot,
    headcount_batch: Option<[u8; 16]>,
) -> Vec<WaybillItem> {
    headcount_snapshot
        .headcount_entry_list
        .iter()
        .filter(|headcount_entry| {
            headcount_batch.is_none_or(|headcount_batch| {
                headcount_entry.headcount_item.wharf_batch == headcount_batch
            })
        })
        .map(|headcount_entry| {
            WharfEntrance::wharf_item_convert(headcount_entry.headcount_item.clone())
        })
        .collect()
}

fn headcount_entry_build(
    depot_entry: DepotStoredEntry,
    headcount_crew: &[[u8; 16]],
    headcount_siblings: &[[u8; 16]],
) -> HeadcountEntry {
    let headcount_metadata = depot_entry.depot_metadata;
    let headcount_runner =
        headcount_fact_read(depot_entry.depot_owner).map(|depot_owner| depot_owner.depot_runner);
    let headcount_keeper = match headcount_runner {
        Some(headcount_id) if headcount_crew.contains(&headcount_id) => {
            HeadcountKeeper::HeadcountKeeperStation
        }
        Some(headcount_id) if headcount_siblings.contains(&headcount_id) => {
            HeadcountKeeper::HeadcountKeeperSibling
        }
        Some(_) => HeadcountKeeper::HeadcountKeeperStranger,
        None => HeadcountKeeper::HeadcountKeeperAbsence,
    };
    let headcount_phase = match headcount_fact_read(headcount_metadata.depot_phase) {
        Some(DepotStoredPhase::DepotStartup) => HeadcountPhase::HeadcountPhaseStartup,
        Some(DepotStoredPhase::DepotEncoding) => HeadcountPhase::HeadcountPhaseEncoding,
        None => HeadcountPhase::HeadcountPhaseAbsence,
    };
    HeadcountEntry {
        headcount_item: depot_entry.depot_item,
        headcount_tab: headcount_fact_read(headcount_metadata.depot_title).unwrap_or_default(),
        headcount_source_tab: headcount_fact_read(headcount_metadata.depot_tab)
            .unwrap_or([0u8; 16]),
        headcount_runner,
        headcount_keeper,
        headcount_urgency: matches!(
            headcount_metadata.depot_priority,
            DepotStoredFact::DepotValue(DepotStoredPriority::DepotHighPriority)
        ),
        headcount_attempt_number: headcount_fact_read(headcount_metadata.depot_attempt)
            .map_or(0, |headcount_count| {
                i32::try_from(headcount_count).unwrap_or(i32::MAX)
            }),
        headcount_phase,
        headcount_merge_seconds: headcount_fact_read(headcount_metadata.depot_merge_seconds)
            .unwrap_or(0.0),
        headcount_source_fact: headcount_measurement_convert(headcount_metadata.depot_source_fact),
        headcount_output_fact: headcount_measurement_convert(headcount_metadata.depot_output_fact),
    }
}

fn headcount_fact_read<Value>(depot_fact: DepotStoredFact<Value>) -> Option<Value> {
    match depot_fact {
        DepotStoredFact::DepotValue(depot_value) => Some(depot_value),
        DepotStoredFact::DepotUnknownState | DepotStoredFact::DepotAbsence => None,
    }
}

fn headcount_measurement_convert(
    depot_fact: DepotStoredFact<DepotStoredMeasurement>,
) -> HeadcountMeasurement {
    match headcount_fact_read(depot_fact) {
        Some(depot_measurement) => HeadcountMeasurement {
            headcount_measurement_flag: !depot_measurement.depot_completion,
            headcount_keyframe: headcount_fact_read(depot_measurement.depot_keyframe),
            headcount_loudness: headcount_fact_read(depot_measurement.depot_loudness),
        },
        None => HeadcountMeasurement::default(),
    }
}
