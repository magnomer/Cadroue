use alloc::{collections::BTreeMap, string::String, vec::Vec};

use crate::diorama::contract::{
    DioramaDetail, DioramaDocument, DioramaLayout, DioramaRestoreSummary, DioramaTabPlan,
};
use crate::quire::contract::QuireTitle;

#[derive(Clone, Debug, Default, PartialEq)]
pub(super) struct DioramaTabState {
    pub(super) diorama_preset: Option<String>,
    pub(super) diorama_layout: DioramaLayout,
    pub(super) diorama_detail: DioramaDetail,
}

#[derive(Default)]
pub(super) struct DioramaState {
    pub(super) diorama_entries: BTreeMap<String, DioramaDocument>,
    pub(super) diorama_selection: String,
    pub(super) diorama_tabs: BTreeMap<[u8; 16], DioramaTabState>,
}

pub(super) fn diorama_catalogue_apply(
    diorama_session: &mut DioramaState,
    diorama_documents: Vec<DioramaDocument>,
) {
    diorama_session.diorama_entries.clear();
    for diorama_document in diorama_documents {
        let diorama_name = String::from(diorama_document.diorama_name.trim());
        if !diorama_name.is_empty() {
            diorama_session
                .diorama_entries
                .insert(diorama_name, diorama_document);
        }
    }
}

pub(super) fn diorama_scene_find(
    diorama_session: &DioramaState,
    diorama_name: &str,
) -> Option<DioramaDocument> {
    let diorama_key = diorama_name.trim();
    (!diorama_key.is_empty())
        .then(|| diorama_session.diorama_entries.get(diorama_key).cloned())
        .flatten()
}

pub(super) fn diorama_name_create(diorama_session: &DioramaState, diorama_name: &str) -> String {
    let diorama_key = diorama_name.trim();
    let diorama_catalogue: alloc::collections::BTreeSet<_> = diorama_session
        .diorama_entries
        .keys()
        .chain(core::iter::once(&diorama_session.diorama_selection))
        .map(|diorama_entry| diorama_entry.to_uppercase())
        .collect();
    let mut diorama_candidate = String::from(diorama_key);
    let mut diorama_index = 1usize;
    while diorama_catalogue.contains(&diorama_candidate.to_uppercase()) {
        diorama_index += 1;
        diorama_candidate = alloc::format!("{diorama_key} {diorama_index}");
    }
    diorama_candidate
}

pub(super) fn diorama_scene_remove(diorama_session: &mut DioramaState, diorama_name: &str) {
    let diorama_key = diorama_name.trim();
    diorama_session.diorama_entries.remove(diorama_key);
    if diorama_session.diorama_selection == diorama_key {
        diorama_session.diorama_selection.clear();
    }
}

pub(super) fn diorama_restore_finish(
    diorama_state: &mut DioramaState,
    diorama_load_name: &str,
    diorama_outcome: Result<Vec<DioramaTabPlan>, String>,
    diorama_restore_titles: Vec<QuireTitle>,
) -> DioramaRestoreSummary {
    let (
        diorama_restore_acceptance,
        diorama_restore_name,
        diorama_restore_reason,
        diorama_restore_plans,
    ) = match diorama_outcome {
        Ok(diorama_list) => (true, String::from(diorama_load_name), None, diorama_list),
        Err(diorama_reason) => (
            false,
            diorama_state.diorama_selection.clone(),
            Some(diorama_reason),
            Vec::new(),
        ),
    };
    diorama_state.diorama_selection = String::from(diorama_restore_name.trim());
    DioramaRestoreSummary {
        diorama_restore_acceptance,
        diorama_restore_name,
        diorama_restore_reason,
        diorama_restore_plans,
        diorama_restore_titles,
    }
}
