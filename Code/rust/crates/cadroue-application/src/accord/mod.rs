pub mod contract;

use alloc::{sync::Arc, vec::Vec};

use cadroue_domain::accord::AccordEntrance as DomainAccord;
use cadroue_domain::accord::contract::{
    AccordCommand as DomainCommand, AccordContract as _, AccordEntry as DomainEntry,
    AccordRefusal as DomainRefusal, AccordScope as DomainScope,
};
use cadroue_domain::spoor::contract::SpoorSeverity;
use cadroue_domain::supply::DomainSupply;

use self::contract::{AccordCommand, AccordContract, AccordEntry, AccordRefusal, AccordScope};

#[derive(Clone)]
pub struct AccordEntrance {
    accord_entrance_supply: Arc<DomainSupply>,
}

impl AccordEntrance {
    pub(crate) fn accord_entrance_create(domain_supply: Arc<DomainSupply>) -> Self {
        AccordEntrance {
            accord_entrance_supply: domain_supply,
        }
    }
}

impl AccordContract for AccordEntrance {
    fn accord_store_load(&self) -> Result<Vec<AccordEntry>, AccordRefusal> {
        let accord_entries = self
            .accord_entrance_supply
            .accord_store_port
            .accord_store_load()
            .map_err(accord_refusal_convert)?;
        let accord_list = DomainAccord::accord_normalize(&accord_entries);
        Ok(accord_entries_convert(accord_list))
    }

    fn accord_store_save(
        &self,
        accord_baseline: &[AccordEntry],
        accord_entries: &[AccordEntry],
    ) -> Result<Vec<AccordEntry>, AccordRefusal> {
        let accord_target = DomainAccord::accord_normalize(&accord_entries_build(accord_entries));
        self.accord_entrance_supply
            .accord_store_port
            .accord_store_save(&accord_target)
            .map_err(accord_refusal_convert)?;
        let accord_result = accord_entries_convert(accord_target);
        let accord_count = accord_delta_read(accord_baseline, &accord_result);
        if accord_count > 0 {
            let accord_summary = alloc::format!("Shortcuts: {accord_count} binding(s) changed");
            self.accord_entrance_supply.spoor_port.spoor_record(
                SpoorSeverity::SpoorSeverityInfo,
                &accord_summary,
                None,
            );
        }
        Ok(accord_result)
    }

    fn accord_default_read(&self) -> Vec<AccordEntry> {
        accord_entries_convert(DomainAccord::accord_default_read())
    }

    fn accord_binding_set(
        &self,
        accord_entries: &[AccordEntry],
        accord_command: AccordCommand,
        accord_gesture: &str,
    ) -> Vec<AccordEntry> {
        let accord_list = accord_entries_build(accord_entries);
        let accord_action = accord_action_build(accord_command);
        accord_entries_convert(DomainAccord::accord_binding_set(
            &accord_list,
            accord_action,
            accord_gesture,
        ))
    }
}

fn accord_delta_read(accord_baseline: &[AccordEntry], accord_target: &[AccordEntry]) -> usize {
    accord_target
        .iter()
        .filter(|accord_entry| {
            let accord_gesture = accord_baseline
                .iter()
                .find(|accord_item| accord_item.accord_command == accord_entry.accord_command)
                .map(|accord_item| accord_item.accord_gesture.as_str())
                .unwrap_or("");
            accord_gesture != accord_entry.accord_gesture
        })
        .count()
}

fn accord_scope_convert(accord_scope: DomainScope) -> AccordScope {
    match accord_scope {
        DomainScope::AccordGlobalScope => AccordScope::AccordGlobalScope,
        DomainScope::AccordTabScope => AccordScope::AccordTabScope,
        DomainScope::AccordPlaybackScope => AccordScope::AccordPlaybackScope,
        DomainScope::AccordDivisionScope => AccordScope::AccordDivisionScope,
    }
}

fn accord_scope_build(accord_scope: AccordScope) -> DomainScope {
    match accord_scope {
        AccordScope::AccordGlobalScope => DomainScope::AccordGlobalScope,
        AccordScope::AccordTabScope => DomainScope::AccordTabScope,
        AccordScope::AccordPlaybackScope => DomainScope::AccordPlaybackScope,
        AccordScope::AccordDivisionScope => DomainScope::AccordDivisionScope,
    }
}

