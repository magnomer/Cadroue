pub mod contract;
mod conversion;
mod course;
mod edit;
mod session;

use alloc::vec::Vec;
use cadroue_application::formulary::contract::FormularyContract as _;

use self::conversion::{
    formulary_entries_convert, formulary_entries_sync, formulary_entry_convert,
    formulary_record_convert, formulary_records_convert, formulary_refusal_convert,
    formulary_rules_convert, formulary_streams_read,
};
use crate::formulary::contract::{
    FormularyContract, FormularyEntry, FormularyGesture, FormularyMode, FormularyPlacement,
    FormularyReading, FormularyReason, FormularyRefusal, FormularyRule, FormularyTarget,
    FormularyVerdict,
};

pub struct FormularySession {
    formulary_storage: cadroue_application::formulary::FormularyEntrance,
    formulary_state: session::FormularyState,
}

pub struct FormularyEntrance;

impl FormularyEntrance {
    pub(crate) fn formulary_admission_confirm(
        &self,
        formulary_session: &FormularySession,
        formulary_tab: [u8; 16],
    ) -> Result<(), FormularyRefusal> {
        session::formulary_admission_read(&formulary_session.formulary_state, formulary_tab)
    }

    pub(crate) fn formulary_source_read(
        &self,
        formulary_session: &FormularySession,
        formulary_tab: [u8; 16],
        formulary_identity: Option<u64>,
    ) -> Result<FormularyEntry, FormularyRefusal> {
        course::formulary_source_resolve(
            &formulary_session.formulary_state,
            formulary_tab,
            formulary_identity,
        )
    }

    pub(crate) fn formulary_selection_read(
        &self,
        formulary_session: &FormularySession,
        formulary_tab: [u8; 16],
    ) -> Result<FormularyEntry, FormularyRefusal> {
        course::formulary_selection_resolve(&formulary_session.formulary_state, formulary_tab)
    }

    pub(crate) fn formulary_rule_read(
        &self,
        formulary_session: &FormularySession,
        formulary_tab: [u8; 16],
    ) -> Result<(FormularyRule, FormularyRule), FormularyRefusal> {
        let formulary_entry =
            course::formulary_selection_resolve(&formulary_session.formulary_state, formulary_tab)?;
        let (formulary_video, formulary_audio) = formulary_streams_read(&formulary_entry);
        Ok(formulary_rules_convert(
            formulary_session.formulary_storage.formulary_rule_read(
                &formulary_video.formulary_stream_selection,
                &formulary_video.formulary_stream_mode,
            ),
            formulary_session.formulary_storage.formulary_rule_read(
                &formulary_audio.formulary_stream_selection,
                &formulary_audio.formulary_stream_mode,
            ),
        ))
    }

    pub(crate) fn formulary_draft_set(
        &self,
        formulary_session: &mut FormularySession,
        formulary_tab: [u8; 16],
        formulary_draft: Option<FormularyEntry>,
    ) -> Result<FormularyReading, FormularyRefusal> {
        let formulary_state = &mut formulary_session.formulary_state;
        course::formulary_draft_apply(formulary_state, formulary_tab, formulary_draft)
    }

    fn formulary_collection_persist(
        &self,
        formulary_session: &mut FormularySession,
        formulary_identity: [u8; 16],
        formulary_plan: Result<(Vec<FormularyEntry>, Option<u64>, Option<u64>), FormularyReason>,
    ) -> Result<FormularyVerdict, FormularyRefusal> {
        let (formulary_entries, formulary_removed_id, formulary_selection_id) = match formulary_plan
        {
            Ok(formulary_outcome) => formulary_outcome,
            Err(formulary_reason) => {
                return Ok(FormularyVerdict::FormularyRejection(formulary_reason));
            }
        };
        let formulary_storage = &formulary_session.formulary_storage;
        let formulary_store_path = formulary_storage
            .formulary_path_resolve()
            .map_err(formulary_refusal_convert)?;
        let formulary_state = &mut formulary_session.formulary_state;
        let formulary_baseline = formulary_records_convert(&formulary_state.formulary_baseline);
        let formulary_local_entries = formulary_records_convert(&formulary_entries);
        let formulary_saved_entries = formulary_storage
            .formulary_collection_save(
                &formulary_store_path,
                &formulary_baseline,
                &formulary_local_entries,
            )
            .map_err(formulary_refusal_convert)?;
        let formulary_result =
            formulary_entries_sync(formulary_state, &formulary_entries, formulary_saved_entries)?;
        edit::formulary_collection_commit(
            formulary_state,
            formulary_identity,
            formulary_result,
            formulary_removed_id,
            formulary_selection_id,
        )
    }
}

