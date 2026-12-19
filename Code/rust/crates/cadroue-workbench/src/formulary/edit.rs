use alloc::{string::String, vec::Vec};

use crate::formulary::contract::{
    FormularyEntry, FormularyOrigin, FormularyPlacement, FormularyReason, FormularyRefusal,
    FormularyTarget, FormularyVerdict,
};

use super::course::formulary_reading_build;
use super::session::{self, FormularyState, formulary_admission_read, formulary_entry_find};

pub(super) fn formulary_write_check(
    formulary_session: &FormularyState,
    formulary_identity: [u8; 16],
) -> Result<(), FormularyRefusal> {
    formulary_admission_read(formulary_session, formulary_identity)?;
    if formulary_session.formulary_blockage {
        return Err(FormularyRefusal::FormularyRefusalBlockage);
    }
    Ok(())
}

pub(super) fn formulary_entry_add(
    formulary_session: &mut FormularyState,
    mut formulary_entry: FormularyEntry,
) -> Result<(u64, Vec<FormularyEntry>), FormularyRefusal> {
    formulary_entry.formulary_entry_origin = FormularyOrigin::FormularyOriginUser;
    formulary_entry.formulary_entry_identifier =
        session::formulary_serial_create(formulary_session)?;
    let formulary_identifier = formulary_entry.formulary_entry_identifier;
    let mut formulary_entries = formulary_session.formulary_entries.clone();
    formulary_entries.push(formulary_entry);
    Ok((formulary_identifier, formulary_entries))
}

pub(super) fn formulary_save_prepare(
    formulary_session: &FormularyState,
    formulary_identity: [u8; 16],
    formulary_target: u64,
) -> Result<Result<Vec<FormularyEntry>, FormularyReason>, FormularyRefusal> {
    let formulary_tab = formulary_session
        .formulary_tabs
        .get(&formulary_identity)
        .ok_or(FormularyRefusal::FormularyRefusalAbsence)?;
    if formulary_tab.formulary_tab_selection != formulary_target {
        return Ok(Err(FormularyReason::FormularyReasonSelection));
    }
    let Some(formulary_draft) = formulary_tab.formulary_tab_draft.as_ref() else {
        return Ok(Err(FormularyReason::FormularyReasonStasis));
    };
    if formulary_draft.formulary_entry_identifier != formulary_target {
        return Ok(Err(FormularyReason::FormularyReasonSelection));
    }
    let Some(formulary_position) = formulary_session
        .formulary_entries
        .iter()
        .position(|formulary_entry| formulary_entry.formulary_entry_identifier == formulary_target)
    else {
        return Ok(Err(FormularyReason::FormularyReasonFixity));
    };
    let mut formulary_entries = formulary_session.formulary_entries.clone();
    let mut formulary_entry = formulary_draft.clone();
    formulary_entry.formulary_entry_origin = FormularyOrigin::FormularyOriginUser;
    formulary_entry.formulary_entry_identifier = formulary_target;
    if let Some(formulary_slot) = formulary_entries.get_mut(formulary_position) {
        formulary_entry.formulary_entry_name = formulary_slot.formulary_entry_name.clone();
        formulary_entry.formulary_entry_label = formulary_slot.formulary_entry_label.clone();
        *formulary_slot = formulary_entry;
    }
    Ok(Ok(formulary_entries))
}

pub(super) fn formulary_reset_apply(
    formulary_session: &mut FormularyState,
    formulary_identity: [u8; 16],
    formulary_target: u64,
) -> Result<FormularyVerdict, FormularyRefusal> {
    let formulary_tab = formulary_session
        .formulary_tabs
        .get_mut(&formulary_identity)
        .ok_or(FormularyRefusal::FormularyRefusalAbsence)?;
    if formulary_tab.formulary_tab_selection != formulary_target {
        return Ok(FormularyVerdict::FormularyRejection(
            FormularyReason::FormularyReasonSelection,
        ));
    }
    if formulary_tab.formulary_tab_draft.is_none() {
        return Ok(FormularyVerdict::FormularyRejection(
            FormularyReason::FormularyReasonStasis,
        ));
    }
    formulary_tab.formulary_tab_draft = None;
    Ok(FormularyVerdict::FormularyAcceptance(
        formulary_reading_build(formulary_session, formulary_identity)?,
    ))
}

fn formulary_user_find<'session>(
    formulary_session: &'session FormularyState,
    formulary_target: FormularyTarget<'_>,
) -> Result<&'session FormularyEntry, FormularyReason> {
    let Some(formulary_entry) = formulary_entry_find(formulary_session, formulary_target) else {
        return Err(FormularyReason::FormularyReasonAbsence);
    };
    if formulary_entry.formulary_entry_origin == FormularyOrigin::FormularyNativeOrigin {
        return Err(FormularyReason::FormularyReasonFixity);
    }
    Ok(formulary_entry)
}

