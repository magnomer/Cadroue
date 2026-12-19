pub mod contract;
mod draft;
mod edit;
mod registry;
mod stream;

use alloc::{string::String, vec::Vec};

fn blueprint_span_read(blueprint_pattern: &str) -> Option<(&str, &'static str, Option<u32>)> {
    cadroue_application::wharf::WharfEntrance::wharf_span_read(blueprint_pattern)
}

fn blueprint_token_format(blueprint_token: &str, blueprint_count: Option<u32>) -> Option<String> {
    cadroue_application::wharf::WharfEntrance::wharf_token_format(blueprint_token, blueprint_count)
}

fn blueprint_rate_read(blueprint_content: &BlueprintContent) -> (Vec<String>, Vec<String>) {
    let blueprint_video = &blueprint_content.blueprint_content_video;
    let blueprint_audio = &blueprint_content.blueprint_content_audio;
    cadroue_application::wharf::WharfEntrance::wharf_rate_read(
        &blueprint_video.blueprint_video_encoder,
        &blueprint_audio.blueprint_audio_encoder,
    )
}

fn blueprint_format_read(blueprint_content: &BlueprintContent) -> (Vec<String>, Vec<String>, bool) {
    cadroue_application::wharf::WharfEntrance::wharf_format_read(
        &blueprint_content.blueprint_content_container,
        &blueprint_content.blueprint_content_extension,
    )
}

use crate::blueprint::contract::{BlueprintCaseInput, BlueprintContent};
use crate::blueprint::contract::{BlueprintContract, BlueprintDraftEdit, BlueprintReading};
use crate::blueprint::contract::{BlueprintReason, BlueprintVerdict};
use crate::formulary::FormularyEntrance;
use crate::formulary::contract::{FormularyEntry, FormularySession};
use crate::roundsman::RoundsmanEntrance as Roundsman;
use crate::roundsman::contract::{RoundsmanCaseDenial, RoundsmanCaseReading};
use crate::roundsman::contract::{RoundsmanCaseSettlement, RoundsmanCaseStream, RoundsmanContract};
use crate::roundsman::contract::{RoundsmanDrain, RoundsmanSession};

use draft::BlueprintDraft;
use registry::BlueprintRegistry;
pub struct BlueprintSession {
    blueprint_registry: BlueprintRegistry,
}
pub struct BlueprintEntrance;

