use alloc::{collections::BTreeMap, string::String, vec::Vec};

use crate::diorama::contract::{
    DioramaDetail, DioramaDocument, DioramaEntry, DioramaLayout, DioramaLoadStage,
    DioramaLoadTicket, DioramaRefusal, DioramaRule, DioramaSnapshot, DioramaTab, DioramaTabLayout,
    DioramaTabPlan, DioramaView,
};
use crate::diorama::session::{DioramaState, DioramaTabState};
use crate::quire::contract::{QuireKind, QuireSeed, QuireTab};
use crate::sortie::contract::SortieTarget;
use crate::weir::contract::WeirRule;

const DIORAMA_FORMAT_NUMBER: u32 = 1;
const DIORAMA_RELAY_ABSENCE: i32 = -1;
const DIORAMA_RELAY_ENDING: i32 = -2;

pub(super) fn diorama_export_select(
    diorama_name: &str,
    diorama_scene: Option<DioramaDocument>,
) -> Result<DioramaDocument, DioramaRefusal> {
    if diorama_name.trim().is_empty() {
        return Err(DioramaRefusal::DioramaNameRefusal);
    }
    diorama_scene.ok_or_else(|| DioramaRefusal::DioramaReadRefusal(String::from("scene not found")))
}

pub(super) fn diorama_snapshot_read(
    diorama_state: &DioramaState,
    diorama_snapshot: &DioramaSnapshot,
) -> DioramaDocument {
    diorama_scene_read(
        diorama_state,
        diorama_snapshot,
        &diorama_state.diorama_selection,
    )
}

pub(super) fn diorama_startup_prepare(
    diorama_startup: Option<DioramaDocument>,
) -> Result<Option<DioramaLoadTicket>, DioramaRefusal> {
    let Some(diorama_document) = diorama_startup else {
        return Ok(None);
    };
    if diorama_document.diorama_revision > DIORAMA_FORMAT_NUMBER
        || diorama_document
            .diorama_tab_list
            .iter()
            .any(|diorama_tab| diorama_tab.diorama_tab_media.is_some())
    {
        return Err(DioramaRefusal::DioramaInvalidRefusal);
    }
    Ok(Some(DioramaLoadTicket {
        diorama_startup_flag: true,
        diorama_load_name: diorama_document.diorama_name.clone(),
        diorama_load_target: diorama_document,
    }))
}

pub(super) fn diorama_load_prepare(
    diorama_state: &DioramaState,
    diorama_name: &str,
    diorama_busy_flag: bool,
) -> Result<DioramaLoadStage, DioramaRefusal> {
    let diorama_key = diorama_name.trim();
    let diorama_target = diorama_export_select(
        diorama_key,
        diorama_state.diorama_entries.get(diorama_key).cloned(),
    )?;
    let diorama_ticket = DioramaLoadTicket {
        diorama_startup_flag: false,
        diorama_load_name: String::from(diorama_key),
        diorama_load_target: diorama_target,
    };
    Ok(if diorama_busy_flag {
        DioramaLoadStage::DioramaLoadDrain(diorama_ticket)
    } else {
        DioramaLoadStage::DioramaLoadReadiness(diorama_ticket)
    })
}

pub(super) fn diorama_view_read(
    diorama_state: &DioramaState,
    diorama_snapshot: &DioramaSnapshot,
) -> DioramaView {
    let diorama_name = diorama_state.diorama_selection.as_str();
    let diorama_scene = diorama_scene_read(diorama_state, diorama_snapshot, diorama_name);
    let diorama_key = diorama_name.trim();
    let diorama_flag = !diorama_key.is_empty()
        && match diorama_state.diorama_entries.get(diorama_key) {
            Some(diorama_entry) => {
                diorama_entry.diorama_tab_list != diorama_scene.diorama_tab_list
                    || diorama_entry.diorama_tab_index != diorama_scene.diorama_tab_index
            }
            None => true,
        };
    let diorama_active_name = diorama_scene.diorama_name;
    DioramaView {
        diorama_entry_list: diorama_state.diorama_entries.keys().cloned().collect(),
        diorama_dirty_flag: !diorama_active_name.is_empty() && diorama_flag,
        diorama_active_name,
    }
}

pub(super) fn diorama_scene_read(
    diorama_state: &DioramaState,
    diorama_snapshot: &DioramaSnapshot,
    diorama_name: &str,
) -> DioramaDocument {
    let quire_titles = &diorama_snapshot.diorama_snapshot_titles;
    let diorama_tab_ids: Vec<[u8; 16]> = quire_titles
        .iter()
        .map(|quire_title| quire_title.quire_tab.quire_identity)
        .collect();
    let diorama_tab_list = quire_titles
        .iter()
        .map(|quire_title| {
            diorama_tab_read(
                &quire_title.quire_tab,
                diorama_snapshot,
                &diorama_state.diorama_tabs,
                &diorama_tab_ids,
            )
        })
        .collect();
    let diorama_tab_index = quire_titles
        .iter()
        .position(|quire_title| quire_title.quire_selection)
        .unwrap_or(0);
    DioramaDocument {
        diorama_revision: DIORAMA_FORMAT_NUMBER,
        diorama_name: String::from(diorama_name.trim()),
        diorama_default_tab: false,
        diorama_tab_list,
        diorama_tab_index,
    }
}

