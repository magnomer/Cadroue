pub mod contract;

use alloc::vec::Vec;

use cadroue_application::accord::contract::{
    AccordCommand, AccordContract as AccordUnit, AccordEntry, AccordRefusal, AccordScope,
};

use crate::concordance::contract::{
    ConcordanceCommand, ConcordanceContract, ConcordanceEntry, ConcordanceRefusal, ConcordanceScope,
};

pub struct ConcordanceSession {
    concordance_accord: cadroue_application::accord::AccordEntrance,
    concordance_snapshot: Vec<ConcordanceEntry>,
    concordance_draft: Option<Vec<ConcordanceEntry>>,
}

pub struct ConcordanceEntrance;

impl ConcordanceContract for ConcordanceEntrance {
    fn concordance_create(
        &self,
        concordance_accord: cadroue_application::accord::AccordEntrance,
    ) -> ConcordanceSession {
        let concordance_list = AccordUnit::accord_store_load(&concordance_accord)
            .unwrap_or_else(|_| AccordUnit::accord_default_read(&concordance_accord));
        ConcordanceSession {
            concordance_accord,
            concordance_snapshot: concordance_entries_convert(concordance_list),
            concordance_draft: None,
        }
    }

    fn concordance_course_start(
        &self,
        concordance_session: &mut ConcordanceSession,
    ) -> Result<bool, ConcordanceRefusal> {
        if concordance_session.concordance_draft.is_some() {
            return Ok(false);
        }
        let concordance_list =
            AccordUnit::accord_store_load(&concordance_session.concordance_accord)
                .map_err(concordance_refusal_convert)?;
        let concordance_entries = concordance_entries_convert(concordance_list);
        concordance_session.concordance_snapshot = concordance_entries.clone();
        concordance_session.concordance_draft = Some(concordance_entries);
        Ok(true)
    }

    fn concordance_snapshot_read(
        &self,
        concordance_session: &ConcordanceSession,
    ) -> Vec<ConcordanceEntry> {
        concordance_session.concordance_snapshot.clone()
    }

    fn concordance_draft_read(
        &self,
        concordance_session: &ConcordanceSession,
    ) -> Result<Vec<ConcordanceEntry>, ConcordanceRefusal> {
        concordance_session
            .concordance_draft
            .clone()
            .ok_or(ConcordanceRefusal::ConcordanceAbsenceRefusal)
    }

    fn concordance_binding_set(
        &self,
        concordance_session: &mut ConcordanceSession,
        concordance_command: ConcordanceCommand,
        concordance_gesture: &str,
    ) -> Result<Vec<ConcordanceEntry>, ConcordanceRefusal> {
        let concordance_draft = concordance_session
            .concordance_draft
            .as_deref()
            .ok_or(ConcordanceRefusal::ConcordanceAbsenceRefusal)?;
        let accord_entries = concordance_entries_build(concordance_draft);
        let accord_list = AccordUnit::accord_binding_set(
            &concordance_session.concordance_accord,
            &accord_entries,
            concordance_action_build(concordance_command),
            concordance_gesture,
        );
        let concordance_list = concordance_entries_convert(accord_list);
        concordance_session.concordance_draft = Some(concordance_list.clone());
        Ok(concordance_list)
    }

    fn concordance_default_apply(
        &self,
        concordance_session: &mut ConcordanceSession,
    ) -> Result<Vec<ConcordanceEntry>, ConcordanceRefusal> {
        if concordance_session.concordance_draft.is_none() {
            return Err(ConcordanceRefusal::ConcordanceAbsenceRefusal);
        }
        let accord_defaults =
            AccordUnit::accord_default_read(&concordance_session.concordance_accord);
        let concordance_defaults = concordance_entries_convert(accord_defaults);
        concordance_session.concordance_draft = Some(concordance_defaults.clone());
        Ok(concordance_defaults)
    }

    fn concordance_course_commit(
        &self,
        concordance_session: &mut ConcordanceSession,
    ) -> Result<Vec<ConcordanceEntry>, ConcordanceRefusal> {
        let concordance_draft = concordance_session
            .concordance_draft
            .as_deref()
            .ok_or(ConcordanceRefusal::ConcordanceAbsenceRefusal)?;
        let accord_baseline = concordance_entries_build(&concordance_session.concordance_snapshot);
        let accord_draft = concordance_entries_build(concordance_draft);
        let accord_result = AccordUnit::accord_store_save(
            &concordance_session.concordance_accord,
            &accord_baseline,
            &accord_draft,
        )
        .map_err(concordance_refusal_convert)?;
        let concordance_result = concordance_entries_convert(accord_result);
        concordance_session.concordance_snapshot = concordance_result.clone();
        concordance_session.concordance_draft = Some(concordance_result.clone());
        Ok(concordance_result)
    }

    fn concordance_course_cancel(
        &self,
        concordance_session: &mut ConcordanceSession,
    ) -> Result<(), ConcordanceRefusal> {
        concordance_session
            .concordance_draft
            .take()
            .map(|_| ())
            .ok_or(ConcordanceRefusal::ConcordanceAbsenceRefusal)
    }

    fn concordance_course_close(&self, concordance_session: &mut ConcordanceSession) -> bool {
        concordance_session.concordance_draft.take().is_some()
    }
}

fn concordance_scope_convert(accord_scope: AccordScope) -> ConcordanceScope {
    match accord_scope {
        AccordScope::AccordGlobalScope => ConcordanceScope::ConcordanceGlobalScope,
        AccordScope::AccordTabScope => ConcordanceScope::ConcordanceTabScope,
        AccordScope::AccordPlaybackScope => ConcordanceScope::ConcordancePlaybackScope,
        AccordScope::AccordDivisionScope => ConcordanceScope::ConcordanceDivisionScope,
    }
}

