pub mod contract;
mod conversion;
mod inspector;
mod plan;
mod session;

use self::conversion::*;
use crate::{
    covey::{CoveyEntrance as Covey, contract::*},
    diorama::contract::*,
    itinerary::{ItineraryEntrance as Itinerary, contract::*},
    quire::{QuireEntrance as Quire, contract::*},
    regimen::{RegimenEntrance as Regimen, contract::*},
    salve::{SalveEntrance as Salve, contract::*},
    sortie::{SortieEntrance as Sortie, contract::*},
    watchman::{WatchmanEntrance as Watchman, contract::*},
    weir::{WeirEntrance as Weir, contract::*},
};
use alloc::{string::String, vec::Vec};
use cadroue_application::{
    diorama::contract::DioramaContract as DioramaUnit,
    spoor::contract::{SpoorContract, SpoorSeverity},
};

type DioramaResult<Item> = Result<Item, DioramaRefusal>;

pub struct DioramaSession {
    diorama_storage: cadroue_application::diorama::DioramaEntrance,
    diorama_spoor: cadroue_application::spoor::SpoorEntrance,
    diorama_state: session::DioramaState,
}

pub struct DioramaEntrance;

impl DioramaContract for DioramaEntrance {
    fn diorama_create(
        &self,
        diorama_storage: cadroue_application::diorama::DioramaEntrance,
        diorama_spoor: cadroue_application::spoor::SpoorEntrance,
    ) -> DioramaSession {
        DioramaSession {
            diorama_storage,
            diorama_spoor,
            diorama_state: session::DioramaState::default(),
        }
    }

    fn diorama_catalogue_load(&self, diorama: &mut DioramaSession) -> DioramaResult<DioramaStatus> {
        let (diorama_status, diorama_list) = diorama_catalogue_convert(
            DioramaUnit::diorama_catalogue_load(&diorama.diorama_storage),
        )?;
        session::diorama_catalogue_apply(&mut diorama.diorama_state, diorama_list);
        Ok(diorama_status)
    }

    fn diorama_startup_prepare(
        &self,
        diorama: &DioramaSession,
    ) -> DioramaResult<Option<DioramaLoadTicket>> {
        let diorama_startup = DioramaUnit::diorama_startup_load(&diorama.diorama_storage)
            .map_err(diorama_refusal_convert)?
            .map(diorama_scene_convert);
        plan::diorama_startup_prepare(diorama_startup)
    }

    fn diorama_startup_save(
        &self,
        diorama: &DioramaSession,
        diorama_snapshot: &DioramaSnapshot,
    ) -> DioramaResult<()> {
        let diorama_scene = plan::diorama_snapshot_read(&diorama.diorama_state, diorama_snapshot);
        DioramaUnit::diorama_startup_save(
            &diorama.diorama_storage,
            &diorama_scene_build(&diorama_scene),
        )
        .map_err(diorama_refusal_convert)
    }

    fn diorama_view_read(
        &self,
        diorama: &DioramaSession,
        diorama_view: &DioramaSnapshot,
    ) -> DioramaView {
        plan::diorama_view_read(&diorama.diorama_state, diorama_view)
    }

    fn diorama_load_prepare(
        &self,
        diorama: &DioramaSession,
        diorama_key: &str,
        diorama_flag: bool,
    ) -> DioramaResult<DioramaLoadStage> {
        plan::diorama_load_prepare(&diorama.diorama_state, diorama_key, diorama_flag)
    }

    fn diorama_scene_save(
        &self,
        diorama: &mut DioramaSession,
        diorama_view: &DioramaSnapshot,
        diorama_key: &str,
    ) -> DioramaResult<String> {
        let diorama_scene =
            plan::diorama_scene_read(&diorama.diorama_state, diorama_view, diorama_key);
        let diorama_name = DioramaUnit::diorama_scene_save(
            &diorama.diorama_storage,
            &diorama_scene_build(&diorama_scene),
            false,
        )
        .map_err(diorama_refusal_convert)?;
        diorama.diorama_state.diorama_selection = diorama_name.clone();
        diorama
            .diorama_state
            .diorama_entries
            .insert(diorama_name.clone(), diorama_scene);
        Ok(diorama_name)
    }

    fn diorama_load_apply(
        &self,
        diorama: &mut DioramaSession,
        quire: &mut QuireSession,
        sortie: &mut SortieSession,
        weir: &mut WeirSession,
        diorama_ticket: &DioramaLoadTicket,
    ) -> DioramaRestoreSummary {
        let diorama_outcome = diorama_scene_apply(
            diorama,
            quire,
            sortie,
            weir,
            &diorama_ticket.diorama_load_target,
            diorama_ticket.diorama_startup_flag,
        )
        .inspect_err(|diorama_reason| {
            SpoorContract::spoor_record(
                &diorama.diorama_spoor,
                SpoorSeverity::SpoorSeverityCaution,
                "Scene apply failed; keeping the current window",
                Some(diorama_reason.as_str()),
            );
        });
        session::diorama_restore_finish(
            &mut diorama.diorama_state,
            &diorama_ticket.diorama_load_name,
            diorama_outcome,
            Quire.quire_titles_read(quire),
        )
    }