fn diorama_tab_read(
    quire_tab: &QuireTab,
    diorama_snapshot: &DioramaSnapshot,
    diorama_tabs: &BTreeMap<[u8; 16], DioramaTabState>,
    diorama_tab_ids: &[[u8; 16]],
) -> DioramaTab {
    let diorama_id = quire_tab.quire_identity;
    let diorama_tab_state = diorama_tabs.get(&diorama_id);
    let diorama_tab_snapshot = diorama_snapshot
        .diorama_snapshot_tabs
        .iter()
        .find(|diorama_item| diorama_item.diorama_tab_id == diorama_id);
    let diorama_layout = diorama_snapshot
        .diorama_layout_list
        .get(&diorama_id)
        .or_else(|| diorama_tab_state.map(|diorama_item| &diorama_item.diorama_layout));
    let diorama_output = diorama_tab_snapshot
        .and_then(|diorama_item| diorama_item.diorama_tab_output.clone())
        .or_else(|| diorama_tab_state.and_then(|diorama_item| diorama_item.diorama_preset.clone()));
    let mut diorama_entry = DioramaEntry::default();
    if let Some(diorama_layout_value) = diorama_layout {
        diorama_entry.diorama_panel_width = diorama_layout_value.diorama_panel_width.clone();
    }
    let sortie_view = diorama_tab_snapshot
        .map(|diorama_item| diorama_item.diorama_tab_view)
        .unwrap_or_default();
    let diorama_tab_relay = if quire_tab.quire_kind == QuireKind::QuireKindBatch {
        DIORAMA_RELAY_ABSENCE
    } else {
        if let Some(diorama_layout_value) = diorama_layout {
            diorama_entry.diorama_export_hiding = diorama_layout_value.diorama_export_hiding;
            diorama_entry.diorama_panel_fold = diorama_layout_value.diorama_panel_fold.clone();
        }
        diorama_entry.diorama_auto_relay = sortie_view.sortie_view_automation;
        if let Some(diorama_state) = diorama_tab_state {
            diorama_entry.diorama_detail = diorama_state.diorama_detail.clone();
        }
        if quire_tab.quire_kind == QuireKind::QuireKindChannel {
            let weir_rules = diorama_tab_snapshot
                .map(|diorama_item| diorama_item.diorama_tab_rules.as_slice())
                .unwrap_or_default();
            diorama_entry.diorama_rule_list = diorama_rule_build(weir_rules, diorama_tab_ids);
        } else if let Some(diorama_item) = diorama_tab_snapshot {
            diorama_entry.diorama_detail = DioramaDetail {
                diorama_detail_inspector: diorama_item.diorama_tab_inspector.clone(),
            };
        }
        diorama_relay_read(sortie_view.sortie_view_target, diorama_tab_ids)
    };
    DioramaTab {
        diorama_tab_kind: quire_tab.quire_kind,
        diorama_tab_name: quire_tab.quire_name.clone().unwrap_or_default(),
        diorama_tab_output: diorama_output,
        diorama_tab_entry: diorama_entry,
        diorama_tab_relay,
        diorama_tab_media: None,
    }
}

pub(super) fn diorama_default_create() -> DioramaDocument {
    const DIORAMA_DEFAULT_KINDS: [QuireKind; 6] = [
        QuireKind::QuireKindDivision,
        QuireKind::QuireKindEdit,
        QuireKind::QuireKindAudio,
        QuireKind::QuireKindConversion,
        QuireKind::QuireKindMerger,
        QuireKind::QuireKindBatch,
    ];
    DioramaDocument {
        diorama_revision: DIORAMA_FORMAT_NUMBER,
        diorama_name: String::new(),
        diorama_default_tab: true,
        diorama_tab_list: DIORAMA_DEFAULT_KINDS
            .into_iter()
            .map(|diorama_tab_kind| DioramaTab {
                diorama_tab_kind,
                diorama_tab_name: String::new(),
                diorama_tab_output: None,
                diorama_tab_entry: DioramaEntry::default(),
                diorama_tab_relay: DIORAMA_RELAY_ABSENCE,
                diorama_tab_media: None,
            })
            .collect(),
        diorama_tab_index: 0,
    }
}

pub(super) fn diorama_seeds_build(
    diorama_document: &DioramaDocument,
    diorama_startup_flag: bool,
) -> (Vec<QuireSeed>, Vec<DioramaTab>) {
    let diorama_tabs = if diorama_document.diorama_tab_list.is_empty()
        && (!diorama_startup_flag || diorama_document.diorama_default_tab)
    {
        diorama_default_create().diorama_tab_list
    } else {
        diorama_document.diorama_tab_list.clone()
    };
    let quire_seeds = diorama_tabs
        .iter()
        .map(|diorama_tab| {
            let diorama_name_value = diorama_tab.diorama_tab_name.trim();
            QuireSeed {
                quire_seed_kind: diorama_tab.diorama_tab_kind,
                quire_seed_name: (!diorama_name_value.is_empty())
                    .then(|| String::from(diorama_name_value)),
            }
        })
        .collect();
    (quire_seeds, diorama_tabs)
}