impl BlueprintContract for BlueprintEntrance {
    fn session_create(&self, blueprint_identity: [u8; 16]) -> BlueprintSession {
        BlueprintSession {
            blueprint_registry: BlueprintRegistry::session_create(blueprint_identity),
        }
    }
    fn blueprint_draft_open(
        &self,
        blueprint: &mut BlueprintSession,
        formulary: &FormularySession,
        blueprint_tab: [u8; 16],
    ) -> Result<([u8; 16], BlueprintReading), BlueprintReason> {
        let formulary_entry = blueprint_source_read(formulary, blueprint_tab, None)?;
        let blueprint_id = formulary_entry.formulary_entry_identifier;
        let formulary_source = blueprint_source_read(formulary, blueprint_tab, Some(blueprint_id))?;
        draft::blueprint_draft_attach(
            &mut blueprint.blueprint_registry,
            blueprint_tab,
            formulary_entry,
            formulary_source,
        )
    }
    fn blueprint_draft_read(
        &self,
        blueprint: &BlueprintSession,
        formulary: &FormularySession,
        blueprint_key: [u8; 16],
    ) -> BlueprintVerdict {
        blueprint_draft_find(blueprint, formulary, blueprint_key)
            .map(|blueprint_draft| {
                BlueprintVerdict::VerdictAcceptance(draft::blueprint_reading_build(blueprint_draft))
            })
            .unwrap_or_else(BlueprintVerdict::VerdictRejection)
    }
    fn blueprint_revision_read(
        &self,
        blueprint: &BlueprintSession,
        formulary: &FormularySession,
        blueprint_key: [u8; 16],
    ) -> Result<u64, BlueprintReason> {
        blueprint_draft_find(blueprint, formulary, blueprint_key)
            .map(|blueprint_draft| blueprint_draft.blueprint_draft_revision)
    }
    fn blueprint_draft_update(
        &self,
        blueprint: &mut BlueprintSession,
        formulary: &FormularySession,
        roundsman: &mut RoundsmanSession,
        blueprint_key: [u8; 16],
        blueprint_edit: &BlueprintDraftEdit<'_>,
    ) -> BlueprintVerdict {
        if let Err(blueprint_reason) = blueprint_draft_find(blueprint, formulary, blueprint_key) {
            return BlueprintVerdict::VerdictRejection(blueprint_reason);
        }
        let blueprint_registry = &mut blueprint.blueprint_registry;
        match edit::blueprint_edit_run(blueprint_registry, blueprint_key, blueprint_edit) {
            Ok(blueprint_reading) => {
                Roundsman::roundsman_case_cancel(&Roundsman, roundsman, blueprint_key);
                BlueprintVerdict::VerdictAcceptance(blueprint_reading)
            }
            Err(blueprint_reason) => BlueprintVerdict::VerdictRejection(blueprint_reason),
        }
    }
    fn blueprint_draft_apply(
        &self,
        blueprint: &mut BlueprintSession,
        formulary: &mut FormularySession,
        roundsman: &mut RoundsmanSession,
        blueprint_key: [u8; 16],
    ) -> Result<(), BlueprintReason> {
        let blueprint_draft = blueprint_draft_find(blueprint, formulary, blueprint_key)?;
        let blueprint_tab = blueprint_draft.blueprint_draft_tab;
        let blueprint_id = blueprint_draft.blueprint_draft_identifier;
        let formulary_selection = blueprint_source_read(formulary, blueprint_tab, None)?;
        let formulary_source = blueprint_source_read(formulary, blueprint_tab, Some(blueprint_id))?;
        let blueprint_entry = draft::blueprint_apply_prepare(
            blueprint_draft,
            &formulary_selection,
            &formulary_source,
        )?;
        if blueprint_entry != formulary_selection {
            FormularyEntrance
                .formulary_draft_set(formulary, blueprint_tab, Some(blueprint_entry.clone()))
                .map_err(draft::blueprint_reason_convert)?;
        }
        Roundsman::roundsman_case_cancel(&Roundsman, roundsman, blueprint_key);
        draft::blueprint_selection_record(
            &mut blueprint.blueprint_registry,
            blueprint_key,
            blueprint_entry,
        )
    }
    fn blueprint_draft_close(
        &self,
        blueprint: &mut BlueprintSession,
        roundsman: &mut RoundsmanSession,
        blueprint_key: [u8; 16],
    ) -> (BlueprintVerdict, Option<RoundsmanDrain>) {
        let blueprint_registry = &mut blueprint.blueprint_registry;
        let blueprint_draft = blueprint_registry.blueprint_key_release(blueprint_key);
        let blueprint_drain = blueprint_draft
            .is_some()
            .then(|| Roundsman::roundsman_case_remove(&Roundsman, roundsman, &[blueprint_key]));
        (
            draft::blueprint_close_finish(blueprint_draft.as_ref()),
            blueprint_drain,
        )
    }
    fn blueprint_tab_release(
        &self,
        blueprint: &mut BlueprintSession,
        roundsman: &mut RoundsmanSession,
        blueprint_tab: [u8; 16],
    ) -> RoundsmanDrain {
        let blueprint_keys = blueprint
            .blueprint_registry
            .blueprint_tab_release(blueprint_tab);
        Roundsman::roundsman_case_remove(&Roundsman, roundsman, &blueprint_keys)
    }
    fn blueprint_case_start(
        &self,
        blueprint: &BlueprintSession,
        formulary: &FormularySession,
        roundsman: &mut RoundsmanSession,
        blueprint_case: BlueprintCaseInput<'_>,
    ) -> Result<(), RoundsmanCaseDenial> {
        let blueprint_key = blueprint_case.blueprint_case_key;
        let blueprint_draft = blueprint_draft_find(blueprint, formulary, blueprint_key)
            .map_err(|_| RoundsmanCaseDenial::RoundsmanCaseAbsence)?;
        let blueprint_order = draft::blueprint_order_build(blueprint_draft, blueprint_case);
        Roundsman::roundsman_case_start(&Roundsman, roundsman, blueprint_key, blueprint_order)
    }
    fn blueprint_case_read(
        &self,
        blueprint: &BlueprintSession,
        roundsman: &RoundsmanSession,
        blueprint_key: [u8; 16],
        blueprint_stream: RoundsmanCaseStream,
    ) -> Result<RoundsmanCaseReading, RoundsmanCaseDenial> {
        let blueprint_registry = &blueprint.blueprint_registry;
        let blueprint_flag = blueprint_registry.blueprint_key_check(blueprint_key);
        Roundsman::roundsman_case_read(
            &Roundsman,
            roundsman,
            blueprint_key,
            blueprint_flag,
            blueprint_stream,
        )
    }
    fn blueprint_case_finish(
        &self,
        blueprint: &mut BlueprintSession,
        formulary: &FormularySession,
        roundsman: &mut RoundsmanSession,
        blueprint_serial: u64,
    ) -> Option<RoundsmanCaseSettlement> {
        let blueprint_key =
            Roundsman::roundsman_case_find(&Roundsman, roundsman, blueprint_serial)?;
        let blueprint_current = blueprint_draft_find(blueprint, formulary, blueprint_key)
            .ok()
            .map(|blueprint_draft| blueprint_draft.blueprint_draft_revision);
        let blueprint_registry = &blueprint.blueprint_registry;
        let blueprint_flag = blueprint_registry.blueprint_key_check(blueprint_key);
        Roundsman::roundsman_case_finish(
            &Roundsman,
            roundsman,
            blueprint_serial,
            blueprint_key,
            blueprint_flag,
            blueprint_current,
        )
    }
}

fn blueprint_source_read(
    formulary: &FormularySession,
    blueprint_tab: [u8; 16],
    blueprint_id: Option<u64>,
) -> Result<FormularyEntry, BlueprintReason> {
    FormularyEntrance
        .formulary_source_read(formulary, blueprint_tab, blueprint_id)
        .map_err(draft::blueprint_reason_convert)
}

fn blueprint_draft_find<'session>(
    blueprint: &'session BlueprintSession,
    formulary: &FormularySession,
    blueprint_key: [u8; 16],
) -> Result<&'session BlueprintDraft, BlueprintReason> {
    let blueprint_draft = blueprint
        .blueprint_registry
        .blueprint_editor_read(blueprint_key)
        .ok_or(BlueprintReason::BlueprintReasonUnavailability)?;
    FormularyEntrance
        .formulary_admission_confirm(formulary, blueprint_draft.blueprint_draft_tab)
        .map_err(draft::blueprint_reason_convert)?;
    Ok(blueprint_draft)
}
