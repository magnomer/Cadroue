mod choice;
pub mod contract;
mod drain;
mod hold;
#[macro_use]
mod relay;
#[macro_use]
mod source;
#[macro_use]
mod atelier_route;
use crate::{
    atelier::contract::*,
    blueprint::{BlueprintEntrance as Blueprint, contract::*},
    cantle::{CantleEntrance, contract::*},
    chandler::{ChandlerEntrance as Chandler, contract::*},
    concordance::{ConcordanceEntrance as Concordance, contract::ConcordanceContract as _},
    convoy::{
        ConvoyEntrance as Convoy,
        contract::{ConvoyContract as _, ConvoyRack},
    },
    covey::{CoveyEntrance as Covey, contract::CoveyContract as _},
    diary::{DiaryEntrance as Diary, contract::DiaryContract as _},
    diorama::{DioramaEntrance as Diorama, contract::*},
    footage::{FootageEntrance as Footage, contract::*},
    foreman::{ForemanEntrance as Foreman, contract::ForemanContract as _},
    formulary::{FormularyEntrance as Formulary, contract::*},
    headcount::{HeadcountEntrance, contract::*},
    imprimatur::contract::ImprimaturState,
    itinerary::{ItineraryEntrance as Itinerary, contract::ItineraryContract as _},
    lading::{LadingEntrance as Lading, contract::*},
    milestone::{MilestoneEntrance as Milestone, contract::*},
    muster::{MusterEntrance, contract::MusterContract as _},
    preference::{PreferenceEntrance as Preference, contract::*},
    purser::{PurserEntrance as Purser, contract::PurserContract as _},
    quire::{QuireEntrance as Quire, contract::*},
    regimen::{RegimenEntrance as Regimen, contract::RegimenContract as _},
    roundsman::{RoundsmanEntrance as Roundsman, contract::*},
    salve::{SalveEntrance as Salve, contract::*},
    seismograph::{SeismographEntrance as Seismograph, contract::*},
    sluice::{SluiceEntrance as Sluice, contract::SluiceRelaySummary},
    sortie::{SortieEntrance as Sortie, contract::*},
    spectrum::{SpectrumEntrance as Spectrum, contract::*},
    watchman::{WatchmanEntrance as Watchman, contract::*},
    weir::{WeirEntrance as Weir, contract::*},
};
use alloc::{collections::BTreeMap, string::String, sync::Arc, vec::Vec};
use cadroue_application::spoor::contract::{SpoorContract, SpoorSeverity};
use cadroue_application::{picket::contract::PicketContract, supply::application_supply_build};
pub struct AtelierEntrance;
impl AtelierContract for AtelierEntrance {
    atelier_hold_run! {
        fn atelier_open(_atelier_gate: Option<Arc<AtelierGate>>,
            atelier_wake: Option<AtelierWakeRelay>) -> AtelierSession => {
            let atelier_supply = Arc::new(application_supply_build());
            let mut atelier_work = atelier_hold_run!(@session atelier_supply, atelier_wake);
            atelier_relay_run!(@start atelier_work);
            let _ = Formulary.formulary_catalogue_load(
                &mut atelier_work.atelier_rack.formulary_hold.formulary_session);
            for quire_title in Quire.quire_titles_read(&atelier_work.atelier_quire) {
                AtelierEntrance.atelier_stall_add(&mut atelier_work,
                    quire_title.quire_tab.quire_identity, quire_title.quire_tab.quire_kind);
            }
            atelier_work
        };
        fn atelier_create() -> AtelierCell; fn atelier_deferral_create() -> AtelierDeferral;
        fn atelier_gate_create(atelier_port: Arc<dyn AtelierNoticePort>) -> AtelierGate;
        fn sortie_start(atelier_work: &mut AtelierSession, sortie_tab: [u8; 16], sortie_title: &str,
            sortie_gesture: SortieGesture, atelier_gate: Option<&AtelierGate>,
        ) -> Result<usize, SortieRefusal> => {
            let sortie_count = atelier_hold_run!(@admit atelier_work, sortie_tab,
                sortie_title, sortie_gesture)?;
            if sortie_count > 0 { MusterEntrance.muster_execution_start(
                &mut atelier_work.atelier_foreman,
                sortie_gesture == SortieGesture::SortieGestureExecution);
                atelier_hold_run!(@intake atelier_work, sortie_tab, atelier_gate); }
            Ok(sortie_count) };
        fn sortie_totality_start(atelier_work: &mut AtelierSession, sortie_tab: [u8; 16],
            sortie_title: &str) -> Result<SortieStartState, SortieRefusal> =>
            atelier_hold_run!(@totality atelier_work, sortie_tab, sortie_title);
        fn atelier_wake_record(atelier_hold: &mut AtelierDeferral, atelier_wake: AtelierWake);
        fn atelier_stall_read<'rack>(atelier_rack: &'rack AtelierRack, atelier_tab: [u8; 16])
            -> Option<&'rack FootageSession>;
        fn atelier_board_load(atelier_work: &mut AtelierSession, atelier_tab: [u8; 16])
            -> Result<(), HeadcountRefusal> => {
            Quire.quire_kind_read(&atelier_work.atelier_quire, atelier_tab)
                .ok_or(HeadcountRefusal::HeadcountAbsence)?;
            let headcount_observation = HeadcountEntrance::headcount_observation_read(
                &HeadcountEntrance, &atelier_work.atelier_foreman, atelier_tab);
            let headcount_board = atelier_work.headcount_rack.entry(atelier_tab).or_insert_with(
                || atelier_hold_run!(@build atelier_work.atelier_supply =>
                    HeadcountEntrance::headcount_create(
                        headcount_entrance, depot_entrance, wayfinder_entrance,
                        timekeeper_entrance)));
            HeadcountEntrance::headcount_load(&HeadcountEntrance, headcount_board,
                headcount_observation) };
        fn atelier_stall_find(atelier_rack: &AtelierRack, footage_opening: u64,
        ) -> Option<[u8; 16]> => atelier_rack.atelier_stall_list.iter().find_map(
            |(atelier_key, atelier_part)| (Footage.footage_opening_read(atelier_part)
                == Some(footage_opening)).then_some(*atelier_key));
        fn atelier_opening_read(atelier_rack: &AtelierRack, atelier_tab: [u8; 16]) -> Option<u64> =>
            hold::atelier_stall_read(atelier_rack, atelier_tab)
                .and_then(|atelier_part| Footage.footage_opening_read(atelier_part));
        fn atelier_hold_read<'hold>(formulary_hold: &'hold FormularyHold)
            -> (&'hold FormularySession, Option<&'hold BlueprintSession>)
            => (&formulary_hold.formulary_session, formulary_hold.formulary_blueprint.as_ref());
        fn atelier_hold_seek<'hold>(formulary_hold: &'hold mut FormularyHold)
            -> (&'hold mut FormularySession, Option<&'hold mut BlueprintSession>)
            => (&mut formulary_hold.formulary_session, formulary_hold.formulary_blueprint.as_mut());
        fn atelier_hold_record(formulary_hold: &mut FormularyHold, formulary_drain: RoundsmanDrain)
            => formulary_hold.formulary_drain_list.push(formulary_drain);
        fn atelier_gate_send(atelier_gate: &AtelierGate, atelier_notice: AtelierNotice) -> bool => {
            if !hold::atelier_gate_claim(atelier_gate) { return false; }
            atelier_gate.atelier_notice_port.atelier_notice_send(atelier_notice);
            hold::atelier_gate_release(atelier_gate);
            true };
        fn atelier_deferral_run(atelier_work: &mut AtelierSession,
            atelier_hold: &mut AtelierDeferral, atelier_gate: Option<&AtelierGate>)
            -> AtelierWakeSummary => {
            let mut atelier_summary = AtelierWakeSummary::default();
            for atelier_wake in core::mem::take(&mut atelier_hold.atelier_wake_list) {
                let Some(atelier_wake) =
                    hold::atelier_wake_filter(atelier_wake, &mut atelier_summary)
                else { continue };
                atelier_hold_run!(@dispatch atelier_work, atelier_wake,
                        &mut atelier_summary.atelier_notice_list,
                        MilestoneWake milestone_session Milestone.milestone_finish
                            => MilestoneWakeNotice,
                        SalveWake salve_session Salve.salve_finish => SalveWakeNotice,
                        SeismographWake seismograph_session Seismograph.seismograph_finish
                            => SeismographWakeNotice);
            }
            let cantle_overlap_permission =
                Preference.preference_overlap_read(&atelier_work.atelier_preference);
            for atelier_notice in &mut atelier_summary.atelier_notice_list {
                if let Some((watchman_tab, cantle_edit)) =
                    hold::watchman_edit_match(atelier_work, atelier_notice)
                {
                    let watchman_result = match atelier_work.atelier_cantle.get_mut(&watchman_tab) {
                        Some(cantle_history) => CantleEntrance.cantle_edit_apply(
                            cantle_history,
                            cantle_edit,
                            cantle_overlap_permission,
                        ),
                        None => Err(CantleRefusal::CantleRefusalAbsence),
                    };
                    if let Err(watchman_detail) = watchman_result {
                        hold::watchman_result_apply(atelier_notice, watchman_tab, watchman_detail);
                    }
                }
                if let AtelierNotice::FootageWakeNotice(footage_tab, footage_answer) =
                    atelier_notice
                    && let FootageSourceReply::FootageSourceAdmission(footage_identity) =
                        footage_answer.footage_source_reply
                    && let Some(footage_session) =
                        hold::atelier_stall_seek(&mut atelier_work.atelier_rack, *footage_tab)
                    && let Some(footage_result) = Footage.footage_admission_apply(
                        footage_session, footage_identity,
                        FootageAdmission::FootageAdmissionAcceptance, None) {
                    *footage_answer = footage_result;
                    atelier_source_run!(@source atelier_work, *footage_tab, atelier_gate, true);
                }
            }
            hold::atelier_gate_publish(atelier_gate, &atelier_summary.atelier_notice_list);
            atelier_summary
        };
        fn atelier_drain_prepare(atelier_cell: &AtelierCell, atelier_work: &mut AtelierSession,
            atelier_gate: Option<&AtelierGate>) -> Result<AtelierDrain, AtelierCloseAnswer> => {
            let mut atelier_stalls =
                drain::atelier_drain_start(atelier_cell, atelier_work, atelier_gate)?;
            atelier_relay_run!(@close atelier_work);
            let atelier_rack = &mut atelier_work.atelier_rack;
            Ok(AtelierDrain {
                foreman_drain: Some(Foreman.foreman_drain_remove(
                    &mut atelier_work.atelier_foreman)),
                roundsman_drain: atelier_hold_run!(@close
                    atelier_work.atelier_roundsman.take(), Roundsman.roundsman_close),
                milestone_drain: atelier_hold_run!(@close
                    atelier_work.milestone_session.as_mut(), Milestone.milestone_close),
                salve_drain: atelier_hold_run!(@close
                    atelier_work.salve_session.as_mut(), Salve.salve_close),
                watchman_drain: atelier_hold_run!(@close
                    atelier_work.watchman_session.as_mut(), Watchman.watchman_close),
                seismograph_drain: atelier_hold_run!(@close
                    atelier_work.seismograph_session.as_mut(), Seismograph.seismograph_close),
                chandler_drain: Some(Chandler::chandler_close(
                    &Chandler,
                    &mut atelier_work.atelier_chandler,
                )),
                sortie_drain: Some(Sortie.sortie_drain_remove(&mut atelier_rack.atelier_sortie)),
                footage_drains: atelier_stalls.iter_mut()
                    .map(|atelier_part| Footage.footage_close(atelier_part)).collect(),
                formulary_drains: core::mem::take(
                    &mut atelier_rack.formulary_hold.formulary_drain_list),
            }) };
        fn atelier_drain_run(atelier_work: &mut AtelierSession, atelier_drain: AtelierDrain)
            -> AtelierCloseAnswer => {
            atelier_drain.formulary_drains.into_iter()
                .for_each(|atelier_item| Roundsman::roundsman_drain_run(&Roundsman, atelier_item));
            atelier_hold_run!(@drain atelier_drain);
            atelier_drain.footage_drains.into_iter()
                .for_each(|atelier_item| Footage.footage_drain_run(atelier_item));
            drain::atelier_drain_finish(atelier_work) };
        fn footage_source_open(atelier_work: &mut AtelierSession, footage_tab: [u8; 16],
            footage_path: String) -> bool => hold::atelier_stall_seek(
                &mut atelier_work.atelier_rack, footage_tab).is_some_and(|footage_session|
                    Footage.footage_open_start(footage_session,
                        &atelier_work.atelier_preference, footage_path).footage_source_reply
                        == FootageSourceReply::FootageSourceInitiation);
        fn footage_source_close(atelier_work: &mut AtelierSession,
            footage_tab: [u8; 16], atelier_gate: Option<&AtelierGate>) -> bool => {
            let Some(footage_session) = hold::atelier_stall_seek(&mut atelier_work.atelier_rack,
                footage_tab) else { return false; };
            let mut footage_answer = Footage.footage_open_cancel(footage_session);
            if footage_answer.footage_source_reply
                != FootageSourceReply::FootageSourceCancellation {
                let Some(footage_identity) = Footage.footage_opening_read(footage_session)
                    else { return false; };
                footage_answer = Footage.footage_tab_close(footage_session, footage_identity);
                atelier_source_run!(@source atelier_work, footage_tab, atelier_gate, false);
            }
            hold::atelier_gate_publish(atelier_gate,
                &[AtelierNotice::FootageWakeNotice(footage_tab, footage_answer)]);
            true };
        fn atelier_tab_add(atelier_work: &mut AtelierSession, atelier_kind: QuireKind)
            -> Result<[u8; 16], QuireRefusal> => Quire.quire_add(
                &mut atelier_work.atelier_quire, atelier_kind).inspect(|atelier_tab|
                AtelierEntrance.atelier_stall_add(atelier_work, *atelier_tab, atelier_kind));
        fn atelier_stall_remove(atelier_work: &mut AtelierSession, atelier_tab: [u8; 16])
            -> Result<(), QuireRefusal> => Quire.quire_remove(
                &mut atelier_work.atelier_quire, atelier_tab).inspect(|_|
                AtelierEntrance.atelier_stall_release(atelier_work, atelier_tab)).map(|_| ());
        fn atelier_stall_release(atelier_work: &mut AtelierSession, atelier_tab: [u8; 16]) => {
            atelier_source_run!(@release atelier_work, atelier_tab);
        };
        fn atelier_stall_add(atelier_work: &mut AtelierSession, atelier_tab: [u8; 16],
            atelier_kind: QuireKind) => {
            atelier_source_run!(@attach atelier_work, atelier_tab, atelier_kind);
        };
        fn atelier_tab_clear(atelier_work: &mut AtelierSession,
            atelier_gate: Option<&AtelierGate>) -> bool => {
            for quire_title in Quire.quire_titles_read(&atelier_work.atelier_quire) {
                let atelier_tab = quire_title.quire_tab.quire_identity;
                if AtelierEntrance::lading_clear(&AtelierEntrance, atelier_work, atelier_tab,
                    atelier_gate).is_err() { return false; }
                while AtelierEntrance.footage_source_close(
                    atelier_work, atelier_tab, atelier_gate) {}
            }
            true };
        fn lading_add(atelier_work: &mut AtelierSession, lading_tab: [u8; 16],
            lading_paths: &[String], atelier_gate: Option<&AtelierGate>,
        ) -> Result<Option<(LadingReading, bool)>, LadingRefusal> => Lading::lading_add(&Lading,
            &mut atelier_work.lading_rack, lading_tab, lading_paths).inspect(|lading_item|
                atelier_hold_run!(@list atelier_work, lading_tab,
                    lading_item.as_ref().map(|lading_part| &lading_part.0), atelier_gate));
        fn lading_remove(atelier_work: &mut AtelierSession, lading_tab: [u8; 16],
            lading_numbers: &[u64], atelier_gate: Option<&AtelierGate>,
        ) -> Result<Option<LadingReading>, LadingRefusal> => Lading::lading_remove(&Lading,
            &mut atelier_work.lading_rack, lading_tab, lading_numbers).inspect(|lading_item|
                atelier_hold_run!(@list atelier_work, lading_tab, lading_item.as_ref(),
                    atelier_gate));
        fn lading_clear(atelier_work: &mut AtelierSession, lading_tab: [u8; 16],
            atelier_gate: Option<&AtelierGate>) -> Result<Option<LadingReading>, LadingRefusal>
            => Lading::lading_clear(&Lading, &mut atelier_work.lading_rack, lading_tab).inspect(
                |lading_item| atelier_hold_run!(@list atelier_work, lading_tab,
                    lading_item.as_ref(), atelier_gate));
        fn atelier_startup_run(atelier_work: &mut AtelierSession)
            -> Result<PreferenceStartupStatus, PreferenceRefusal> => {
            let (preference_status, mut depot_snapshot) =
                PreferenceContract::preference_startup_run(
                    &Preference, &mut atelier_work.atelier_preference)?;
            let diary_flag = Preference::preference_verbosity_read(&Preference,
                &atelier_work.atelier_preference);
            Diary::diary_verbosity_sync(&Diary, &mut atelier_work.atelier_diary, diary_flag);
            let atelier_folder = Preference::preference_media_read(&Preference,
                &atelier_work.atelier_preference);
            atelier_hold_run!(@probe atelier_work, atelier_folder);
            atelier_relay_run!(@startup atelier_work, &preference_status, &mut depot_snapshot);
            Foreman.foreman_summary_load(&mut atelier_work.atelier_foreman, depot_snapshot);
            Ok(preference_status) };
        fn atelier_notice_remove(atelier_work: &mut AtelierSession) -> Vec<PreferenceReadingNotice>
            => PreferenceContract::preference_notice_remove(
                &Preference, &mut atelier_work.atelier_preference);
        fn atelier_startup_send(atelier_work: &mut AtelierSession,
            preference_status: &PreferenceStartupStatus,
            atelier_gate: Option<&AtelierGate>) -> bool => {
            let atelier_status = hold::atelier_startup_send(
                atelier_work, preference_status, atelier_gate);
            if atelier_status && matches!(preference_status,
                PreferenceStartupStatus::PreferenceStartupAcceptance(_)) {
                atelier_relay_run!(@attach atelier_work, atelier_gate);
            }
            atelier_status };
        fn atelier_track_read(atelier_work: &AtelierSession, atelier_tab: [u8; 16])
            -> Result<AtelierTrackReading, AtelierRefusal> =>
            choice::atelier_read_run(atelier_work, atelier_tab);
        fn atelier_track_set(atelier_work: &mut AtelierSession, atelier_tab: [u8; 16],
            atelier_track_opening: u64, atelier_track_index: u32,
            atelier_track_selection: bool) -> Result<AtelierTrackAnswer, AtelierRefusal> =>
            choice::atelier_set_run(atelier_work, atelier_tab, atelier_track_opening,
                atelier_track_index, atelier_track_selection);
        fn atelier_track_reset(atelier_work: &mut AtelierSession, atelier_tab: [u8; 16],
            atelier_track_opening: u64) -> Result<AtelierTrackAnswer, AtelierRefusal> =>
            choice::atelier_reset_run(atelier_work, atelier_tab, atelier_track_opening);
        fn seismograph_start(atelier_work: &mut AtelierSession, seismograph_tab: [u8; 16],
            seismograph_lane: SeismographLane, atelier_gate: Option<&AtelierGate>) -> bool => {
            if seismograph_lane == SeismographLane::SeismographTreatedLane
                && QuireContract::quire_kind_read(&Quire, &atelier_work.atelier_quire,
                    seismograph_tab) != Some(QuireKind::QuireKindAudio) { return false; }
            let seismograph_source = AtelierEntrance.atelier_source_read(
                &atelier_work.atelier_rack.atelier_stall_list, seismograph_tab)
                .and_then(|(_, footage_tab)| footage_tab.footage_tab_facts.as_ref())
                .map(|(seismograph_path, footage_observation)|
                    SeismographContract::seismograph_source_build(&Seismograph,
                        seismograph_path.clone(), footage_observation));
            let seismograph_graph = (seismograph_lane == SeismographLane::SeismographTreatedLane)
                .then(|| SortieContract::sortie_preview_read(&Sortie,
                    &atelier_work.atelier_rack.atelier_sortie,
                    &atelier_work.atelier_rack.atelier_regimen,
                    &atelier_work.atelier_rack.atelier_itinerary, seismograph_tab).1);
            let seismograph_notice = atelier_work.seismograph_session.as_mut()
                .zip(seismograph_source).and_then(|(seismograph_part, seismograph_source)|
                SeismographContract::seismograph_start(&Seismograph, seismograph_part,
                    seismograph_tab, seismograph_lane, seismograph_source, seismograph_graph));
            seismograph_notice.map(|seismograph_notice| atelier_gate.map(|atelier_gate|
                AtelierEntrance.atelier_gate_send(atelier_gate,
                    AtelierNotice::SeismographWakeNotice(seismograph_notice)))).is_some() };
        fn atelier_channel_run(atelier_work: &mut AtelierSession, atelier_tab: [u8; 16],
            atelier_gesture: SortieGesture, atelier_gate: Option<&AtelierGate>)
            -> Result<SluiceRelaySummary, WeirReason> =>
            atelier_relay_run!(@channel atelier_work, atelier_tab, atelier_gesture, atelier_gate);
        fn roundsman_open(atelier_work: &mut AtelierSession, roundsman_folder: &str)
            -> Result<Option<RoundsmanReading>, RoundsmanDenial> => {
            let atelier_media = Preference::preference_media_read(&Preference,
                &atelier_work.atelier_preference);
            let atelier_folder = if roundsman_folder.is_empty() { atelier_media.as_str() }
                else { roundsman_folder };
            let atelier_part = atelier_work.atelier_roundsman.as_mut()
                .ok_or(RoundsmanDenial::RoundsmanDenialWorker)?;
            let atelier_result = Roundsman::roundsman_open(&Roundsman, atelier_part,
                atelier_folder);
            atelier_hold_run!(@capability atelier_work, atelier_part, atelier_media);
            atelier_result };
        fn roundsman_check(atelier_work: &mut AtelierSession, roundsman_folder: &str,
            atelier_gate: Option<&AtelierGate>) -> Result<(), RoundsmanDenial> => {
            let atelier_media = Preference::preference_media_read(&Preference,
                &atelier_work.atelier_preference);
            let atelier_folder = if roundsman_folder.is_empty() { atelier_media.as_str() }
                else { roundsman_folder };
            let atelier_part = atelier_work.atelier_roundsman.as_mut()
                .ok_or(RoundsmanDenial::RoundsmanDenialWorker)?;
            let atelier_result = Roundsman::roundsman_check(&Roundsman, atelier_part,
                atelier_folder);
            atelier_hold_run!(@capability atelier_work, atelier_part, atelier_media);
            hold::atelier_gate_publish(atelier_gate, &[AtelierNotice::RegimenWakeNotice]);
            atelier_result };
        fn preference_course_commit(atelier_work: &mut AtelierSession,
            atelier_gate: Option<&AtelierGate>)
            -> Result<PreferenceCommitReading, PreferenceRefusal> => {
            let atelier_relocation = Preference::preference_relocation_check(
                &Preference, &atelier_work.atelier_preference);
            if atelier_relocation && Chandler::chandler_running_check(
                &Chandler, &atelier_work.atelier_chandler)
            { return Err(PreferenceRefusal::PreferenceRefusalWork(String::new())); }
            let atelier_previous = Preference::preference_media_read(
                &Preference, &atelier_work.atelier_preference);
            let atelier_reading = PreferenceContract::preference_course_commit(
                &Preference, &mut atelier_work.atelier_preference)?;
            let atelier_folder = Preference::preference_media_read(
                &Preference, &atelier_work.atelier_preference);
            if atelier_folder != atelier_previous {
                atelier_hold_run!(@probe atelier_work, atelier_folder);
                hold::atelier_gate_publish(atelier_gate, &[AtelierNotice::RegimenWakeNotice]); }
            if atelier_relocation && matches!(atelier_reading.preference_commit_result,
                Some(PreferenceApplyResult::PreferenceApplyCompletion)) {
                atelier_relay_run!(@attach atelier_work, atelier_gate); }
            Ok(atelier_reading) };
    }
}
impl AtelierEntrance {
    atelier_hold_run! {
    fn atelier_source_read<'rack>(atelier_list: &'rack [([u8; 16], FootageSession)],
        atelier_tab: [u8; 16]) -> Option<(u64, &'rack FootageTab)> => {
        let footage_session = hold::atelier_stall_select(atelier_list, atelier_tab)?;
        let footage_opening = Footage.footage_opening_read(footage_session)?;
        Some((footage_opening, Footage.footage_tab_read(footage_session, footage_opening)?)) };
    fn atelier_kind_read(atelier_work: &AtelierSession, atelier_tab: [u8; 16]) -> bool =>
        Quire.quire_kind_read(&atelier_work.atelier_quire, atelier_tab)
            == Some(QuireKind::QuireKindDivision);
    fn atelier_rule_read(atelier_work: &AtelierSession, atelier_tab: [u8; 16])
        -> Result<(FormularyRule, FormularyRule), AtelierRefusal> => Formulary
        .formulary_rule_read(&atelier_work.atelier_rack.formulary_hold.formulary_session,
            atelier_tab).map_err(|_| AtelierRefusal::AtelierRefusalRule);
    fn atelier_selection_apply(atelier_work: &mut AtelierSession, atelier_tab: [u8; 16],
        footage_order: FootageSelectionOrder) -> Option<FootageSelectionReply> => Footage
        .footage_selection_apply(hold::atelier_stall_seek(&mut atelier_work.atelier_rack,
            atelier_tab)?, footage_order);
    fn atelier_draft_create(footage_part: &FootageTab) -> Option<CantleHistory> =>
        CantleEntrance.cantle_draft_create(hold::cantle_draft_build(footage_part)?).ok(); }
}
