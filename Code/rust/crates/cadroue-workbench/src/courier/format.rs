use alloc::{string::String, vec::Vec};

use crate::convoy::contract::ConvoyRack;
use crate::courier::contract::{
    CourierRack, CourierRelaySummary, CourierRelayTrace, CourierTraceEvent,
};
use crate::lading::contract::{LadingRelayLevel, LadingRelayRefusal, LadingRelayState};
use crate::quire::contract::QuireTitle;

pub(super) fn courier_combination_build<'courier>(
    courier_rack: &'courier CourierRack<'_>,
) -> ConvoyRack<'courier> {
    ConvoyRack {
        convoy_quire: courier_rack.courier_quire,
        convoy_lading: courier_rack.courier_lading,
        convoy_covey: courier_rack.courier_covey,
        convoy_sortie: courier_rack.courier_sortie,
        convoy_formulary: courier_rack.courier_formulary,
    }
}

pub(super) fn courier_title_find(quire_titles: &[QuireTitle], courier_tab: [u8; 16]) -> String {
    quire_titles
        .iter()
        .find(|quire_title| quire_title.quire_tab.quire_identity == courier_tab)
        .and_then(|quire_title| quire_title.quire_tab.quire_name.clone())
        .unwrap_or_default()
}

pub(super) fn courier_trace_build(courier_event: CourierTraceEvent) -> CourierRelayTrace {
    let courier_trace_level = match courier_event {
        CourierTraceEvent::CourierTraceAddition { .. }
        | CourierTraceEvent::CourierTraceTakeover { .. }
        | CourierTraceEvent::CourierTraceRespite { .. } => LadingRelayLevel::LadingRelayInfo,
        _ => LadingRelayLevel::LadingRelayCaution,
    };
    CourierRelayTrace {
        courier_trace_level,
        courier_trace_event: courier_event,
    }
}

pub(super) fn courier_trace_add(
    courier_summary: &mut CourierRelaySummary,
    courier_event: CourierTraceEvent,
) {
    courier_summary
        .courier_summary_trace
        .push(courier_trace_build(courier_event));
}

pub(super) fn courier_delivery_record(
    lading_state: &mut LadingRelayState,
    courier_work: [u8; 16],
    courier_target: [u8; 16],
    courier_name: &str,
    courier_result: Result<bool, LadingRelayRefusal>,
    courier_traces: &mut Vec<CourierRelayTrace>,
) -> bool {
    let (courier_refusal, courier_event) = match courier_result {
        Ok(courier_addition) => {
            lading_state.lading_relay_notice.remove(&courier_work);
            let courier_event = if courier_addition {
                CourierTraceEvent::CourierTraceAddition {
                    courier_event_name: String::from(courier_name),
                    courier_event_tab: courier_target,
                }
            } else {
                CourierTraceEvent::CourierTraceTakeover {
                    courier_event_name: String::from(courier_name),
                    courier_event_tab: courier_target,
                }
            };
            courier_traces.push(courier_trace_build(courier_event));
            return true;
        }
        Err(LadingRelayRefusal::LadingRelayConflict) => (
            LadingRelayRefusal::LadingRelayConflict,
            CourierTraceEvent::CourierTraceConflict {
                courier_event_name: String::from(courier_name),
                courier_event_tab: courier_target,
            },
        ),
        Err(LadingRelayRefusal::LadingRelayRejection) => (
            LadingRelayRefusal::LadingRelayRejection,
            CourierTraceEvent::CourierTraceRejection {
                courier_event_name: String::from(courier_name),
            },
        ),
        Err(LadingRelayRefusal::LadingRelayAbsence | LadingRelayRefusal::LadingRelayOmission) => (
            LadingRelayRefusal::LadingRelayAbsence,
            CourierTraceEvent::CourierTraceAbsence {
                courier_event_name: String::from(courier_name),
            },
        ),
    };
    if lading_state.lading_relay_notice.get(&courier_work) != Some(&courier_refusal) {
        lading_state
            .lading_relay_notice
            .insert(courier_work, courier_refusal);
        courier_traces.push(courier_trace_build(courier_event));
    }
    false
}