    fn diorama_scene_delete(
        &self,
        diorama: &mut DioramaSession,
        diorama_key: &str,
    ) -> DioramaResult<bool> {
        let diorama_flag = DioramaUnit::diorama_scene_delete(&diorama.diorama_storage, diorama_key)
            .map_err(diorama_refusal_convert)?;
        if diorama_flag {
            session::diorama_scene_remove(&mut diorama.diorama_state, diorama_key);
        }
        Ok(diorama_flag)
    }

    fn diorama_file_export(
        &self,
        diorama: &DioramaSession,
        diorama_input: &DioramaExportInput,
    ) -> DioramaResult<()> {
        let diorama_name = diorama_input.diorama_name.trim();
        let diorama_found = session::diorama_scene_find(&diorama.diorama_state, diorama_name);
        let diorama_doc =
            diorama_scene_build(&plan::diorama_export_select(diorama_name, diorama_found)?);
        DioramaUnit::diorama_file_export(
            &diorama.diorama_storage,
            &diorama_input.diorama_path,
            &diorama_doc,
        )
        .map_err(diorama_refusal_convert)
    }

    fn diorama_file_import(
        &self,
        diorama: &mut DioramaSession,
        diorama_order: &DioramaImportOrder,
    ) -> DioramaResult<String> {
        let mut diorama_doc = DioramaUnit::diorama_file_import(
            &diorama.diorama_storage,
            &diorama_order.diorama_path,
            &diorama_order.diorama_stem,
            &diorama_order.diorama_fallback,
        )
        .map_err(diorama_refusal_convert)?;
        diorama_doc.diorama_name =
            session::diorama_name_create(&diorama.diorama_state, &diorama_doc.diorama_name);
        let diorama_name =
            DioramaUnit::diorama_scene_save(&diorama.diorama_storage, &diorama_doc, true)
                .map_err(diorama_refusal_convert)?;
        diorama
            .diorama_state
            .diorama_entries
            .insert(diorama_name.clone(), diorama_scene_convert(diorama_doc));
        Ok(diorama_name)
    }

    fn diorama_inspector_read(
        &self,
        (diorama_id, diorama_kind): ([u8; 16], QuireKind),
        regimen_session: &RegimenSession,
        itinerary_session: &ItinerarySession,
        salve_session: Option<&SalveSession>,
        watchman_session: Option<&WatchmanSession>,
        covey_session: &CoveySession,
    ) -> Option<DioramaInspector> {
        use QuireKind::*;
        let mut diorama_inspector = DioramaInspector::default();
        match diorama_kind {
            QuireKindEdit => {
                let (diorama_edit, diorama_color) =
                    Regimen.regimen_retention_read(regimen_session, diorama_id);
                if diorama_edit.is_none() && diorama_color.is_none() {
                    return None;
                }
                diorama_inspector.diorama_inspector_edit = diorama_edit;
                diorama_inspector.diorama_inspector_color = diorama_color;
            }
            QuireKindAudio => {
                let diorama_audio =
                    Itinerary.itinerary_retention_read(itinerary_session, diorama_id);
                if diorama_audio.itinerary_retention_stage.is_empty()
                    && diorama_audio.itinerary_retention_skip.is_none()
                    && diorama_audio.itinerary_retention_order.is_empty()
                {
                    return None;
                }
                diorama_inspector.diorama_inspector_audio = Some(diorama_audio);
            }
            QuireKindFix => {
                diorama_inspector.diorama_inspector_fix =
                    Some(Salve.salve_persistence_read(salve_session?, diorama_id)?);
            }
            QuireKindDivision => {
                diorama_inspector.diorama_inspector_detector =
                    Some(Watchman.watchman_persistence_read(watchman_session?, diorama_id));
            }
            QuireKindMerger => {
                diorama_inspector.diorama_inspector_group = Some(CoveyContract::covey_plan_read(
                    &Covey,
                    covey_session,
                    diorama_id,
                ));
            }
            QuireKindConversion | QuireKindChannel | QuireKindBatch => return None,
        }
        Some(diorama_inspector)
    }

