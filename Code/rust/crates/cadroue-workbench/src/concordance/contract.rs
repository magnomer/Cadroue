use alloc::{string::String, vec::Vec};

pub use crate::concordance::ConcordanceSession;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ConcordanceScope {
    ConcordanceGlobalScope,
    ConcordanceTabScope,
    ConcordancePlaybackScope,
    ConcordanceDivisionScope,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ConcordanceCommand {
    ConcordanceGuideAction,
    ConcordanceToggleAction,
    ConcordanceClearanceAction,
    ConcordanceReversalAction,
    ConcordanceRestorationAction,
    ConcordanceReleaseAction,
    ConcordanceEnlargementAction,
    ConcordanceReductionAction,
    ConcordancePreviousAction,
    ConcordanceNearestAction,
    ConcordanceNextAction,
    ConcordanceAdditionAction,
    ConcordanceOriginAction,
    ConcordanceDivisionAction,
    ConcordanceEndAction,
    ConcordanceDeletionAction,
    ConcordanceTitleAction,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ConcordanceEntry {
    pub concordance_command: ConcordanceCommand,
    pub concordance_scope: ConcordanceScope,
    pub concordance_gesture: String,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ConcordanceRefusal {
    ConcordanceAbsenceRefusal,
    ConcordanceReadRefusal(String),
    ConcordanceWriteRefusal(String),
    ConcordanceCorruptRefusal,
    ConcordanceInvalidRefusal,
}

pub trait ConcordanceContract {
    fn concordance_create(
        &self,
        concordance_accord: cadroue_application::accord::AccordEntrance,
    ) -> ConcordanceSession;

    fn concordance_course_start(
        &self,
        concordance_session: &mut ConcordanceSession,
    ) -> Result<bool, ConcordanceRefusal>;

    fn concordance_snapshot_read(
        &self,
        concordance_session: &ConcordanceSession,
    ) -> Vec<ConcordanceEntry>;

    fn concordance_draft_read(
        &self,
        concordance_session: &ConcordanceSession,
    ) -> Result<Vec<ConcordanceEntry>, ConcordanceRefusal>;

    fn concordance_binding_set(
        &self,
        concordance_session: &mut ConcordanceSession,
        concordance_command: ConcordanceCommand,
        concordance_gesture: &str,
    ) -> Result<Vec<ConcordanceEntry>, ConcordanceRefusal>;

    fn concordance_default_apply(
        &self,
        concordance_session: &mut ConcordanceSession,
    ) -> Result<Vec<ConcordanceEntry>, ConcordanceRefusal>;

    fn concordance_course_commit(
        &self,
        concordance_session: &mut ConcordanceSession,
    ) -> Result<Vec<ConcordanceEntry>, ConcordanceRefusal>;

    fn concordance_course_cancel(
        &self,
        concordance_session: &mut ConcordanceSession,
    ) -> Result<(), ConcordanceRefusal>;

    fn concordance_course_close(&self, concordance_session: &mut ConcordanceSession) -> bool;
}