impl FormularyContract for FormularyEntrance {
    fn formulary_create(
        &self,
        formulary_storage: cadroue_application::formulary::FormularyEntrance,
    ) -> FormularySession {
        FormularySession {
            formulary_storage,
            formulary_state: session::formulary_state_create(),
        }
    }

    fn formulary_catalogue_load(
        &self,
        formulary_session: &mut FormularySession,
    ) -> Result<(), FormularyRefusal> {
        let formulary_storage = &formulary_session.formulary_storage;
        let formulary_defaults =
            formulary_entries_convert(formulary_storage.formulary_default_read());
        let formulary_result = formulary_storage
            .formulary_path_resolve()
            .and_then(|formulary_store_path| {
                formulary_storage.formulary_collection_load(&formulary_store_path)
            })
            .map(formulary_entries_convert)
            .map_err(formulary_refusal_convert);
        let formulary_state = &mut formulary_session.formulary_state;
        course::formulary_catalogue_apply(formulary_state, formulary_defaults, formulary_result)
    }

    fn formulary_tab_attach(
        &self,
        formulary_session: &mut FormularySession,
        formulary_identity: [u8; 16],
        formulary_default: Option<&str>,
        formulary_mode: FormularyMode,
    ) -> Result<FormularyReading, FormularyRefusal> {
        let formulary_state = &mut formulary_session.formulary_state;
        course::formulary_tab_open(
            formulary_state,
            formulary_identity,
            formulary_default,
            formulary_mode,
        )?;
        course::formulary_reading_build(formulary_state, formulary_identity)
    }

    fn formulary_catalogue_read(
        &self,
        formulary_session: &FormularySession,
        formulary_identity: [u8; 16],
    ) -> Result<FormularyReading, FormularyRefusal> {
        let formulary_state = &formulary_session.formulary_state;
        session::formulary_scope_check(formulary_state, formulary_identity)?;
        course::formulary_reading_build(formulary_state, formulary_identity)
    }

    fn formulary_tab_select(
        &self,
        formulary_session: &mut FormularySession,
        formulary_identity: [u8; 16],
        formulary_target: FormularyTarget<'_>,
    ) -> Result<FormularyVerdict, FormularyRefusal> {
        let formulary_state = &mut formulary_session.formulary_state;
        session::formulary_scope_check(formulary_state, formulary_identity)?;
        course::formulary_select_apply(formulary_state, formulary_identity, formulary_target)
    }

    fn formulary_preset_create(
        &self,
        formulary_session: &mut FormularySession,
        formulary_identity: [u8; 16],
    ) -> Result<FormularyVerdict, FormularyRefusal> {
        let formulary_state = &mut formulary_session.formulary_state;
        edit::formulary_write_check(formulary_state, formulary_identity)?;
        let formulary_source =
            course::formulary_entry_resolve(formulary_state, formulary_identity, None)?;
        let formulary_occupants = session::formulary_occupants_read(formulary_state);
        let formulary_unit_entry = formulary_record_convert(&formulary_source);
        let Some(formulary_duplicate) = formulary_session
            .formulary_storage
            .formulary_copy_create(
                &formulary_source.formulary_entry_name,
                &formulary_occupants,
                Some(&formulary_unit_entry),
            )
            .map_err(formulary_refusal_convert)?
            .map(formulary_entry_convert)
        else {
            return Ok(FormularyVerdict::FormularyRejection(
                FormularyReason::FormularyReasonAbsence,
            ));
        };
        let (formulary_new_id, formulary_entries) =
            edit::formulary_entry_add(formulary_state, formulary_duplicate)?;
        self.formulary_collection_persist(
            formulary_session,
            formulary_identity,
            Ok((formulary_entries, None, Some(formulary_new_id))),
        )
    }

    fn formulary_preset_delete(
        &self,
        formulary_session: &mut FormularySession,
        formulary_identity: [u8; 16],
        formulary_target: FormularyTarget<'_>,
    ) -> Result<FormularyVerdict, FormularyRefusal> {
        let formulary_state = &formulary_session.formulary_state;
        edit::formulary_write_check(formulary_state, formulary_identity)?;
        let formulary_plan = edit::formulary_delete_prepare(formulary_state, formulary_target);
        self.formulary_collection_persist(formulary_session, formulary_identity, formulary_plan)
    }

