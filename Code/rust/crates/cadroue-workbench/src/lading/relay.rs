use alloc::{
    collections::{BTreeMap, BTreeSet},
    string::String,
    vec::Vec,
};

use cadroue_application::depot::contract::DepotSealTable;

use crate::lading::contract::{
    LadingRack, LadingRelayEvent, LadingRelayLevel, LadingRelayRefusal, LadingRelaySummary,
    LadingRelayTrace,
};
use crate::lading::session;

pub(super) struct LadingRelayWork {
    pub(super) lading_work_id: [u8; 16],
    pub(super) lading_work_batch: [u8; 16],
    pub(super) lading_work_target: [u8; 16],
    pub(super) lading_work_path: String,
    pub(super) lading_work_key: String,
    pub(super) lading_work_leaf: String,
    pub(super) lading_work_flag: bool,
}

pub(super) fn lading_relay_apply(
    lading_rack: &mut LadingRack,
    lading_titles: &BTreeMap<[u8; 16], String>,
    lading_seals: Option<&DepotSealTable>,
    lading_replacement: Option<[u8; 16]>,
    lading_outputs: Vec<LadingRelayWork>,
    lading_items: Vec<([u8; 16], BTreeSet<String>, [u8; 16])>,
    lading_sources: Vec<([u8; 16], BTreeSet<String>, bool)>,
) -> LadingRelaySummary {
    let mut lading_summary = LadingRelaySummary::default();
    for lading_item in lading_outputs {
        let lading_result = match (lading_item.lading_work_flag, lading_seals) {
            (true, Some(lading_seal_table)) => session::lading_delivery_apply(
                lading_rack,
                lading_item.lading_work_target,
                lading_seal_table,
                lading_item.lading_work_path,
                lading_item.lading_work_key,
                lading_item.lading_work_batch,
            ),
            _ => Err(LadingRelayRefusal::LadingRelayRejection),
        };
        let lading_title = lading_titles
            .get(&lading_item.lading_work_target)
            .cloned()
            .unwrap_or_default();
        lading_delivery_record(
            lading_rack,
            lading_item.lading_work_id,
            lading_item.lading_work_leaf,
            lading_title,
            lading_result,
            &mut lading_summary,
        );
    }
    if !lading_items.is_empty() {
        let mut lading_discharge_map = BTreeMap::new();
        for (lading_tab, lading_keys, lading_batch) in lading_items {
            lading_discharge_map
                .entry(lading_tab)
                .or_insert_with(BTreeMap::new)
                .extend(
                    lading_keys
                        .into_iter()
                        .map(|lading_key| (lading_key, lading_batch)),
                );
        }
        let lading_discharge =
            session::lading_seal_release(lading_rack, &lading_discharge_map, lading_replacement);
        lading_count_record(
            &mut lading_summary,
            lading_discharge,
            Some(LadingRelayEvent::LadingRelayDischarge {
                lading_event_count: lading_discharge,
            }),
        );
    }
    for (lading_origin, lading_keys, lading_notice) in lading_sources {
        let lading_removal =
            session::lading_source_remove(lading_rack, lading_origin, &lading_keys);
        let lading_event = lading_notice.then(|| LadingRelayEvent::LadingRelaySource {
            lading_event_count: lading_removal,
            lading_event_title: lading_titles
                .get(&lading_origin)
                .cloned()
                .unwrap_or_default(),
        });
        lading_count_record(&mut lading_summary, lading_removal, lading_event);
    }
    lading_summary
}

fn lading_delivery_record(
    lading_rack: &mut LadingRack,
    lading_work: [u8; 16],
    lading_leaf: String,
    lading_title: String,
    lading_result: Result<bool, LadingRelayRefusal>,
    lading_summary: &mut LadingRelaySummary,
) {
    let lading_state = &mut lading_rack.lading_relay_state;
    let (lading_refusal, lading_event) = match lading_result {
        Ok(lading_addition) => {
            lading_state.lading_relay_notice.remove(&lading_work);
            lading_state.lading_relay_receipt.insert(lading_work);
            lading_summary.lading_summary_count += 1;
            let lading_event = if lading_addition {
                LadingRelayEvent::LadingRelayAddition {
                    lading_event_name: lading_leaf,
                    lading_event_title: lading_title,
                }
            } else {
                LadingRelayEvent::LadingRelayTakeover {
                    lading_event_name: lading_leaf,
                    lading_event_title: lading_title,
                }
            };
            lading_summary.lading_summary_trace.push(LadingRelayTrace {
                lading_trace_level: LadingRelayLevel::LadingRelayInfo,
                lading_trace_event: lading_event,
            });
            return;
        }
        Err(LadingRelayRefusal::LadingRelayConflict) => (
            LadingRelayRefusal::LadingRelayConflict,
            LadingRelayEvent::LadingRelayConflict {
                lading_event_name: lading_leaf,
                lading_event_title: lading_title,
            },
        ),
        Err(LadingRelayRefusal::LadingRelayRejection) => (
            LadingRelayRefusal::LadingRelayRejection,
            LadingRelayEvent::LadingRelayRejection {
                lading_event_name: lading_leaf,
            },
        ),
        Err(LadingRelayRefusal::LadingRelayAbsence | LadingRelayRefusal::LadingRelayOmission) => (
            LadingRelayRefusal::LadingRelayAbsence,
            LadingRelayEvent::LadingRelayAbsence {
                lading_event_name: lading_leaf,
            },
        ),
    };
    if lading_state.lading_relay_notice.get(&lading_work) == Some(&lading_refusal) {
        return;
    }
    lading_state
        .lading_relay_notice
        .insert(lading_work, lading_refusal);
    lading_summary.lading_summary_trace.push(LadingRelayTrace {
        lading_trace_level: LadingRelayLevel::LadingRelayCaution,
        lading_trace_event: lading_event,
    });
}

fn lading_count_record(
    lading_summary: &mut LadingRelaySummary,
    lading_count: usize,
    lading_event: Option<LadingRelayEvent>,
) {
    if lading_count == 0 {
        return;
    }
    lading_summary.lading_summary_count += lading_count;
    if let Some(lading_trace_event) = lading_event {
        lading_summary.lading_summary_trace.push(LadingRelayTrace {
            lading_trace_level: LadingRelayLevel::LadingRelayInfo,
            lading_trace_event,
        });
    }
}
