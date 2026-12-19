macro_rules! atelier_source_run {
    (@source $atelier_work:expr, $footage_tab:expr, $atelier_gate:expr,
        $footage_admission:expr) => {{
        use crate::regimen::contract::CropboxSource;
        let atelier_folder = Preference::preference_media_read(&Preference,
            &$atelier_work.atelier_preference);
        let footage_tab = $footage_tab;
        let footage_kind = Quire.quire_kind_read(&$atelier_work.atelier_quire, footage_tab);
        let (footage_opening, footage_source) = AtelierEntrance.atelier_source_read(
            &$atelier_work.atelier_rack.atelier_stall_list, footage_tab).unzip();
        if $footage_admission || footage_kind == Some(QuireKind::QuireKindDivision) {
            $atelier_work.atelier_cantle.remove(&footage_tab);
            if let Some(cantle_history) = footage_source
                .and_then(|footage_part| AtelierEntrance.atelier_draft_create(footage_part))
            { $atelier_work.atelier_cantle.insert(footage_tab, cantle_history); }
        }
        let footage_flag = footage_source.is_some_and(|footage_tab|
            footage_tab.footage_tab_restriction);
        let footage_facts = footage_source.and_then(|footage_tab|
            footage_tab.footage_tab_facts.as_ref());
        let footage_path = footage_facts.map(|(footage_path, _)| footage_path.clone());
        let footage_observation = footage_facts.map(|(_, footage_observation)| footage_observation);
        let footage_duration = footage_observation.and_then(|footage_observation|
            footage_observation.footage_observation_duration);
        let footage_seconds = footage_duration.unwrap_or_default() as f64 / 1_000_000_000.0;
        if let Some(watchman_session) = $atelier_work.watchman_session.as_mut() {
            Watchman.watchman_tools_set(watchman_session, atelier_folder.clone());
            let watchman_source = footage_opening.zip(footage_path.clone())
                .map(|(footage_opening, footage_path)| WatchmanSource {
                    watchman_source_opening: footage_opening,
                    watchman_source_path: footage_path,
                    watchman_source_duration: footage_seconds,
                });
            Watchman.watchman_source_sync(watchman_session, footage_tab,
                watchman_source, footage_flag);
        }
        if let Some(milestone_session) = $atelier_work.milestone_session.as_mut() {
            let milestone_notice = if let Some((footage_path, footage_observation)) = footage_facts
                && Milestone.milestone_auto_read(&$atelier_work.atelier_preference)
            {
                let milestone_source = Milestone.milestone_source_build(
                    footage_path.clone(), footage_observation);
                Milestone.milestone_start(milestone_session, footage_tab, milestone_source,
                    0, MilestoneCause::MilestoneAttachCause)
            } else { Milestone.milestone_tab_reset(milestone_session, footage_tab) };
            if let Some((milestone_notice, atelier_gate)) = milestone_notice.zip($atelier_gate) {
                let _ = AtelierEntrance.atelier_gate_send(atelier_gate,
                    AtelierNotice::MilestoneWakeNotice(milestone_notice));
            }
        }
        if footage_kind == Some(QuireKind::QuireKindFix)
            && let Some(salve_session) = $atelier_work.salve_session.as_mut()
        {
            let salve_admission = footage_opening.zip(footage_path.clone())
                .map(|(footage_opening, footage_path)| SalveAdmission {
                    salve_admission_opening: footage_opening,
                    salve_admission_path: footage_path,
                    salve_admission_duration: footage_seconds,
                    salve_admission_restriction: footage_flag,
                    salve_admission_authority: Some(footage_flag),
                });
            let salve_reply = Salve.salve_source_sync(salve_session, footage_tab,
                salve_admission, None, None);
            if let Some(atelier_gate) = $atelier_gate {
                let _ = AtelierEntrance.atelier_gate_send(atelier_gate,
                    AtelierNotice::SalveWakeNotice(salve_reply.salve_source_notice));
            }
        }
        let footage_result = match footage_kind {
            Some(QuireKind::QuireKindEdit) => {
                if footage_source.is_some()
                    && let Some(atelier_part) = $atelier_work.atelier_roundsman.as_mut()
                {
                    let _ = Roundsman::roundsman_open(&Roundsman, atelier_part, &atelier_folder);
                    atelier_hold_run!(@capability $atelier_work, atelier_part, atelier_folder);
                }
                let regimen_session = &mut $atelier_work.atelier_rack.atelier_regimen;
                Regimen.regimen_tools_set(regimen_session, atelier_folder);
                let mut regimen_source = CropboxSource::default();
                if let Some(footage_observation) = footage_observation {
                    regimen_source.cropbox_source_video =
                        footage_observation.footage_observation_video
                            == FootagePresence::FootagePresenceExistence;
                    if let FootageSize::FootageSizeDimensions {
                        footage_size_width, footage_size_height,
                    } = footage_observation.footage_observation_size {
                        regimen_source.cropbox_source_width =
                            i32::try_from(footage_size_width).unwrap_or_default();
                        regimen_source.cropbox_source_height =
                            i32::try_from(footage_size_height).unwrap_or_default();
                    }
                }
                Regimen.regimen_source_sync(&mut $atelier_work.atelier_rack.atelier_regimen,
                    footage_tab, footage_path, footage_duration, regimen_source, footage_flag)
            }
            Some(QuireKind::QuireKindAudio) => Itinerary.itinerary_source_sync(
                &mut $atelier_work.atelier_rack.atelier_itinerary, footage_tab,
                footage_path, footage_flag, footage_observation.and_then(|footage_observation|
                    footage_observation.footage_observation_samplerate)),
            _ => Ok(()),
        };
        if let Err(atelier_message) = footage_result {
            SpoorContract::spoor_record(&$atelier_work.atelier_supply.spoor_entrance,
                SpoorSeverity::SpoorSeverityCaution, "Source", Some(&atelier_message));
        }
        if footage_opening.is_some() {
            let _ = AtelierContract::seismograph_start(&AtelierEntrance,
                $atelier_work, footage_tab, SeismographLane::SeismographSourceLane, $atelier_gate);
            if footage_kind == Some(QuireKind::QuireKindAudio) {
                let _ = AtelierContract::seismograph_start(&AtelierEntrance, $atelier_work,
                    footage_tab, SeismographLane::SeismographTreatedLane, $atelier_gate);
            }
        } else if let Some(seismograph_session) = $atelier_work.seismograph_session.as_mut() {
            for seismograph_notice in Seismograph::seismograph_tab_reset(&Seismograph,
                seismograph_session, footage_tab)
            {
                if let Some(atelier_gate) = $atelier_gate {
                    let _ = AtelierEntrance.atelier_gate_send(atelier_gate,
                        AtelierNotice::SeismographWakeNotice(seismograph_notice));
                }
            }
        }
    }};
    (@release $atelier_work:expr, $atelier_tab:expr) => {{
        if Foreman.foreman_runner_read(&$atelier_work.atelier_foreman, $atelier_tab).is_some() {
            Foreman.foreman_station_detach(&mut $atelier_work.atelier_foreman, $atelier_tab);
        }
        Lading::lading_tab_remove(&Lading, &mut $atelier_work.lading_rack, $atelier_tab);
        Covey::covey_tab_clear(&Covey, &mut $atelier_work.covey_session, $atelier_tab);
        let weir_tabs = Weir.weir_tab_clear(&mut $atelier_work.weir_session, $atelier_tab);
        if let Some(atelier_relay) = &$atelier_work.atelier_rack.atelier_wake
            && !weir_tabs.is_empty()
        { atelier_relay(AtelierWake::WeirWake(weir_tabs)); }
        $atelier_work.headcount_rack.remove(&$atelier_tab);
        $atelier_work.atelier_cantle.remove(&$atelier_tab);
        let atelier_rack = &mut $atelier_work.atelier_rack;
        let formulary_hold = &mut atelier_rack.formulary_hold;
        Formulary.formulary_tab_release(&mut formulary_hold.formulary_session, $atelier_tab);
        if let Some(blueprint_session) = formulary_hold.formulary_blueprint.as_mut()
            && let Some(atelier_roundsman) = $atelier_work.atelier_roundsman.as_mut()
        { let formulary_drain = Blueprint.blueprint_tab_release(
                blueprint_session, atelier_roundsman, $atelier_tab);
            AtelierEntrance.atelier_hold_record(formulary_hold, formulary_drain); }
        Sortie.sortie_tab_clear(&mut atelier_rack.atelier_sortie, $atelier_tab);
        Regimen.regimen_tab_remove(&mut atelier_rack.atelier_regimen, $atelier_tab);
        Itinerary.itinerary_retention_write(
            &mut atelier_rack.atelier_itinerary, $atelier_tab, Default::default());
        Itinerary.itinerary_draft_release(&mut atelier_rack.atelier_itinerary, $atelier_tab);
        if let Some(mut atelier_part) = hold::atelier_stall_remove(atelier_rack, $atelier_tab) {
            Footage.footage_tabs_release(&mut atelier_part); }
        atelier_hold_run! { @some
            $atelier_work.milestone_session.as_mut() =>
                Milestone::milestone_tab_remove($atelier_tab);
            $atelier_work.seismograph_session.as_mut() =>
                Seismograph::seismograph_tab_remove($atelier_tab);
            $atelier_work.salve_session.as_mut() => Salve::salve_tab_remove($atelier_tab);
            $atelier_work.watchman_session.as_mut() => Watchman::watchman_tab_remove(
                $atelier_tab);
        }
    }};
    (@attach $atelier_work:expr, $atelier_tab:expr, $atelier_kind:expr) => {{
        Lading::lading_tab_add(&Lading, &mut $atelier_work.lading_rack, $atelier_tab);
        let atelier_rack = &mut $atelier_work.atelier_rack;
        let footage_wake = hold::footage_wake_build(&atelier_rack.atelier_wake, $atelier_tab);
        let footage_unit = Footage.footage_shared_create(
            atelier_rack.atelier_subsidiary.clone(), footage_wake,
            Arc::clone(&atelier_rack.footage_tab_counter));
        if $atelier_kind == QuireKind::QuireKindBatch { Foreman.foreman_station_attach(
            &mut $atelier_work.atelier_foreman, $atelier_tab, $atelier_tab, $atelier_tab);
        } else if $atelier_kind == QuireKind::QuireKindEdit { Regimen.regimen_tab_add(
            &mut atelier_rack.atelier_regimen, $atelier_tab);
        } else if $atelier_kind == QuireKind::QuireKindAudio { let _ = Itinerary
            .itinerary_draft_attach(&mut atelier_rack.atelier_itinerary, $atelier_tab); }
        let atelier_formulary = &mut atelier_rack.formulary_hold.formulary_session;
        let _ = Formulary.formulary_tab_attach(atelier_formulary, $atelier_tab,
            Some(choice::atelier_default_read($atelier_kind)),
            choice::atelier_mode_read($atelier_kind));
        atelier_rack.atelier_stall_list.push(($atelier_tab, footage_unit));
    }};
}
