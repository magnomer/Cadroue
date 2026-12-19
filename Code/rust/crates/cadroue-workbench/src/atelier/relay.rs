macro_rules! atelier_relay_run {
    (@attach $atelier_work:expr, $atelier_gate:expr) => {{
        if let Some(lading_wake) = $atelier_work.atelier_rack.atelier_wake.clone()
            && !Lading::lading_attachment_start(&Lading, &mut $atelier_work.lading_rack,
                LadingWatcher { lading_picket:
                    $atelier_work.atelier_supply.picket_entrance.clone() },
                alloc::boxed::Box::new(move |lading_revision|
                    lading_wake(AtelierWake::LadingWake(lading_revision)))) {
            hold::atelier_gate_publish($atelier_gate, &[
                AtelierNotice::AtelierNoticeAdvisory("Automatic intake unavailable.".into())]);
        }
    }};
    (@external $atelier_work:expr, $atelier_notices:expr, $atelier_revision:expr) => {{
        let weir_tabs = Quire.quire_channels_read(&$atelier_work.atelier_quire);
        atelier_relay_run!(@relay $atelier_work, $atelier_notices, $atelier_revision,
            weir_tabs, false);
    }};
    (@finish $atelier_work:expr, $atelier_notices:expr) => {{
        let lading_revision = PicketContract::picket_revision_read(
            &$atelier_work.atelier_supply.picket_entrance);
        atelier_relay_run!(@external $atelier_work, $atelier_notices, lading_revision);
    }};
    (@relay $atelier_work:expr, $atelier_notices:expr, $atelier_revision:expr,
        $weir_tabs:expr, $atelier_flag:expr) => {{
        atelier_relay_run!(@pass $atelier_work, $atelier_notices, $atelier_revision,
            $weir_tabs, $atelier_flag, Vec::new());
    }};
    (@pass $atelier_work:expr, $atelier_notices:expr, $atelier_revision:expr,
        $weir_tabs:expr, $atelier_flag:expr, $atelier_arrivals:expr) => {{
        use crate::courier::contract::{CourierRelayComposition, CourierRelaySummary};
        use crate::purser::contract::PurserRack;
        use cadroue_application::sentinel::contract::SentinelContract;
        let purser_supply = &$atelier_work.atelier_supply;
        let purser_identity =
            SentinelContract::sentinel_instance_read(&purser_supply.sentinel_entrance);
        let purser_relay = CourierRelayComposition {
            courier_relay_host: SentinelContract::sentinel_current_read(
                &purser_supply.sentinel_entrance,
            ),
            courier_relay_stamp: purser_identity
                .and_then(|purser_identity| i64::try_from(purser_identity.sentinel_creation).ok())
                .unwrap_or_default(),
            courier_relay_emptying: Preference
                .preference_relay_read(&$atelier_work.atelier_preference),
            courier_relay_path: &purser_supply.wayfinder_entrance,
        };
        let mut purser_rack = PurserRack {
            purser_supply,
            purser_quire: &$atelier_work.atelier_quire,
            purser_lading: &mut $atelier_work.lading_rack,
            purser_weir: &$atelier_work.weir_session,
            purser_sortie: &$atelier_work.atelier_rack.atelier_sortie,
            purser_covey: &mut $atelier_work.covey_session,
            purser_itinerary: &$atelier_work.atelier_rack.atelier_itinerary,
            purser_imprimatur: &mut $atelier_work.atelier_imprimatur,
            purser_foreman: &mut $atelier_work.atelier_foreman,
            purser_formulary: Some(&$atelier_work.atelier_rack.formulary_hold.formulary_session),
        };
        let purser_result = if $atelier_flag {
            let mut purser_summary = CourierRelaySummary {
                courier_summary_arrival: $atelier_arrivals,
                ..Default::default()
            };
            Purser
                .purser_seal_run(&mut purser_rack, &purser_relay, &mut purser_summary)
                .map(|()| purser_summary)
        } else {
            Purser.purser_relay_run(&mut purser_rack, &purser_relay)
        };
        let mut weir_tabs = $weir_tabs;
        if let Some(atelier_selection) = Quire.quire_selection_read(&$atelier_work.atelier_quire) {
            weir_tabs.push(atelier_selection);
        }
        {
            match purser_result {
                Ok(purser_summary) => {
                    for courier_trace in purser_summary.courier_summary_trace {
                        let courier_level = match courier_trace.courier_trace_level {
                            LadingRelayLevel::LadingRelayInfo => SpoorSeverity::SpoorSeverityInfo,
                            LadingRelayLevel::LadingRelayCaution => {
                                SpoorSeverity::SpoorSeverityCaution
                            }
                        };
                        SpoorContract::spoor_record(
                            &purser_supply.spoor_entrance,
                            courier_level,
                            "Funnel",
                            Some(&alloc::format!("{:?}", courier_trace.courier_trace_event)),
                        );
                    }
                    weir_tabs.extend(purser_summary.courier_summary_tabs);
                    for courier_arrival in purser_summary.courier_summary_arrival {
                        weir_tabs.push(courier_arrival.courier_arrival_tab);
                        if let Some(atelier_relay) = &$atelier_work.atelier_rack.atelier_wake {
                            atelier_relay(AtelierWake::SortieWake(
                                courier_arrival.courier_arrival_tab,
                                courier_arrival.courier_arrival_batch,
                                courier_arrival.courier_arrival_path,
                            ));
                        }
                    }
                }
                Err(purser_trace) => SpoorContract::spoor_record(
                    &purser_supply.spoor_entrance,
                    SpoorSeverity::SpoorSeverityCaution,
                    "Funnel",
                    Some(&alloc::format!("{purser_trace:?}")),
                ),
            }
        }
        weir_tabs.sort_unstable();
        weir_tabs.dedup();
        for weir_tab in weir_tabs {
            if Quire
                .quire_kind_read(&$atelier_work.atelier_quire, weir_tab)
                .is_some()
            {
                ($atelier_notices).push(AtelierNotice::AtelierNoticeIntake(
                    weir_tab,
                    $atelier_revision,
                ));
            }
        }
    }};
    (@start $atelier_work:expr) => {{
        use cadroue_application::sentinel::contract::SentinelContract;
        let atelier_supply = &$atelier_work.atelier_supply;
        let atelier_pid =
            SentinelContract::sentinel_current_read(&atelier_supply.sentinel_entrance);
        SpoorContract::spoor_record(
            &atelier_supply.spoor_entrance,
            SpoorSeverity::SpoorSeverityLoading,
            &alloc::format!("Application started: process {atelier_pid}"),
            None,
        );
    }};
    (@startup $atelier_work:expr, $preference_status:expr, $depot_snapshot:expr) => {{
        use cadroue_application::depot::contract::{DepotContract, DepotTransition};
        use cadroue_application::sentinel::contract::{SentinelContract, SentinelEvidence};
        let atelier_supply = &$atelier_work.atelier_supply;
        if let PreferenceStartupStatus::PreferenceStartupAcceptance(preference_summary) =
            $preference_status
        {
            SpoorContract::spoor_record(
                &atelier_supply.spoor_entrance,
                SpoorSeverity::SpoorSeverityLoading,
                &alloc::format!(
                    "Workspace at {}",
                    preference_summary
                        .preference_workspace_reading
                        .preference_effective_root
                ),
                None,
            );
        }
        if let Some(depot_current) = ($depot_snapshot).as_ref() {
            let (mut atelier_revision, mut atelier_count) = (depot_current.depot_revision, 0usize);
            for (mut atelier_ticket, atelier_owner) in drain::atelier_stale_read(depot_current) {
                if SentinelContract::sentinel_instance_check(
                    &atelier_supply.sentinel_entrance,
                    atelier_owner,
                ) != SentinelEvidence::SentinelAbsence
                {
                    continue;
                }
                atelier_ticket.depot_revision = atelier_revision;
                if let Ok(atelier_receipt) = DepotContract::depot_transition_apply(
                    &atelier_supply.depot_entrance,
                    atelier_ticket,
                    DepotTransition::DepotReleaseAction,
                ) {
                    atelier_revision = atelier_receipt.depot_ticket.depot_revision;
                    atelier_count += 1;
                }
            }
            if atelier_count > 0 {
                if let Ok(depot_reading) =
                    DepotContract::depot_snapshot_read(&atelier_supply.depot_entrance)
                {
                    *$depot_snapshot = Some(depot_reading);
                }
                SpoorContract::spoor_record(
                    &atelier_supply.spoor_entrance,
                    SpoorSeverity::SpoorSeverityInfo,
                    &alloc::format!(
                        "Worklist recovery: {atelier_count} interrupted job(s) resolved at startup"
                    ),
                    None,
                );
            }
        }
    }};
    (@channel $atelier_work:expr, $atelier_tab:expr, $atelier_gesture:expr,
        $atelier_gate:expr) => {{
        use crate::courier::contract::CourierRelayArrival;
        use crate::sluice::contract::{SluiceContract, SluiceIntake, SluiceRack, SluiceTraceEvent};
        use crate::weir::contract::WeirReason;
        match QuireContract::quire_kind_read(&Quire, &$atelier_work.atelier_quire, $atelier_tab) {
            Some(QuireKind::QuireKindChannel) => {}
            Some(_) => return Err(WeirReason::WeirReasonUnsuitability),
            None => return Err(WeirReason::WeirReasonAbsence),
        }
        let atelier_items = {
            let (lading_snapshot, lading_preview) = LadingContract::lading_dispatch_read(
                &Lading,
                &$atelier_work.lading_rack,
                $atelier_tab,
            );
            let lading_selection = LadingContract::lading_selection_read(
                &Lading,
                &$atelier_work.lading_rack,
                $atelier_tab,
            );
            choice::atelier_channel_select(
                &lading_snapshot,
                &lading_selection,
                lading_preview,
                $atelier_gesture,
            )
        };
        let atelier_pairs: Vec<(&str, [u8; 16])> = atelier_items
            .iter()
            .map(|(lading_path, lading_batch)| (lading_path.as_str(), *lading_batch))
            .collect();
        let sluice_intake = SluiceIntake {
            sluice_intake_emptying: PreferenceContract::preference_relay_read(
                &Preference,
                &$atelier_work.atelier_preference,
            ),
        };
        let sluice_summary = {
            let mut sluice_rack = SluiceRack {
                sluice_quire: &$atelier_work.atelier_quire,
                sluice_lading: &mut $atelier_work.lading_rack,
                sluice_weir: &$atelier_work.weir_session,
                sluice_sortie: &$atelier_work.atelier_rack.atelier_sortie,
                sluice_imprimatur: &mut $atelier_work.atelier_imprimatur,
                wayfinder_entrance: &$atelier_work.atelier_supply.wayfinder_entrance,
            };
            SluiceContract::sluice_channel_run(
                &Sluice,
                &mut sluice_rack,
                $atelier_tab,
                &atelier_pairs,
                &sluice_intake,
            )
        };
        let mut weir_tabs = Vec::new();
        for sluice_trace in &sluice_summary.sluice_summary_trace {
            let sluice_level = match sluice_trace.sluice_trace_level {
                LadingRelayLevel::LadingRelayInfo => SpoorSeverity::SpoorSeverityInfo,
                LadingRelayLevel::LadingRelayCaution => SpoorSeverity::SpoorSeverityCaution,
            };
            SpoorContract::spoor_record(
                &$atelier_work.atelier_supply.spoor_entrance,
                sluice_level,
                "Funnel",
                Some(&alloc::format!("{:?}", sluice_trace.sluice_trace_event)),
            );
            match &sluice_trace.sluice_trace_event {
                SluiceTraceEvent::SluiceTraceDelivery {
                    sluice_event_tab, ..
                }
                | SluiceTraceEvent::SluiceTraceRemoval {
                    sluice_event_tab, ..
                } => weir_tabs.push(*sluice_event_tab),
                _ => {}
            }
        }
        if sluice_summary.sluice_summary_count > 0 {
            let atelier_arrivals = sluice_summary.sluice_summary_arrival.iter()
                .map(|sluice_arrival| CourierRelayArrival {
                    courier_arrival_tab: sluice_arrival.sluice_arrival_tab,
                    courier_arrival_batch: sluice_arrival.sluice_arrival_batch,
                    courier_arrival_path: sluice_arrival.sluice_arrival_path.clone(),
                }).collect();
            let mut atelier_notices = Vec::new();
            let lading_revision =
                PicketContract::picket_revision_read(&$atelier_work.atelier_supply.picket_entrance);
            atelier_relay_run!(@pass $atelier_work, atelier_notices,
                lading_revision, weir_tabs, true, atelier_arrivals);
            hold::atelier_gate_publish($atelier_gate, &atelier_notices);
        }
        Ok(sluice_summary)
    }};
    (@close $atelier_work:expr) => {{
        SpoorContract::spoor_record(
            &$atelier_work.atelier_supply.spoor_entrance,
            SpoorSeverity::SpoorSeverityLoading,
            "Application exiting",
            None,
        );
    }};
}
