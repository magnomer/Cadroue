macro_rules! atelier_hold_run {
    ($(
        fn $atelier_method:ident $(<$atelier_life:lifetime>)? (
            $($atelier_input:ident : $atelier_type:ty),* $(,)?
        ) $(-> $atelier_output:ty)? $(=> $atelier_item:expr)?;
    )+) => {$(
        fn $atelier_method $(<$atelier_life>)? (&self, $($atelier_input: $atelier_type),*)
            $(-> $atelier_output)? {
            atelier_hold_run!(@route $atelier_method($($atelier_input),*) $(=> $atelier_item)?)
        }
    )+};
    (@route $atelier_method:ident $atelier_input:tt) => { hold::$atelier_method $atelier_input };
    (@route $atelier_method:ident $atelier_input:tt => $atelier_item:expr) => { $atelier_item };
    (@drain $atelier_input:ident) => {
        atelier_hold_run! { @some
            $atelier_input.sortie_drain => Sortie::sortie_drain_run();
            $atelier_input.foreman_drain => Foreman::foreman_drain_run();
            $atelier_input.roundsman_drain => Roundsman::roundsman_drain_run();
            $atelier_input.milestone_drain => Milestone::milestone_drain_run();
            $atelier_input.seismograph_drain => Seismograph::seismograph_drain_run();
            $atelier_input.chandler_drain => Chandler::chandler_drain_run();
            $atelier_input.watchman_drain => Watchman::watchman_drain_run();
            $atelier_input.salve_drain => Salve::salve_drain_run();
        }
    };
    (@some $($atelier_input:expr =>
        $atelier_output:ident::$atelier_method:ident($($atelier_item:expr),*);)+) => {$(
        if let Some(atelier_part) = $atelier_input {
            $atelier_output::$atelier_method(&$atelier_output, atelier_part $(, $atelier_item)*);
        }
    )+};
    (@close $atelier_input:expr, $atelier_output:ident.$atelier_method:ident) => {
        $atelier_input.map(|atelier_part| $atelier_output.$atelier_method(atelier_part))
    };
    (@dispatch $atelier_work:expr, $atelier_wake:expr, $atelier_notices:expr,
        $($atelier_variant:ident $atelier_field:ident $atelier_output:ident
            .$atelier_method:ident => $atelier_notice:ident $(($atelier_map:ident))?),+) => {
        match $atelier_wake {
            AtelierWake::LadingWake(lading_revision) => {
                atelier_relay_run!(@external $atelier_work, $atelier_notices, lading_revision);
            }
            AtelierWake::WeirWake(weir_tabs) => {
                let lading_revision = PicketContract::picket_revision_read(
                    &$atelier_work.atelier_supply.picket_entrance);
                atelier_relay_run!(@relay $atelier_work, $atelier_notices, lading_revision,
                    weir_tabs, true);
            }
            AtelierWake::FootageWake(
                atelier_tab,
                atelier_key,
                FootageReport::FootageObservationNotice(atelier_result),
            ) => {
                if let Some(atelier_part) =
                    hold::atelier_stall_seek(&mut $atelier_work.atelier_rack, atelier_tab)
                {
                    Footage.footage_observation_record(atelier_part, atelier_key, atelier_result);
                    $atelier_notices.extend(
                        Footage
                            .footage_wake_run(atelier_part, atelier_key)
                            .map(|atelier_item| {
                                AtelierNotice::FootageWakeNotice(atelier_tab, atelier_item)
                            }),
                    );
                }
            }
            AtelierWake::RoundsmanWake(atelier_key, RoundsmanReport::RoundsmanCaseNotice(
                atelier_result)) => {
                if let Some(atelier_part) = $atelier_work.atelier_roundsman.as_mut() {
                    Roundsman.roundsman_case_record(atelier_part, atelier_key, atelier_result);
                    let formulary_hold = &mut $atelier_work.atelier_rack.formulary_hold;
                    if let Some(blueprint_session) = formulary_hold.formulary_blueprint.as_mut()
                        && let Some(atelier_settlement) = Blueprint.blueprint_case_finish(
                            blueprint_session, &formulary_hold.formulary_session,
                            atelier_part, atelier_key)
                    {
                        if let Some(atelier_fault) = atelier_settlement.roundsman_settlement_fault {
                            let atelier_detail = match &atelier_fault {
                                RoundsmanCaseFault::RoundsmanFaultAbsence => "Encoder case absent.",
                                RoundsmanCaseFault::RoundsmanFaultDrift => "Encoder case drifted.",
                                RoundsmanCaseFault::RoundsmanFaultDetail(atelier_text) => {
                                    atelier_text.as_str()
                                }
                            };
                            SpoorContract::spoor_record(
                                &$atelier_work.atelier_supply.spoor_entrance,
                                SpoorSeverity::SpoorSeverityFault,
                                "Roundsman",
                                Some(atelier_detail),
                            );
                        }
                        if let Some(atelier_notice) = atelier_settlement.roundsman_settlement_notice
                        {
                            $atelier_notices
                                .push(AtelierNotice::BlueprintWakeNotice(atelier_notice));
                        }
                    }
                }
            }
            AtelierWake::RoundsmanWake(atelier_key, RoundsmanReport::RoundsmanProbeNotice(
                atelier_result)) => {
                let atelier_folder = Preference::preference_media_read(&Preference,
                    &$atelier_work.atelier_preference);
                if let Some(atelier_part) = $atelier_work.atelier_roundsman.as_mut() {
                    Roundsman::roundsman_probe_record(&Roundsman, atelier_part, atelier_key,
                        atelier_result);
                    if let Some(atelier_snapshot) = Roundsman::roundsman_finish(
                        &Roundsman, atelier_part, atelier_key, Some(atelier_folder.as_str()))
                    {
                        $atelier_notices.push(AtelierNotice::RoundsmanWakeNotice(
                            atelier_snapshot.roundsman_snapshot_reading));
                    }
                    atelier_hold_run!(@capability $atelier_work, atelier_part, atelier_folder);
                    $atelier_notices.push(AtelierNotice::RegimenWakeNotice);
                }
            }
            AtelierWake::SortieWorkWake(atelier_tab, atelier_key, atelier_data) => {
                Sortie.sortie_totality_finish(&mut $atelier_work.atelier_rack.atelier_sortie,
                    atelier_tab, atelier_key, atelier_data);
                let mut sortie_flag = false;
                for _ in Sortie.sortie_notices_remove(
                    &mut $atelier_work.atelier_rack.atelier_sortie) {
                    Foreman.foreman_summary_update(&mut $atelier_work.atelier_foreman);
                    $atelier_notices.push(AtelierNotice::SortieWakeNotice);
                    sortie_flag = true;
                }
                if sortie_flag && Quire.quire_kind_read(
                    &$atelier_work.atelier_quire, atelier_tab).is_some() {
                    let lading_revision = PicketContract::picket_revision_read(
                        &$atelier_work.atelier_supply.picket_entrance,
                    );
                    $atelier_notices
                        .push(AtelierNotice::AtelierNoticeIntake(atelier_tab, lading_revision));
                }
            }
            AtelierWake::ForemanRunnerWake(atelier_tab, atelier_key, atelier_data) => {
                if let Some((atelier_summary, atelier_detail, atelier_exit)) =
                    hold::foreman_fault_format(&atelier_data)
                {
                    SpoorContract::spoor_fault_record(
                        &$atelier_work.atelier_supply.spoor_entrance,
                        SpoorSeverity::SpoorSeverityFault,
                        &atelier_summary,
                        atelier_detail.as_deref(),
                        Some(atelier_exit),
                    );
                }
                let atelier_terminal = matches!(&atelier_data,
                    crate::foreman::contract::ForemanRunnerNotice::ForemanStateNotice(atelier_state)
                        if !atelier_state.foreman_state_running);
                Foreman.foreman_runner_update(&mut $atelier_work.atelier_foreman,
                    atelier_tab, atelier_key, atelier_data);
                if atelier_terminal { atelier_relay_run!(@finish $atelier_work, $atelier_notices); }
                $atelier_notices.push(AtelierNotice::SortieWakeNotice);
            }
            AtelierWake::WatchmanWake(atelier_tab, atelier_key, atelier_data) => {
                if let Some(atelier_part) = $atelier_work.watchman_session.as_mut()
                    && let Some(atelier_item) = Watchman.watchman_finish(
                        atelier_part,
                        atelier_tab,
                        atelier_key,
                        atelier_data,
                    )
                {
                    if let Some((atelier_summary, atelier_detail, atelier_exit)) =
                        hold::watchman_fault_format(&atelier_item)
                    {
                        SpoorContract::spoor_fault_record(
                            &$atelier_work.atelier_supply.spoor_entrance,
                            SpoorSeverity::SpoorSeverityFault,
                            &atelier_summary,
                            atelier_detail.as_deref(),
                            Some(atelier_exit),
                        );
                    }
                    $atelier_notices.push(AtelierNotice::WatchmanWakeNotice(
                        atelier_tab,
                        hold::watchman_event_build(atelier_item),
                    ));
                }
            }
            AtelierWake::ChandlerWake(chandler_mode, chandler_serial, chandler_report) => {
                if let Some(chandler_notice) = Chandler::chandler_finish(
                    &Chandler,
                    &mut $atelier_work.atelier_chandler,
                    chandler_mode,
                    chandler_serial,
                    chandler_report,
                ) {
                    $atelier_notices.push(AtelierNotice::ChandlerWakeNotice(chandler_notice));
                }
            }
            $(AtelierWake::$atelier_variant(atelier_tab, atelier_key, atelier_data) => {
                if let Some(atelier_part) = $atelier_work.$atelier_field.as_mut() {
                    $atelier_notices.extend($atelier_output
                        .$atelier_method(atelier_part, atelier_tab, atelier_key, atelier_data)
                        .into_iter().map(|atelier_item| AtelierNotice::$atelier_notice(
                            $(atelier_tab, hold::$atelier_map)?(atelier_item))));
                }
            })+
            _ => {}
        }
        if Foreman.foreman_notices_remove(&mut $atelier_work.atelier_foreman) {
            if !($atelier_notices).iter().any(|atelier_notice|
                matches!(atelier_notice, AtelierNotice::SortieWakeNotice)) {
                $atelier_notices.push(AtelierNotice::ForemanWakeNotice);
            }
        }
    };
    (@list $atelier_work:expr, $lading_tab:expr, $lading_reading:expr, $atelier_gate:expr) => {{
        use crate::covey::contract::CoveySetting;
        if let Some(lading_reading) = $lading_reading {
            match Quire.quire_kind_read(&$atelier_work.atelier_quire, $lading_tab) {
                Some(QuireKind::QuireKindMerger) => {
                    let covey_removal = Covey::covey_path_clear(&Covey,
                        &mut $atelier_work.covey_session,
                        $lading_tab, &lading_reading.lading_reading_removal);
                    let covey_result = Covey::covey_setting_apply(&Covey,
                        &mut $atelier_work.covey_session,
                        $lading_tab, CoveySetting::CoveySyncSetting, Some(lading_reading));
                    if (covey_removal || covey_result != Ok(false))
                        && let Some(atelier_gate) = $atelier_gate
                    {
                        let lading_revision = PicketContract::picket_revision_read(
                            &$atelier_work.atelier_supply.picket_entrance);
                        let _ = AtelierEntrance.atelier_gate_send(atelier_gate,
                            AtelierNotice::AtelierNoticeIntake($lading_tab, lading_revision));
                    }
                }
                Some(QuireKind::QuireKindFix) => {
                    if let Some(salve_session) = $atelier_work.salve_session.as_mut() {
                        let salve_notice = Salve.salve_sources_remove(salve_session, $lading_tab,
                            &lading_reading.lading_reading_removal,
                            Some(lading_reading.lading_reading_entries.iter()
                                .map(|lading_entry| lading_entry.lading_entry_path.clone())
                                .collect()));
                        if let Some((salve_notice, atelier_gate)) = salve_notice.zip($atelier_gate)
                        {
                            let _ = AtelierEntrance.atelier_gate_send(atelier_gate,
                                AtelierNotice::SalveWakeNotice(salve_notice));
                        }
                    }
                }
                _ => {}
            }
        }
    }};
    (@capability $atelier_work:expr, $atelier_part:expr, $atelier_folder:expr) => {{
        Regimen::regimen_capability_sync(&Regimen, &mut $atelier_work.atelier_rack.atelier_regimen,
            Roundsman::roundsman_result_read(&Roundsman, $atelier_part, &$atelier_folder));
    }};
    (@probe $atelier_work:expr, $atelier_folder:expr) => {{
        Regimen::regimen_tools_set(&Regimen, &mut $atelier_work.atelier_rack.atelier_regimen,
            ($atelier_folder).clone());
        if let Some(atelier_part) = $atelier_work.atelier_roundsman.as_mut() {
            let _ = Roundsman::roundsman_open(&Roundsman, atelier_part, &$atelier_folder);
            atelier_hold_run!(@capability $atelier_work, atelier_part, $atelier_folder);
        }
    }};
    (@intake $atelier_work:ident, $atelier_tab:ident, $atelier_gate:ident) => {
        hold::atelier_gate_publish($atelier_gate, &[AtelierNotice::AtelierNoticeIntake(
            $atelier_tab, PicketContract::picket_revision_read(
                &$atelier_work.atelier_supply.picket_entrance))])
    };
    (@admit $atelier_work:ident, $atelier_tab:ident,
        $atelier_title:ident, $atelier_input:ident) => {{
        let sortie_action = atelier_hold_run!(@action $atelier_work, $atelier_tab, $atelier_title);
        if sortie_action.sortie_kind == Some(QuireKind::QuireKindMerger) {
            let atelier_rack = &$atelier_work.atelier_rack;
            Convoy.convoy_action_start(&ConvoyRack {
                convoy_quire: &$atelier_work.atelier_quire,
                convoy_lading: &$atelier_work.lading_rack,
                convoy_covey: &$atelier_work.covey_session,
                convoy_sortie: &atelier_rack.atelier_sortie,
                convoy_formulary: Some(&atelier_rack.formulary_hold.formulary_session),
            }, &$atelier_work.atelier_supply.wayfinder_entrance,
            &$atelier_work.atelier_supply.mintage_entrance,
            $atelier_tab, $atelier_title, $atelier_input).map(|sortie_receipt| {
                Sortie.sortie_cohort_finish(&mut $atelier_work.atelier_rack.atelier_sortie,
                    $atelier_tab, sortie_receipt)
            })
        } else {
            let sortie_data =
                Lading::lading_dispatch_read(&Lading, &$atelier_work.lading_rack, $atelier_tab);
            let (sortie_source, sortie_tracks) = choice::atelier_source_select($atelier_work,
                $atelier_tab, sortie_action.sortie_kind == Some(QuireKind::QuireKindDivision),
                sortie_data.1);
            Sortie.sortie_action_start(&$atelier_work.atelier_rack.atelier_sortie,
                &$atelier_work.atelier_rack.formulary_hold.formulary_session, sortie_action,
                hold::sortie_rack_read($atelier_work, $atelier_tab, sortie_source),
                $atelier_input, sortie_tracks, &sortie_data.0)
        }
    }};
    (@totality $atelier_work:ident, $atelier_tab:ident, $atelier_title:ident) => {{
        let sortie_action = atelier_hold_run!(@action $atelier_work, $atelier_tab, $atelier_title);
        if sortie_action.sortie_kind == Some(QuireKind::QuireKindMerger) {
            let atelier_rack = &mut $atelier_work.atelier_rack;
            Convoy.convoy_totality_start((&$atelier_work.atelier_quire,
                &$atelier_work.lading_rack, &$atelier_work.covey_session,
                &atelier_rack.formulary_hold.formulary_session,
                &$atelier_work.atelier_supply.wayfinder_entrance,
                &$atelier_work.atelier_supply.mintage_entrance),
                &mut atelier_rack.atelier_sortie, $atelier_tab, $atelier_title,
                hold::atelier_relay_build(&atelier_rack.atelier_wake, AtelierWake::SortieWorkWake))
        } else {
            let (sortie_item, sortie_tracks) = choice::atelier_select($atelier_work, $atelier_tab);
            let atelier_rack = &mut $atelier_work.atelier_rack;
            let sortie_sources =
                Lading::lading_dispatch_read(&Lading, &$atelier_work.lading_rack, $atelier_tab).0;
            Sortie.sortie_totality_start(sortie_action, sortie_item, sortie_tracks,
                sortie_sources, &mut atelier_rack.atelier_sortie,
                &atelier_rack.formulary_hold.formulary_session,
                hold::atelier_relay_build(&atelier_rack.atelier_wake, AtelierWake::SortieWorkWake))
        }
    }};
    (@session $atelier_supply:ident, $atelier_wake:ident) => {{
            let atelier_preference = atelier_hold_run!(@build $atelier_supply =>
                Preference::preference_create(preference_entrance, depot_entrance));
            let atelier_diary = Diary::diary_create(&Diary, $atelier_supply.diary_entrance.clone(),
                Preference::preference_verbosity_read(&Preference, &atelier_preference));
            AtelierSession {
                atelier_rack: AtelierRack {
                    atelier_itinerary: atelier_hold_run!(
                        @build $atelier_supply => Itinerary::itinerary_create(vault_entrance)),
                    atelier_sortie: Sortie.sortie_create(Arc::clone(&$atelier_supply)),
                    atelier_regimen: atelier_hold_run!(@build $atelier_supply =>
                        Regimen::regimen_create(regimen_entrance, wayfinder_entrance,
                            vault_entrance)),
                    atelier_stall_list: Vec::new(), footage_tab_counter: Arc::default(),
                    atelier_subsidiary: $atelier_supply.subsidiary_entrance.clone(),
                    atelier_wake: $atelier_wake.clone(),
                    formulary_hold: FormularyHold {
                        formulary_session: atelier_hold_run!(@build $atelier_supply =>
                            Formulary::formulary_create(formulary_entrance)),
                        formulary_blueprint: {
                            use cadroue_application::mintage::contract::MintageContract;
                            MintageContract::mintage_id_create(
                                &$atelier_supply.mintage_entrance).ok()
                                .map(|atelier_key| Blueprint.session_create(atelier_key))
                        }, formulary_drain_list: Vec::new(),
                    },
                },
                atelier_spectrum: atelier_hold_run!(
                    @build $atelier_supply => Spectrum::spectrum_create(spectrum_entrance)),
                atelier_chandler: atelier_hold_run!(
                    @build $atelier_supply => Chandler::chandler_create(
                        chandler_entrance; hold::chandler_wake_build(&$atelier_wake))),
                atelier_concordance: atelier_hold_run!(@build $atelier_supply =>
                    Concordance::concordance_create(accord_entrance)),
                atelier_roundsman: Some(atelier_hold_run!(@build $atelier_supply =>
                    Roundsman::roundsman_create(roundsman_entrance;
                        hold::roundsman_wake_build(&$atelier_wake)))),
                atelier_foreman: Foreman.foreman_create(Arc::clone(&$atelier_supply),
                    hold::atelier_relay_create(&$atelier_wake, AtelierWake::ForemanRunnerWake)),
                atelier_quire: atelier_hold_run!(
                    @build $atelier_supply => Quire::quire_create(mintage_entrance)),
                atelier_preference, atelier_diary,
                atelier_cantle: BTreeMap::new(), atelier_imprimatur: ImprimaturState::default(),
                headcount_rack: BTreeMap::new(),
                lading_rack: atelier_hold_run!(@build $atelier_supply => Lading::lading_create(
                    wayfinder_entrance, lading_entrance, depot_entrance, mintage_entrance)),
                covey_session: atelier_hold_run!(@build $atelier_supply => Covey::covey_create(
                    covey_entrance, wayfinder_entrance, mintage_entrance)),
                weir_session: atelier_hold_run!(
                    @build $atelier_supply => Weir::weir_create(mintage_entrance, docket_entrance)),
                diorama_session: atelier_hold_run!(@build $atelier_supply =>
                    Diorama::diorama_create(diorama_entrance, spoor_entrance)),
                milestone_session: Some(Milestone.milestone_create(Arc::clone(&$atelier_supply),
                    hold::atelier_relay_build(&$atelier_wake, AtelierWake::MilestoneWake))),
                salve_session: Some(Salve.salve_create(Arc::clone(&$atelier_supply),
                    hold::atelier_relay_create(&$atelier_wake, AtelierWake::SalveWake))),
                watchman_session: Some(atelier_hold_run!(@build $atelier_supply =>
                    Watchman::watchman_create(watchman_entrance, vault_entrance, wayfinder_entrance;
                    hold::atelier_relay_create(&$atelier_wake, AtelierWake::WatchmanWake)))),
                seismograph_session: Some(Seismograph.seismograph_create(
                    Arc::clone(&$atelier_supply),
                    hold::atelier_relay_build(&$atelier_wake, AtelierWake::SeismographWake))),
                atelier_supply: $atelier_supply, atelier_startup_flag: false,
                atelier_drain_flag: false,
            }
    }};
    (@action $atelier_work:expr, $atelier_tab:expr, $atelier_title:expr) => { SortieAction {
            sortie_tab: $atelier_tab, sortie_title: $atelier_title,
            sortie_kind: Quire.quire_kind_read(&$atelier_work.atelier_quire, $atelier_tab) } };
    (@build $atelier_supply:expr => $atelier_output:ident::$atelier_method:ident(
        $($atelier_field:ident),+ $(; $($atelier_extra:expr),+)?
    )) => {
        $atelier_output::$atelier_method(&$atelier_output, $($atelier_supply.$atelier_field.clone(
            )),+
            $(, $($atelier_extra),+)?)
    };
}
