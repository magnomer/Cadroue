use alloc::{string::String, vec::Vec};

use crate::quire::contract::{QuireKind, QuireRefusal, QuireTab, QuireTitle};

#[derive(Clone, Debug)]
struct QuireEntry {
    quire_tab: QuireTab,
    quire_ordinal: Option<u32>,
}

#[derive(Clone, Debug, Default)]
pub(super) struct QuireState {
    quire_entries: Vec<QuireEntry>,
    pub(super) quire_selection: Option<[u8; 16]>,
}

pub(super) const QUIRE_DEFAULTS: [QuireKind; 6] = [
    QuireKind::QuireKindDivision,
    QuireKind::QuireKindEdit,
    QuireKind::QuireKindAudio,
    QuireKind::QuireKindConversion,
    QuireKind::QuireKindMerger,
    QuireKind::QuireKindBatch,
];

pub(super) fn quire_build(quire_tabs: Vec<QuireTab>) -> QuireState {
    let mut quire_state = QuireState::default();
    quire_tabs_replace(&mut quire_state, quire_tabs, 0);
    quire_state
}

pub(super) fn quire_titles_read(quire_session: &QuireState) -> Vec<QuireTitle> {
    quire_session
        .quire_entries
        .iter()
        .map(|quire_entry| QuireTitle {
            quire_tab: quire_entry.quire_tab.clone(),
            quire_ordinal: quire_entry.quire_ordinal,
            quire_selection: quire_session.quire_selection
                == Some(quire_entry.quire_tab.quire_identity),
        })
        .collect()
}

pub(super) fn quire_kind_read(
    quire_session: &QuireState,
    quire_identity: [u8; 16],
) -> Option<QuireKind> {
    quire_session
        .quire_entries
        .iter()
        .find(|quire_entry| quire_entry.quire_tab.quire_identity == quire_identity)
        .map(|quire_entry| quire_entry.quire_tab.quire_kind)
}

pub(super) fn quire_channels_read(quire_session: &QuireState) -> Vec<[u8; 16]> {
    quire_session
        .quire_entries
        .iter()
        .filter(|quire_entry| quire_entry.quire_tab.quire_kind == QuireKind::QuireKindChannel)
        .map(|quire_entry| quire_entry.quire_tab.quire_identity)
        .collect()
}

pub(super) fn quire_select(
    quire_session: &mut QuireState,
    quire_identity: [u8; 16],
) -> Result<bool, QuireRefusal> {
    if quire_position_find(quire_session, quire_identity).is_none() {
        return Err(QuireRefusal::QuireRefusalAbsence);
    }
    if quire_session.quire_selection == Some(quire_identity) {
        return Ok(false);
    }
    quire_session.quire_selection = Some(quire_identity);
    Ok(true)
}

pub(super) fn quire_tab_add(quire_session: &mut QuireState, quire_tab: QuireTab) {
    quire_session.quire_selection = Some(quire_tab.quire_identity);
    quire_session.quire_entries.push(QuireEntry {
        quire_tab,
        quire_ordinal: None,
    });
    quire_ordinals_update(quire_session);
}

pub(super) fn quire_tab_remove(
    quire_session: &mut QuireState,
    quire_identity: [u8; 16],
) -> Result<QuireKind, QuireRefusal> {
    let quire_position = quire_position_find(quire_session, quire_identity)
        .ok_or(QuireRefusal::QuireRefusalAbsence)?;
    let quire_entry = quire_session.quire_entries.remove(quire_position);
    if quire_session.quire_selection == Some(quire_identity) {
        quire_session.quire_selection = quire_session
            .quire_entries
            .get(quire_position)
            .or_else(|| quire_session.quire_entries.last())
            .map(|quire_entry| quire_entry.quire_tab.quire_identity);
    }
    quire_ordinals_update(quire_session);
    Ok(quire_entry.quire_tab.quire_kind)
}