fn concordance_scope_build(concordance_scope: ConcordanceScope) -> AccordScope {
    match concordance_scope {
        ConcordanceScope::ConcordanceGlobalScope => AccordScope::AccordGlobalScope,
        ConcordanceScope::ConcordanceTabScope => AccordScope::AccordTabScope,
        ConcordanceScope::ConcordancePlaybackScope => AccordScope::AccordPlaybackScope,
        ConcordanceScope::ConcordanceDivisionScope => AccordScope::AccordDivisionScope,
    }
}

fn concordance_action_convert(accord_command: AccordCommand) -> ConcordanceCommand {
    match accord_command {
        AccordCommand::AccordGuideAction => ConcordanceCommand::ConcordanceGuideAction,
        AccordCommand::AccordToggleAction => ConcordanceCommand::ConcordanceToggleAction,
        AccordCommand::AccordClearanceAction => ConcordanceCommand::ConcordanceClearanceAction,
        AccordCommand::AccordReversalAction => ConcordanceCommand::ConcordanceReversalAction,
        AccordCommand::AccordRestorationAction => ConcordanceCommand::ConcordanceRestorationAction,
        AccordCommand::AccordReleaseAction => ConcordanceCommand::ConcordanceReleaseAction,
        AccordCommand::AccordEnlargementAction => ConcordanceCommand::ConcordanceEnlargementAction,
        AccordCommand::AccordReductionAction => ConcordanceCommand::ConcordanceReductionAction,
        AccordCommand::AccordPreviousAction => ConcordanceCommand::ConcordancePreviousAction,
        AccordCommand::AccordNearestAction => ConcordanceCommand::ConcordanceNearestAction,
        AccordCommand::AccordNextAction => ConcordanceCommand::ConcordanceNextAction,
        AccordCommand::AccordAdditionAction => ConcordanceCommand::ConcordanceAdditionAction,
        AccordCommand::AccordOriginAction => ConcordanceCommand::ConcordanceOriginAction,
        AccordCommand::AccordDivisionAction => ConcordanceCommand::ConcordanceDivisionAction,
        AccordCommand::AccordEndAction => ConcordanceCommand::ConcordanceEndAction,
        AccordCommand::AccordDeletionAction => ConcordanceCommand::ConcordanceDeletionAction,
        AccordCommand::AccordTitleAction => ConcordanceCommand::ConcordanceTitleAction,
    }
}

fn concordance_action_build(concordance_command: ConcordanceCommand) -> AccordCommand {
    match concordance_command {
        ConcordanceCommand::ConcordanceGuideAction => AccordCommand::AccordGuideAction,
        ConcordanceCommand::ConcordanceToggleAction => AccordCommand::AccordToggleAction,
        ConcordanceCommand::ConcordanceClearanceAction => AccordCommand::AccordClearanceAction,
        ConcordanceCommand::ConcordanceReversalAction => AccordCommand::AccordReversalAction,
        ConcordanceCommand::ConcordanceRestorationAction => AccordCommand::AccordRestorationAction,
        ConcordanceCommand::ConcordanceReleaseAction => AccordCommand::AccordReleaseAction,
        ConcordanceCommand::ConcordanceEnlargementAction => AccordCommand::AccordEnlargementAction,
        ConcordanceCommand::ConcordanceReductionAction => AccordCommand::AccordReductionAction,
        ConcordanceCommand::ConcordancePreviousAction => AccordCommand::AccordPreviousAction,
        ConcordanceCommand::ConcordanceNearestAction => AccordCommand::AccordNearestAction,
        ConcordanceCommand::ConcordanceNextAction => AccordCommand::AccordNextAction,
        ConcordanceCommand::ConcordanceAdditionAction => AccordCommand::AccordAdditionAction,
        ConcordanceCommand::ConcordanceOriginAction => AccordCommand::AccordOriginAction,
        ConcordanceCommand::ConcordanceDivisionAction => AccordCommand::AccordDivisionAction,
        ConcordanceCommand::ConcordanceEndAction => AccordCommand::AccordEndAction,
        ConcordanceCommand::ConcordanceDeletionAction => AccordCommand::AccordDeletionAction,
        ConcordanceCommand::ConcordanceTitleAction => AccordCommand::AccordTitleAction,
    }
}

fn concordance_entries_convert(accord_entries: Vec<AccordEntry>) -> Vec<ConcordanceEntry> {
    accord_entries
        .into_iter()
        .map(|accord_entry| ConcordanceEntry {
            concordance_command: concordance_action_convert(accord_entry.accord_command),
            concordance_scope: concordance_scope_convert(accord_entry.accord_scope),
            concordance_gesture: accord_entry.accord_gesture,
        })
        .collect()
}

fn concordance_entries_build(concordance_entries: &[ConcordanceEntry]) -> Vec<AccordEntry> {
    concordance_entries
        .iter()
        .map(|concordance_entry| AccordEntry {
            accord_command: concordance_action_build(concordance_entry.concordance_command),
            accord_scope: concordance_scope_build(concordance_entry.concordance_scope),
            accord_gesture: concordance_entry.concordance_gesture.clone(),
        })
        .collect()
}

fn concordance_refusal_convert(accord_refusal: AccordRefusal) -> ConcordanceRefusal {
    match accord_refusal {
        AccordRefusal::AccordReadRefusal(accord_detail) => {
            ConcordanceRefusal::ConcordanceReadRefusal(accord_detail)
        }
        AccordRefusal::AccordWriteRefusal(accord_detail) => {
            ConcordanceRefusal::ConcordanceWriteRefusal(accord_detail)
        }
        AccordRefusal::AccordCorruptRefusal => ConcordanceRefusal::ConcordanceCorruptRefusal,
    }
}
