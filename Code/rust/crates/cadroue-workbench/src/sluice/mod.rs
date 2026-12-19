pub mod contract;

use alloc::{string::String, vec, vec::Vec};

use cadroue_application::wayfinder::contract::WayfinderContract;

use crate::imprimatur::{ImprimaturEntrance as ImprimaturWork, contract::ImprimaturContract};
use crate::lading::{
    LadingEntrance as LadingWork,
    contract::{LadingContract, LadingRelayLevel},
};
use crate::quire::{
    QuireEntrance as QuireWork,
    contract::{QuireContract, QuireKind, QuireTitle},
};
use crate::sluice::contract::{
    SluiceContract, SluiceIntake, SluiceRack, SluiceRelayArrival, SluiceRelaySummary,
    SluiceRelayTrace, SluiceTraceEvent,
};
use crate::sortie::{
    SortieEntrance as SortieWork,
    contract::{SortieContract, SortieTarget},
};
use crate::weir::{
    WeirEntrance as WeirWork,
    contract::{WeirContent, WeirContract, WeirDisposition, WeirRouteDecision, WeirRule, WeirTab},
};

pub struct SluiceEntrance;

impl SluiceContract for SluiceEntrance {
    fn sluice_arrival_run(
        &self,
        sluice_rack: &mut SluiceRack<'_>,
        sluice_arrival: &SluiceRelayArrival,
        sluice_intake: &SluiceIntake,
    ) -> SluiceRelaySummary {
        self.sluice_channel_run(
            sluice_rack,
            sluice_arrival.sluice_arrival_tab,
            &[(
                sluice_arrival.sluice_arrival_path.as_str(),
                sluice_arrival.sluice_arrival_batch,
            )],
            sluice_intake,
        )
    }

    fn sluice_channel_run(
        &self,
        sluice_rack: &mut SluiceRack<'_>,
        sluice_source: [u8; 16],
        sluice_items: &[(&str, [u8; 16])],
        sluice_intake: &SluiceIntake,
    ) -> SluiceRelaySummary {
        if sluice_items.is_empty() {
            return SluiceRelaySummary::default();
        }
        let quire_titles = QuireContract::quire_titles_read(&QuireWork, sluice_rack.sluice_quire);
        let sluice_rules =
            WeirContract::weir_rule_read(&WeirWork, sluice_rack.sluice_weir, sluice_source);
        let sluice_tabs = sluice_tabs_build(sluice_rack, &quire_titles);
        let sluice_targets: Vec<[u8; 16]> = quire_titles
            .iter()
            .filter(|quire_title| quire_title.quire_tab.quire_kind != QuireKind::QuireKindBatch)
            .map(|quire_title| quire_title.quire_tab.quire_identity)
            .collect();
        let mut sluice_summary = SluiceRelaySummary {
            sluice_summary_total: sluice_items.len(),
            ..SluiceRelaySummary::default()
        };
        let mut sluice_sources = Vec::new();
        for &(sluice_path, sluice_batch) in sluice_items {
            let sluice_decision = WeirContract::weir_route_resolve(
                &WeirWork,
                sluice_rack.sluice_weir,
                sluice_source,
                &sluice_rules,
                &sluice_tabs,
                &sluice_targets,
                sluice_path,
            );
            let sluice_leaf = String::from(WayfinderContract::wayfinder_leaf_read(
                sluice_rack.wayfinder_entrance,
                sluice_path,
            ));
            if let Some((sluice_target, sluice_leaf)) =
                sluice_decision_apply(sluice_decision, sluice_leaf, &mut sluice_summary)
                && LadingContract::lading_delivery_apply(
                    &LadingWork,
                    sluice_rack.sluice_lading,
                    sluice_target,
                    sluice_path,
                    sluice_batch,
                )
                .is_ok()
            {
                sluice_summary.sluice_summary_count += 1;
                sluice_trace_record(
                    &mut sluice_summary.sluice_summary_trace,
                    LadingRelayLevel::LadingRelayInfo,
                    SluiceTraceEvent::SluiceTraceDelivery {
                        sluice_event_name: sluice_leaf,
                        sluice_event_tab: sluice_target,
                    },
                );
                let sluice_kind = QuireContract::quire_kind_read(
                    &QuireWork,
                    sluice_rack.sluice_quire,
                    sluice_target,
                );
                let sluice_automation = SortieContract::sortie_view_read(
                    &SortieWork,
                    sluice_rack.sluice_sortie,
                    sluice_target,
                )
                .is_ok_and(|sortie_view| sortie_view.sortie_view_automation);
                if sluice_automation && sluice_kind != Some(QuireKind::QuireKindMerger) {
                    ImprimaturContract::imprimatur_pending_add(
                        &ImprimaturWork,
                        sluice_rack.sluice_imprimatur,
                        sluice_batch,
                    );
                    sluice_summary
                        .sluice_summary_arrival
                        .push(SluiceRelayArrival {
                            sluice_arrival_tab: sluice_target,
                            sluice_arrival_batch: sluice_batch,
                            sluice_arrival_path: String::from(sluice_path),
                        });
                }
                if sluice_intake.sluice_intake_emptying {
                    sluice_sources.push(String::from(sluice_path));
                }
            }
        }
        if !sluice_sources.is_empty() {
            let sluice_count = LadingContract::lading_source_remove(
                &LadingWork,
                sluice_rack.sluice_lading,
                sluice_source,
                &sluice_sources,
            );
            if sluice_count > 0 {
                sluice_trace_record(
                    &mut sluice_summary.sluice_summary_trace,
                    LadingRelayLevel::LadingRelayInfo,
                    SluiceTraceEvent::SluiceTraceRemoval {
                        sluice_event_count: sluice_count,
                        sluice_event_tab: sluice_source,
                    },
                );
            }
        }
        if sluice_summary.sluice_summary_remainder > 0 {
            sluice_trace_record(
                &mut sluice_summary.sluice_summary_trace,
                LadingRelayLevel::LadingRelayInfo,
                SluiceTraceEvent::SluiceTraceRemainder {
                    sluice_event_count: sluice_summary.sluice_summary_remainder,
                },
            );
        }
        sluice_summary
    }
}