pub(super) fn quire_name_change(
    quire_session: &mut QuireState,
    quire_identity: [u8; 16],
    quire_input: Option<String>,
) -> Result<bool, QuireRefusal> {
    let quire_name = quire_input.and_then(|quire_word| {
        let quire_label = quire_word.trim();
        (!quire_label.is_empty()).then(|| String::from(quire_label))
    });
    let quire_entry = quire_session
        .quire_entries
        .iter_mut()
        .find(|quire_entry| quire_entry.quire_tab.quire_identity == quire_identity)
        .ok_or(QuireRefusal::QuireRefusalAbsence)?;
    if quire_entry.quire_tab.quire_name == quire_name {
        return Ok(false);
    }
    quire_entry.quire_tab.quire_name = quire_name;
    quire_ordinals_update(quire_session);
    Ok(true)
}

pub(super) fn quire_tab_move(
    quire_session: &mut QuireState,
    quire_identity: [u8; 16],
    quire_index: usize,
) -> Result<bool, QuireRefusal> {
    let quire_position = quire_position_find(quire_session, quire_identity)
        .ok_or(QuireRefusal::QuireRefusalAbsence)?;
    let quire_target = quire_index.min(quire_session.quire_entries.len().saturating_sub(1));
    if quire_position == quire_target {
        return Ok(false);
    }
    let quire_entry = quire_session.quire_entries.remove(quire_position);
    quire_session
        .quire_entries
        .insert(quire_target, quire_entry);
    quire_ordinals_update(quire_session);
    Ok(true)
}

pub(super) fn quire_tabs_clear(quire_session: &mut QuireState) -> Vec<(QuireKind, [u8; 16])> {
    quire_session.quire_selection = None;
    core::mem::take(&mut quire_session.quire_entries)
        .into_iter()
        .map(|quire_entry| {
            (
                quire_entry.quire_tab.quire_kind,
                quire_entry.quire_tab.quire_identity,
            )
        })
        .collect()
}

pub(super) fn quire_tabs_replace(
    quire_session: &mut QuireState,
    quire_tabs: Vec<QuireTab>,
    quire_index: usize,
) {
    let quire_selection = (!quire_tabs.is_empty()).then(|| {
        let quire_slot = quire_index.min(quire_tabs.len() - 1);
        quire_tabs
            .get(quire_slot)
            .map(|quire_tab| quire_tab.quire_identity)
    });
    quire_session.quire_entries = quire_tabs
        .into_iter()
        .map(|quire_tab| QuireEntry {
            quire_tab,
            quire_ordinal: None,
        })
        .collect();
    quire_session.quire_selection = quire_selection.flatten();
    quire_ordinals_update(quire_session);
}

fn quire_position_find(quire_session: &QuireState, quire_identity: [u8; 16]) -> Option<usize> {
    quire_session
        .quire_entries
        .iter()
        .position(|quire_entry| quire_entry.quire_tab.quire_identity == quire_identity)
}

fn quire_ordinals_update(quire_session: &mut QuireState) {
    let mut quire_totals = [0u32; 8];
    for quire_entry in &quire_session.quire_entries {
        if quire_entry.quire_tab.quire_name.is_none()
            && let Some(quire_count) =
                quire_totals.get_mut(quire_entry.quire_tab.quire_kind as usize)
        {
            *quire_count += 1;
        }
    }
    let mut quire_tally = [0u32; 8];
    for quire_entry in &mut quire_session.quire_entries {
        if quire_entry.quire_tab.quire_name.is_some() {
            quire_entry.quire_ordinal = None;
            continue;
        }
        let quire_slot = quire_entry.quire_tab.quire_kind as usize;
        if quire_totals.get(quire_slot).copied().unwrap_or(0) > 1 {
            if let Some(quire_counter) = quire_tally.get_mut(quire_slot) {
                *quire_counter += 1;
                quire_entry.quire_ordinal = Some(*quire_counter);
            }
        } else {
            quire_entry.quire_ordinal = None;
        }
    }
}