    fn formulary_preset_update(
        &self,
        formulary_session: &mut FormularySession,
        formulary_identity: [u8; 16],
        formulary_target: FormularyTarget<'_>,
        formulary_name: &str,
    ) -> Result<FormularyVerdict, FormularyRefusal> {
        let formulary_state = &formulary_session.formulary_state;
        edit::formulary_write_check(formulary_state, formulary_identity)?;
        let formulary_plan =
            edit::formulary_rename_prepare(formulary_state, formulary_target, formulary_name);
        self.formulary_collection_persist(formulary_session, formulary_identity, formulary_plan)
    }

    fn formulary_order_move(
        &self,
        formulary_session: &mut FormularySession,
        formulary_identity: [u8; 16],
        formulary_target: FormularyTarget<'_>,
        formulary_placement: FormularyPlacement<'_>,
        formulary_order: &[u64],
    ) -> Result<FormularyVerdict, FormularyRefusal> {
        let formulary_state = &formulary_session.formulary_state;
        edit::formulary_write_check(formulary_state, formulary_identity)?;
        let formulary_plan = edit::formulary_order_apply(
            formulary_state,
            formulary_target,
            formulary_placement,
            formulary_order,
        );
        self.formulary_collection_persist(formulary_session, formulary_identity, formulary_plan)
    }

    fn formulary_card_apply(
        &self,
        formulary_session: &mut FormularySession,
        formulary_identity: [u8; 16],
        formulary_target: u64,
        formulary_gesture: FormularyGesture,
    ) -> Result<FormularyVerdict, FormularyRefusal> {
        match formulary_gesture {
            FormularyGesture::FormularySaveGesture => {
                let formulary_state = &formulary_session.formulary_state;
                edit::formulary_write_check(formulary_state, formulary_identity)?;
                let formulary_plan = edit::formulary_save_prepare(
                    formulary_state,
                    formulary_identity,
                    formulary_target,
                )?
                .map(|formulary_entries| (formulary_entries, None, Some(formulary_target)));
                self.formulary_collection_persist(
                    formulary_session,
                    formulary_identity,
                    formulary_plan,
                )
            }
            FormularyGesture::FormularyResetGesture => {
                let formulary_state = &mut formulary_session.formulary_state;
                session::formulary_admission_read(formulary_state, formulary_identity)?;
                edit::formulary_reset_apply(formulary_state, formulary_identity, formulary_target)
            }
        }
    }

    fn formulary_preset_import(
        &self,
        formulary_session: &mut FormularySession,
        formulary_identity: [u8; 16],
        formulary_path: &str,
    ) -> Result<FormularyVerdict, FormularyRefusal> {
        let formulary_state = &mut formulary_session.formulary_state;
        edit::formulary_write_check(formulary_state, formulary_identity)?;
        let formulary_occupants = session::formulary_occupants_read(formulary_state);
        let formulary_entry = formulary_session
            .formulary_storage
            .formulary_preset_import(formulary_path, &formulary_occupants)
            .map(formulary_entry_convert)
            .map_err(formulary_refusal_convert)?;
        let (formulary_imported_id, formulary_entries) =
            edit::formulary_entry_add(formulary_state, formulary_entry)?;
        self.formulary_collection_persist(
            formulary_session,
            formulary_identity,
            Ok((formulary_entries, None, Some(formulary_imported_id))),
        )
    }

    fn formulary_preset_export(
        &self,
        formulary_session: &FormularySession,
        formulary_identity: [u8; 16],
        formulary_target: u64,
        formulary_path: &str,
    ) -> Result<FormularyVerdict, FormularyRefusal> {
        let formulary_state = &formulary_session.formulary_state;
        session::formulary_admission_read(formulary_state, formulary_identity)?;
        if let Some(formulary_halt) = course::formulary_selection_check(
            formulary_state,
            formulary_identity,
            formulary_target,
        )? {
            return Ok(formulary_halt);
        }
        let formulary_entry =
            course::formulary_entry_resolve(formulary_state, formulary_identity, None)?;
        let formulary_unit_entry = formulary_record_convert(&formulary_entry);
        formulary_session
            .formulary_storage
            .formulary_preset_export(formulary_path, &formulary_unit_entry)
            .map_err(formulary_refusal_convert)?;
        Ok(FormularyVerdict::FormularyAcceptance(
            course::formulary_reading_build(formulary_state, formulary_identity)?,
        ))
    }

    fn formulary_tab_release(
        &self,
        formulary_session: &mut FormularySession,
        formulary_identity: [u8; 16],
    ) {
        session::formulary_tab_close(&mut formulary_session.formulary_state, formulary_identity);
    }
}