pub(super) fn diorama_tabs_build(
    diorama_tabs_state: &mut BTreeMap<[u8; 16], DioramaTabState>,
    diorama_tab_ids: &[[u8; 16]],
    diorama_tabs: &[DioramaTab],
) -> Vec<DioramaTabPlan> {
    diorama_tab_ids
        .iter()
        .zip(diorama_tabs)
        .map(|(&diorama_id, diorama_tab)| {
            let quire_kind = diorama_tab.diorama_tab_kind;
            let diorama_entry = &diorama_tab.diorama_tab_entry;
            let diorama_batch = quire_kind == QuireKind::QuireKindBatch;
            let diorama_layout = DioramaLayout {
                diorama_panel_width: diorama_entry.diorama_panel_width.clone(),
                diorama_export_hiding: !diorama_batch && diorama_entry.diorama_export_hiding,
                diorama_panel_fold: if diorama_batch {
                    Vec::new()
                } else {
                    diorama_entry.diorama_panel_fold.clone()
                },
            };
            let diorama_plan_output = (!diorama_batch)
                .then(|| diorama_tab.diorama_tab_output.clone())
                .flatten();
            diorama_tabs_state.insert(
                diorama_id,
                DioramaTabState {
                    diorama_preset: diorama_plan_output,
                    diorama_layout: diorama_layout.clone(),
                    diorama_detail: diorama_entry.diorama_detail.clone(),
                },
            );
            DioramaTabPlan {
                diorama_plan_layout: DioramaTabLayout {
                    diorama_layout,
                    diorama_tab_id: diorama_id,
                    diorama_tab_kind: quire_kind,
                    diorama_tab_media: diorama_tab.diorama_tab_media.clone(),
                },
                diorama_plan_inspector: diorama_entry
                    .diorama_detail
                    .diorama_detail_inspector
                    .clone(),
            }
        })
        .collect()
}

pub(super) fn diorama_relay_resolve(
    diorama_relay: i32,
    diorama_tab_ids: &[[u8; 16]],
) -> Result<SortieTarget, String> {
    match diorama_relay {
        DIORAMA_RELAY_ABSENCE => Ok(SortieTarget::SortieTargetAbsence),
        DIORAMA_RELAY_ENDING => Ok(SortieTarget::SortieTargetEnding),
        diorama_index => usize::try_from(diorama_index)
            .ok()
            .and_then(|diorama_index| diorama_tab_ids.get(diorama_index))
            .copied()
            .map(SortieTarget::SortieTargetTab)
            .ok_or_else(|| String::from("relay target unavailable")),
    }
}

fn diorama_relay_read(sortie_target: SortieTarget, diorama_tab_ids: &[[u8; 16]]) -> i32 {
    match sortie_target {
        SortieTarget::SortieTargetAbsence => DIORAMA_RELAY_ABSENCE,
        SortieTarget::SortieTargetEnding => DIORAMA_RELAY_ENDING,
        SortieTarget::SortieTargetTab(diorama_target) => diorama_tab_ids
            .iter()
            .position(|diorama_id| *diorama_id == diorama_target)
            .and_then(|diorama_index| i32::try_from(diorama_index).ok())
            .unwrap_or(DIORAMA_RELAY_ABSENCE),
    }
}

pub(super) fn diorama_rules_resolve(
    diorama_tab: &DioramaTab,
    diorama_tab_ids: &[[u8; 16]],
    diorama_tabs: &[DioramaTab],
) -> Result<Vec<WeirRule>, String> {
    diorama_tab
        .diorama_tab_entry
        .diorama_rule_list
        .iter()
        .map(|diorama_rule| {
            let weir_rule_target = match diorama_rule.diorama_rule_target {
                None => None,
                Some(diorama_index) => {
                    let diorama_target = diorama_tab_ids
                        .get(diorama_index)
                        .copied()
                        .ok_or_else(|| String::from("funnel rule target unavailable"))?;
                    if diorama_tabs.get(diorama_index).is_some_and(|diorama_item| {
                        diorama_item.diorama_tab_kind == QuireKind::QuireKindBatch
                    }) {
                        return Err(String::from("funnel rule target refused"));
                    }
                    Some(diorama_target)
                }
            };
            Ok(WeirRule {
                weir_rule_id: [0; 16],
                weir_rule_target,
                weir_rule_content: diorama_rule.diorama_rule_content.clone(),
            })
        })
        .collect()
}

fn diorama_rule_build(weir_rules: &[WeirRule], diorama_tab_ids: &[[u8; 16]]) -> Vec<DioramaRule> {
    weir_rules
        .iter()
        .map(|weir_rule| DioramaRule {
            diorama_rule_target: weir_rule.weir_rule_target.and_then(|diorama_target| {
                diorama_tab_ids
                    .iter()
                    .position(|diorama_id| *diorama_id == diorama_target)
            }),
            diorama_rule_content: weir_rule.weir_rule_content.clone(),
        })
        .collect()
}
