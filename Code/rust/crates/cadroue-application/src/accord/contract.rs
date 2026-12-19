use alloc::{string::String, vec::Vec};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum AccordScope {
    AccordGlobalScope,
    AccordTabScope,
    AccordPlaybackScope,
    AccordDivisionScope,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum AccordCommand {
    AccordGuideAction,
    AccordToggleAction,
    AccordClearanceAction,
    AccordReversalAction,
    AccordRestorationAction,
    AccordReleaseAction,
    AccordEnlargementAction,
    AccordReductionAction,
    AccordPreviousAction,
    AccordNearestAction,
    AccordNextAction,
    AccordAdditionAction,
    AccordOriginAction,
    AccordDivisionAction,
    AccordEndAction,
    AccordDeletionAction,
    AccordTitleAction,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AccordEntry {
    pub accord_command: AccordCommand,
    pub accord_scope: AccordScope,
    pub accord_gesture: String,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum AccordRefusal {
    AccordReadRefusal(String),
    AccordWriteRefusal(String),
    AccordCorruptRefusal,
}

pub trait AccordContract {
    fn accord_store_load(&self) -> Result<Vec<AccordEntry>, AccordRefusal>;

    fn accord_store_save(
        &self,
        accord_baseline: &[AccordEntry],
        accord_entries: &[AccordEntry],
    ) -> Result<Vec<AccordEntry>, AccordRefusal>;

    fn accord_default_read(&self) -> Vec<AccordEntry>;

    fn accord_binding_set(
        &self,
        accord_entries: &[AccordEntry],
        accord_command: AccordCommand,
        accord_gesture: &str,
    ) -> Vec<AccordEntry>;
}
