use alloc::vec::Vec;

use crate::blueprint::contract::BlueprintReason;
use crate::blueprint::draft::BlueprintDraft;

pub(super) struct BlueprintRegistry {
    session_epoch: [u8; 12],
    session_counter: u32,
    session_scopes: Vec<BlueprintScope>,
}

struct BlueprintScope {
    blueprint_scope_key: [u8; 16],
    blueprint_scope_tab: [u8; 16],
    blueprint_scope_editor: BlueprintDraft,
}

impl BlueprintRegistry {
    pub(super) fn session_create(blueprint_identity: [u8; 16]) -> Self {
        let [session_epoch @ .., _, _, _, _] = blueprint_identity;
        Self {
            session_epoch,
            session_counter: 0,
            session_scopes: Vec::new(),
        }
    }

    pub(super) fn blueprint_key_create(&mut self) -> Result<[u8; 16], BlueprintReason> {
        let blueprint_counter = self
            .session_counter
            .checked_add(1)
            .ok_or(BlueprintReason::BlueprintReasonKey)?;
        self.session_counter = blueprint_counter;
        let mut blueprint_key = [0; 16];
        let blueprint_bytes = blueprint_counter
            .to_le_bytes()
            .into_iter()
            .chain(self.session_epoch);
        for (blueprint_slot, blueprint_byte) in blueprint_key.iter_mut().zip(blueprint_bytes) {
            *blueprint_slot = blueprint_byte;
        }
        Ok(blueprint_key)
    }

    pub(super) fn blueprint_scope_attach(
        &mut self,
        blueprint_key: [u8; 16],
        blueprint_tab: [u8; 16],
        blueprint_editor: BlueprintDraft,
    ) {
        self.session_scopes.push(BlueprintScope {
            blueprint_scope_key: blueprint_key,
            blueprint_scope_tab: blueprint_tab,
            blueprint_scope_editor: blueprint_editor,
        });
    }

    pub(super) fn blueprint_key_check(&self, blueprint_key: [u8; 16]) -> bool {
        self.blueprint_editor_read(blueprint_key).is_some()
    }

    pub(super) fn blueprint_editor_read(&self, blueprint_key: [u8; 16]) -> Option<&BlueprintDraft> {
        self.session_scopes
            .iter()
            .find(|blueprint_scope| blueprint_scope.blueprint_scope_key == blueprint_key)
            .map(|blueprint_scope| &blueprint_scope.blueprint_scope_editor)
    }

    pub(super) fn blueprint_editor_write(
        &mut self,
        blueprint_key: [u8; 16],
    ) -> Option<&mut BlueprintDraft> {
        self.session_scopes
            .iter_mut()
            .find(|blueprint_scope| blueprint_scope.blueprint_scope_key == blueprint_key)
            .map(|blueprint_scope| &mut blueprint_scope.blueprint_scope_editor)
    }

    pub(super) fn blueprint_key_release(
        &mut self,
        blueprint_key: [u8; 16],
    ) -> Option<BlueprintDraft> {
        let blueprint_position = self
            .session_scopes
            .iter()
            .position(|blueprint_scope| blueprint_scope.blueprint_scope_key == blueprint_key)?;
        Some(
            self.session_scopes
                .remove(blueprint_position)
                .blueprint_scope_editor,
        )
    }

    pub(super) fn blueprint_tab_release(&mut self, blueprint_tab: [u8; 16]) -> Vec<[u8; 16]> {
        let mut blueprint_keys = Vec::new();
        self.session_scopes.retain(|blueprint_scope| {
            if blueprint_scope.blueprint_scope_tab != blueprint_tab {
                return true;
            }
            blueprint_keys.push(blueprint_scope.blueprint_scope_key);
            false
        });
        blueprint_keys
    }
}