fn sluice_decision_apply(
    sluice_decision: WeirRouteDecision,
    sluice_leaf: String,
    sluice_summary: &mut SluiceRelaySummary,
) -> Option<([u8; 16], String)> {
    sluice_summary.sluice_summary_fault = sluice_summary
        .sluice_summary_fault
        .max(sluice_decision.weir_decision_fault.len());
    for sluice_fault in sluice_decision.weir_decision_fault {
        sluice_trace_record(
            &mut sluice_summary.sluice_summary_trace,
            LadingRelayLevel::LadingRelayCaution,
            SluiceTraceEvent::SluiceTraceFault {
                sluice_event_pattern: sluice_fault.weir_fault_pattern,
                sluice_event_message: sluice_fault.weir_fault_message,
            },
        );
    }
    match sluice_decision.weir_decision_disposition {
        WeirDisposition::WeirDispositionTarget(sluice_target) => Some((sluice_target, sluice_leaf)),
        WeirDisposition::WeirDispositionAbsence => {
            sluice_summary.sluice_summary_remainder += 1;
            None
        }
        WeirDisposition::WeirDispositionCycle => {
            sluice_summary.sluice_summary_cycle += 1;
            sluice_trace_record(
                &mut sluice_summary.sluice_summary_trace,
                LadingRelayLevel::LadingRelayCaution,
                SluiceTraceEvent::SluiceTraceCycle {
                    sluice_event_name: sluice_leaf,
                },
            );
            None
        }
    }
}

fn sluice_trace_record(
    sluice_traces: &mut Vec<SluiceRelayTrace>,
    sluice_trace_level: LadingRelayLevel,
    sluice_trace_event: SluiceTraceEvent,
) {
    sluice_traces.push(SluiceRelayTrace {
        sluice_trace_level,
        sluice_trace_event,
    });
}

fn sluice_tabs_build(sluice_rack: &SluiceRack<'_>, sluice_titles: &[QuireTitle]) -> Vec<WeirTab> {
    sluice_titles
        .iter()
        .filter(|quire_title| quire_title.quire_tab.quire_kind != QuireKind::QuireKindBatch)
        .filter_map(|quire_title| {
            let sluice_key = quire_title.quire_tab.quire_identity;
            let sortie_view = SortieContract::sortie_view_read(
                &SortieWork,
                sluice_rack.sluice_sortie,
                sluice_key,
            )
            .ok()?;
            let sluice_rule = if quire_title.quire_tab.quire_kind == QuireKind::QuireKindChannel {
                WeirContract::weir_rule_read(&WeirWork, sluice_rack.sluice_weir, sluice_key)
            } else {
                match sortie_view.sortie_view_target {
                    SortieTarget::SortieTargetTab(sluice_target) => vec![WeirRule {
                        weir_rule_id: [0; 16],
                        weir_rule_target: Some(sluice_target),
                        weir_rule_content: WeirContent::WeirContentRemainder,
                    }],
                    _ => Vec::new(),
                }
            };
            Some(WeirTab {
                weir_tab_key: sluice_key,
                weir_tab_automation: sortie_view.sortie_view_automation,
                weir_tab_rule: sluice_rule,
            })
        })
        .collect()
}