fn accord_action_convert(accord_command: DomainCommand) -> AccordCommand {
    match accord_command {
        DomainCommand::AccordGuideAction => AccordCommand::AccordGuideAction,
        DomainCommand::AccordToggleAction => AccordCommand::AccordToggleAction,
        DomainCommand::AccordClearanceAction => AccordCommand::AccordClearanceAction,
        DomainCommand::AccordReversalAction => AccordCommand::AccordReversalAction,
        DomainCommand::AccordRestorationAction => AccordCommand::AccordRestorationAction,
        DomainCommand::AccordReleaseAction => AccordCommand::AccordReleaseAction,
        DomainCommand::AccordEnlargementAction => AccordCommand::AccordEnlargementAction,
        DomainCommand::AccordReductionAction => AccordCommand::AccordReductionAction,
        DomainCommand::AccordPreviousAction => AccordCommand::AccordPreviousAction,
        DomainCommand::AccordNearestAction => AccordCommand::AccordNearestAction,
        DomainCommand::AccordNextAction => AccordCommand::AccordNextAction,
        DomainCommand::AccordAdditionAction => AccordCommand::AccordAdditionAction,
        DomainCommand::AccordOriginAction => AccordCommand::AccordOriginAction,
        DomainCommand::AccordDivisionAction => AccordCommand::AccordDivisionAction,
        DomainCommand::AccordEndAction => AccordCommand::AccordEndAction,
        DomainCommand::AccordDeletionAction => AccordCommand::AccordDeletionAction,
        DomainCommand::AccordTitleAction => AccordCommand::AccordTitleAction,
    }
}

fn accord_action_build(accord_command: AccordCommand) -> DomainCommand {
    match accord_command {
        AccordCommand::AccordGuideAction => DomainCommand::AccordGuideAction,
        AccordCommand::AccordToggleAction => DomainCommand::AccordToggleAction,
        AccordCommand::AccordClearanceAction => DomainCommand::AccordClearanceAction,
        AccordCommand::AccordReversalAction => DomainCommand::AccordReversalAction,
        AccordCommand::AccordRestorationAction => DomainCommand::AccordRestorationAction,
        AccordCommand::AccordReleaseAction => DomainCommand::AccordReleaseAction,
        AccordCommand::AccordEnlargementAction => DomainCommand::AccordEnlargementAction,
        AccordCommand::AccordReductionAction => DomainCommand::AccordReductionAction,
        AccordCommand::AccordPreviousAction => DomainCommand::AccordPreviousAction,
        AccordCommand::AccordNearestAction => DomainCommand::AccordNearestAction,
        AccordCommand::AccordNextAction => DomainCommand::AccordNextAction,
        AccordCommand::AccordAdditionAction => DomainCommand::AccordAdditionAction,
        AccordCommand::AccordOriginAction => DomainCommand::AccordOriginAction,
        AccordCommand::AccordDivisionAction => DomainCommand::AccordDivisionAction,
        AccordCommand::AccordEndAction => DomainCommand::AccordEndAction,
        AccordCommand::AccordDeletionAction => DomainCommand::AccordDeletionAction,
        AccordCommand::AccordTitleAction => DomainCommand::AccordTitleAction,
    }
}

fn accord_entries_convert(accord_entries: Vec<DomainEntry>) -> Vec<AccordEntry> {
    accord_entries
        .into_iter()
        .map(|accord_entry| AccordEntry {
            accord_command: accord_action_convert(accord_entry.accord_command),
            accord_scope: accord_scope_convert(accord_entry.accord_scope),
            accord_gesture: accord_entry.accord_gesture,
        })
        .collect()
}

fn accord_entries_build(accord_entries: &[AccordEntry]) -> Vec<DomainEntry> {
    accord_entries
        .iter()
        .map(|accord_entry| DomainEntry {
            accord_command: accord_action_build(accord_entry.accord_command),
            accord_scope: accord_scope_build(accord_entry.accord_scope),
            accord_gesture: accord_entry.accord_gesture.clone(),
        })
        .collect()
}

fn accord_refusal_convert(accord_refusal: DomainRefusal) -> AccordRefusal {
    match accord_refusal {
        DomainRefusal::AccordReadRefusal(accord_detail) => {
            AccordRefusal::AccordReadRefusal(accord_detail)
        }
        DomainRefusal::AccordWriteRefusal(accord_detail) => {
            AccordRefusal::AccordWriteRefusal(accord_detail)
        }
        DomainRefusal::AccordCorruptRefusal => AccordRefusal::AccordCorruptRefusal,
    }
}