pub(super) fn formulary_delete_prepare(
    formulary_session: &FormularyState,
    formulary_target: FormularyTarget<'_>,
) -> Result<(Vec<FormularyEntry>, Option<u64>, Option<u64>), FormularyReason> {
    let formulary_entry = formulary_user_find(formulary_session, formulary_target)?;
    let formulary_target_id = formulary_entry.formulary_entry_identifier;
    let formulary_entries: Vec<FormularyEntry> = formulary_session
        .formulary_entries
        .iter()
        .filter(|formulary_item| formulary_item.formulary_entry_identifier != formulary_target_id)
        .cloned()
        .collect();
    if formulary_session.formulary_defaults.is_empty() && formulary_entries.is_empty() {
        return Err(FormularyReason::FormularyReasonEmptiness);
    }
    Ok((formulary_entries, Some(formulary_target_id), None))
}

pub(super) fn formulary_rename_prepare(
    formulary_session: &FormularyState,
    formulary_target: FormularyTarget<'_>,
    formulary_name: &str,
) -> Result<(Vec<FormularyEntry>, Option<u64>, Option<u64>), FormularyReason> {
    let formulary_entry = formulary_user_find(formulary_session, formulary_target)?;
    let formulary_label = formulary_entry_validate(
        formulary_session,
        formulary_name,
        Some(formulary_entry.formulary_entry_identifier),
    )?;
    if formulary_entry.formulary_entry_name == formulary_label {
        return Err(FormularyReason::FormularyReasonStasis);
    }
    let formulary_target_id = formulary_entry.formulary_entry_identifier;
    let mut formulary_entries = formulary_session.formulary_entries.clone();
    if let Some(formulary_item) = formulary_entries
        .iter_mut()
        .find(|formulary_item| formulary_item.formulary_entry_identifier == formulary_target_id)
    {
        formulary_item.formulary_entry_name = formulary_label.clone();
        formulary_item.formulary_entry_label = formulary_label;
    }
    Ok((formulary_entries, None, None))
}

pub(super) fn formulary_order_apply(
    formulary_session: &FormularyState,
    formulary_target: FormularyTarget<'_>,
    formulary_placement: FormularyPlacement<'_>,
    formulary_order: &[u64],
) -> Result<(Vec<FormularyEntry>, Option<u64>, Option<u64>), FormularyReason> {
    let formulary_current: Vec<u64> = formulary_session
        .formulary_entries
        .iter()
        .map(|formulary_entry| formulary_entry.formulary_entry_identifier)
        .collect();
    if formulary_current.as_slice() != formulary_order {
        return Err(FormularyReason::FormularyReasonOrder);
    }
    let formulary_entry = formulary_user_find(formulary_session, formulary_target)?;
    let formulary_target_id = formulary_entry.formulary_entry_identifier;
    let Some(formulary_origin_index) = formulary_current
        .iter()
        .position(|formulary_id| *formulary_id == formulary_target_id)
    else {
        return Err(FormularyReason::FormularyReasonAbsence);
    };
    let formulary_destination = match formulary_placement {
        FormularyPlacement::FormularyAbsolutePlacement(formulary_index) => {
            if formulary_index >= formulary_current.len() {
                return Err(FormularyReason::FormularyReasonOrder);
            }
            formulary_index
        }
        FormularyPlacement::FormularyRelativePlacement(formulary_delta, formulary_eligibility) => {
            if formulary_eligibility.is_empty() {
                let formulary_offset = formulary_origin_index as isize + formulary_delta as isize;
                if formulary_offset < 0 || formulary_offset as usize >= formulary_current.len() {
                    return Err(FormularyReason::FormularyReasonStasis);
                }
                formulary_offset as usize
            } else {
                let mut formulary_list = Vec::with_capacity(formulary_eligibility.len());
                for formulary_id in formulary_eligibility {
                    let Some(formulary_position) = formulary_current
                        .iter()
                        .position(|formulary_item| formulary_item == formulary_id)
                    else {
                        return Err(FormularyReason::FormularyReasonOrder);
                    };
                    if formulary_list.contains(&formulary_position) {
                        return Err(FormularyReason::FormularyReasonOrder);
                    }
                    formulary_list.push(formulary_position);
                }
                formulary_list.sort_unstable();
                let Some(formulary_rank) = formulary_list
                    .iter()
                    .position(|formulary_position| *formulary_position == formulary_origin_index)
                else {
                    return Err(FormularyReason::FormularyReasonOrder);
                };
                let formulary_offset = formulary_rank as isize + formulary_delta as isize;
                if formulary_offset < 0 {
                    return Err(FormularyReason::FormularyReasonStasis);
                }
                formulary_list
                    .get(formulary_offset as usize)
                    .copied()
                    .ok_or(FormularyReason::FormularyReasonStasis)?
            }
        }
    };
    if formulary_destination == formulary_origin_index {
        return Err(FormularyReason::FormularyReasonStasis);
    }
    let mut formulary_entries = formulary_session.formulary_entries.clone();
    let formulary_entry = formulary_entries.remove(formulary_origin_index);
    formulary_entries.insert(formulary_destination, formulary_entry);
    Ok((formulary_entries, None, None))
}