    fn diorama_inspector_apply(
        &self,
        diorama_plan: &DioramaTabPlan,
        regimen_session: &mut RegimenSession,
        itinerary_session: &mut ItinerarySession,
        salve_session: Option<&mut SalveSession>,
        watchman_session: Option<&mut WatchmanSession>,
        covey_session: &mut CoveySession,
    ) {
        use QuireKind::*;
        let Some(diorama_inspector) = diorama_plan.diorama_plan_inspector.as_ref() else {
            return;
        };
        let diorama_id = diorama_plan.diorama_plan_layout.diorama_tab_id;
        match diorama_plan.diorama_plan_layout.diorama_tab_kind {
            QuireKindEdit
                if diorama_inspector.diorama_inspector_edit.is_some()
                    || diorama_inspector.diorama_inspector_color.is_some() =>
            {
                Regimen.regimen_retention_write(
                    regimen_session,
                    diorama_id,
                    diorama_inspector.diorama_inspector_edit,
                    diorama_inspector.diorama_inspector_color.clone(),
                );
            }
            QuireKindAudio
                if let Some(diorama_audio) = &diorama_inspector.diorama_inspector_audio =>
            {
                Itinerary.itinerary_retention_write(
                    itinerary_session,
                    diorama_id,
                    diorama_audio.clone(),
                );
            }
            QuireKindFix
                if let (Some(salve_session), Some(diorama_fix)) =
                    (salve_session, &diorama_inspector.diorama_inspector_fix) =>
            {
                Salve.salve_persistence_write(salve_session, diorama_id, diorama_fix.clone());
            }
            QuireKindDivision
                if let (Some(watchman_session), Some(diorama_detector)) = (
                    watchman_session,
                    &diorama_inspector.diorama_inspector_detector,
                ) =>
            {
                Watchman.watchman_persistence_write(
                    watchman_session,
                    diorama_id,
                    diorama_detector.clone(),
                );
            }
            QuireKindMerger
                if let Some(diorama_group) = diorama_inspector.diorama_inspector_group =>
            {
                CoveyContract::covey_plan_write(&Covey, covey_session, diorama_id, diorama_group);
            }
            _ => {}
        }
    }
}

fn diorama_scene_apply(
    diorama: &mut DioramaSession,
    quire: &mut QuireSession,
    sortie: &mut SortieSession,
    weir: &mut WeirSession,
    diorama_doc: &DioramaDocument,
    diorama_startup_flag: bool,
) -> Result<Vec<DioramaTabPlan>, String> {
    let (quire_seeds, diorama_tabs) = plan::diorama_seeds_build(diorama_doc, diorama_startup_flag);
    let mut quire_candidate = quire.clone();
    let diorama_tab_ids = Quire
        .quire_tab_restore(
            &mut quire_candidate,
            &quire_seeds,
            diorama_doc.diorama_tab_index,
        )
        .map_err(|_| String::from("tab creation unavailable"))?;
    if let Err(diorama_reason) = diorama_route_apply(
        &quire_candidate,
        (sortie, weir),
        (&diorama_tab_ids, &diorama_tabs),
    ) {
        for &diorama_id in &diorama_tab_ids {
            SortieContract::sortie_tab_clear(&Sortie, sortie, diorama_id);
            WeirContract::weir_tab_clear(&Weir, weir, diorama_id);
        }
        return Err(diorama_reason);
    }
    for (_, diorama_id) in Quire.quire_tab_clear(quire) {
        diorama.diorama_state.diorama_tabs.remove(&diorama_id);
    }
    *quire = quire_candidate;
    SpoorContract::spoor_record(
        &diorama.diorama_spoor,
        SpoorSeverity::SpoorSeverityInfo,
        "All tabs closed",
        None,
    );
    Ok(plan::diorama_tabs_build(
        &mut diorama.diorama_state.diorama_tabs,
        &diorama_tab_ids,
        &diorama_tabs,
    ))
}

fn diorama_route_apply(
    quire: &QuireSession,
    (sortie, weir): (&mut SortieSession, &mut WeirSession),
    (diorama_tab_ids, diorama_tabs): (&[[u8; 16]], &[DioramaTab]),
) -> Result<(), String> {
    for (&diorama_id, diorama_tab) in diorama_tab_ids.iter().zip(diorama_tabs) {
        let sortie_target =
            plan::diorama_relay_resolve(diorama_tab.diorama_tab_relay, diorama_tab_ids)?;
        if sortie_target != SortieTarget::SortieTargetAbsence {
            SortieContract::sortie_target_select(&Sortie, sortie, quire, diorama_id, sortie_target)
                .map_err(|_| String::from("relay target refused"))?;
        }
        if diorama_tab.diorama_tab_entry.diorama_auto_relay {
            SortieContract::sortie_automation_set(&Sortie, sortie, quire, diorama_id, true)
                .map_err(|_| String::from("automatic relay refused"))?;
        }
        if diorama_tab.diorama_tab_kind == QuireKind::QuireKindChannel
            && !diorama_tab.diorama_tab_entry.diorama_rule_list.is_empty()
        {
            let weir_rules =
                plan::diorama_rules_resolve(diorama_tab, diorama_tab_ids, diorama_tabs)?;
            WeirContract::weir_rule_replace(&Weir, weir, diorama_id, weir_rules)
                .map_err(|_| String::from("funnel rule restore refused"))?;
        }
    }
    Ok(())
}
