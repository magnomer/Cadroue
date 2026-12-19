use alloc::{collections::BTreeMap, string::String, vec::Vec};

use crate::formulary::contract::{
    FormularyEntry, FormularyMode, FormularyOrigin, FormularyRefusal, FormularyTarget,
};

pub(super) struct FormularyTabState {
    pub(super) formulary_tab_selection: u64,
    pub(super) formulary_tab_draft: Option<FormularyEntry>,
    pub(super) formulary_tab_mode: FormularyMode,
}

pub(super) struct FormularyState {
    pub(super) formulary_serial: u64,
    pub(super) formulary_defaults: Vec<FormularyEntry>,
    pub(super) formulary_baseline: Vec<FormularyEntry>,
    pub(super) formulary_entries: Vec<FormularyEntry>,
    pub(super) formulary_blockage: bool,
    pub(super) formulary_readiness: bool,
    pub(super) formulary_tabs: BTreeMap<[u8; 16], FormularyTabState>,
    pub(super) formulary_admission: Vec<[u8; 16]>,
}

pub(super) fn formulary_state_create() -> FormularyState {
    FormularyState {
        formulary_serial: 0,
        formulary_defaults: Vec::new(),
        formulary_baseline: Vec::new(),
        formulary_entries: Vec::new(),
        formulary_blockage: false,
        formulary_readiness: false,
        formulary_tabs: BTreeMap::new(),
        formulary_admission: Vec::new(),
    }
}

pub(super) fn formulary_serial_create(
    formulary_state: &mut FormularyState,
) -> Result<u64, FormularyRefusal> {
    formulary_state.formulary_serial = formulary_state
        .formulary_serial
        .checked_add(1)
        .ok_or(FormularyRefusal::FormularyRefusalCollision)?;
    Ok(formulary_state.formulary_serial)
}

pub(super) fn formulary_entries_read(
    formulary_state: &FormularyState,
) -> impl Iterator<Item = &FormularyEntry> {
    formulary_state
        .formulary_defaults
        .iter()
        .chain(formulary_state.formulary_entries.iter())
}

pub(super) fn formulary_occupants_read(formulary_state: &FormularyState) -> Vec<String> {
    formulary_entries_read(formulary_state)
        .map(|formulary_entry| formulary_entry.formulary_entry_name.clone())
        .collect()
}

pub(super) fn formulary_tab_close(
    formulary_state: &mut FormularyState,
    formulary_identity: [u8; 16],
) {
    formulary_state.formulary_tabs.remove(&formulary_identity);
    formulary_state
        .formulary_admission
        .retain(|formulary_id| *formulary_id != formulary_identity);
}

pub(super) fn formulary_catalogue_prepare(
    formulary_state: &mut FormularyState,
    formulary_entries: &mut [FormularyEntry],
    formulary_origin: FormularyOrigin,
) -> Result<(), FormularyRefusal> {
    for formulary_entry in formulary_entries {
        formulary_entry.formulary_entry_name =
            String::from(formulary_entry.formulary_entry_name.trim());
        formulary_entry.formulary_entry_label =
            String::from(formulary_entry.formulary_entry_label.trim());
        formulary_entry.formulary_entry_origin = formulary_origin;
        formulary_entry.formulary_entry_identifier = formulary_serial_create(formulary_state)?;
    }
    Ok(())
}

pub(super) fn formulary_admission_read(
    formulary_session: &FormularyState,
    formulary_identity: [u8; 16],
) -> Result<(), FormularyRefusal> {
    formulary_session
        .formulary_admission
        .contains(&formulary_identity)
        .then_some(())
        .ok_or(FormularyRefusal::FormularyRefusalAbsence)
}

pub(super) fn formulary_scope_check(
    formulary_session: &FormularyState,
    formulary_identity: [u8; 16],
) -> Result<(), FormularyRefusal> {
    if formulary_identity == [0; 16] {
        Ok(())
    } else {
        formulary_admission_read(formulary_session, formulary_identity)
    }
}

pub(super) fn formulary_default_read(
    formulary_session: &FormularyState,
    formulary_default: Option<&str>,
) -> Result<u64, FormularyRefusal> {
    [
        formulary_default,
        Some("General - H.264 Balanced"),
        Some("Split (default)"),
        Some("Merge (default)"),
    ]
    .into_iter()
    .flatten()
    .find_map(|formulary_name| {
        formulary_entry_find(
            formulary_session,
            FormularyTarget::FormularyTargetName(formulary_name),
        )
    })
    .or_else(|| formulary_entries_read(formulary_session).next())
    .map(|formulary_entry| formulary_entry.formulary_entry_identifier)
    .ok_or(FormularyRefusal::FormularyRefusalEmptiness)
}

pub(super) fn formulary_entry_find<'session>(
    formulary_session: &'session FormularyState,
    formulary_target: FormularyTarget<'_>,
) -> Option<&'session FormularyEntry> {
    let mut formulary_entries = formulary_entries_read(formulary_session);
    match formulary_target {
        FormularyTarget::FormularyTargetIdentifier(formulary_id) => formulary_entries
            .find(|formulary_entry| formulary_entry.formulary_entry_identifier == formulary_id),
        FormularyTarget::FormularyTargetName(formulary_name) => {
            let formulary_lower = formulary_name.trim().to_lowercase();
            formulary_entries.find(|formulary_entry| {
                formulary_entry.formulary_entry_name.trim().to_lowercase() == formulary_lower
            })
        }
    }
}