pub(super) fn formulary_collection_commit(
    formulary_session: &mut FormularyState,
    formulary_identity: [u8; 16],
    formulary_entries: Vec<FormularyEntry>,
    formulary_removed_id: Option<u64>,
    formulary_selection_id: Option<u64>,
) -> Result<FormularyVerdict, FormularyRefusal> {
    let formulary_fallback = formulary_session
        .formulary_defaults
        .first()
        .or_else(|| formulary_entries.first())
        .map(|formulary_entry| formulary_entry.formulary_entry_identifier);
    let formulary_absence = formulary_removed_id.is_some()
        || formulary_session
            .formulary_tabs
            .values()
            .any(|formulary_tab| {
                !formulary_session
                    .formulary_defaults
                    .iter()
                    .chain(formulary_entries.iter())
                    .any(|formulary_entry| {
                        formulary_entry.formulary_entry_identifier
                            == formulary_tab.formulary_tab_selection
                    })
            });
    if formulary_absence && formulary_fallback.is_none() {
        return Err(FormularyRefusal::FormularyRefusalEmptiness);
    }
    formulary_session.formulary_baseline = formulary_entries.clone();
    formulary_session.formulary_entries = formulary_entries;
    formulary_session.formulary_blockage = false;
    if let Some(formulary_new_id) = formulary_selection_id
        && session::formulary_entries_read(formulary_session)
            .any(|formulary_entry| formulary_entry.formulary_entry_identifier == formulary_new_id)
        && let Some(formulary_tab) = formulary_session
            .formulary_tabs
            .get_mut(&formulary_identity)
    {
        formulary_tab.formulary_tab_selection = formulary_new_id;
        formulary_tab.formulary_tab_draft = None;
    }
    let formulary_defaults = &formulary_session.formulary_defaults;
    let formulary_user_entries = &formulary_session.formulary_entries;
    for formulary_tab in formulary_session.formulary_tabs.values_mut() {
        let Some(formulary_source) = formulary_defaults
            .iter()
            .chain(formulary_user_entries.iter())
            .find(|formulary_item| {
                formulary_item.formulary_entry_identifier == formulary_tab.formulary_tab_selection
            })
        else {
            if let Some(formulary_fallback_id) = formulary_fallback {
                formulary_tab.formulary_tab_selection = formulary_fallback_id;
            }
            formulary_tab.formulary_tab_draft = None;
            continue;
        };
        if let Some(formulary_draft) = formulary_tab.formulary_tab_draft.as_mut() {
            if formulary_draft.formulary_entry_identifier != formulary_tab.formulary_tab_selection {
                formulary_tab.formulary_tab_draft = None;
            } else {
                formulary_draft.formulary_entry_name =
                    formulary_source.formulary_entry_name.clone();
                formulary_draft.formulary_entry_label =
                    formulary_source.formulary_entry_label.clone();
            }
        }
    }
    Ok(FormularyVerdict::FormularyAcceptance(
        formulary_reading_build(formulary_session, formulary_identity)?,
    ))
}

fn formulary_entry_validate(
    formulary_session: &FormularyState,
    formulary_name: &str,
    formulary_ignore_id: Option<u64>,
) -> Result<String, FormularyReason> {
    let formulary_label = formulary_name.trim();
    if formulary_label.is_empty() {
        return Err(FormularyReason::FormularyReasonEmptiness);
    }
    let formulary_lower = formulary_label.to_lowercase();
    let formulary_duplicate =
        session::formulary_entries_read(formulary_session).any(|formulary_entry| {
            Some(formulary_entry.formulary_entry_identifier) != formulary_ignore_id
                && formulary_entry.formulary_entry_name.trim().to_lowercase() == formulary_lower
        });
    if formulary_duplicate {
        return Err(FormularyReason::FormularyReasonCollision);
    }
    Ok(String::from(formulary_label))
}
