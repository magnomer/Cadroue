use alloc::vec::Vec;
use cadroue_application::diorama::contract;

use crate::diorama::contract::{
    DioramaDetail, DioramaDocument, DioramaEntry, DioramaMedia, DioramaRefusal, DioramaRule,
    DioramaSection, DioramaStatus, DioramaTab,
};
use crate::diorama::inspector::{diorama_inspector_build, diorama_inspector_convert};
use crate::quire::contract::QuireKind;
use crate::weir::contract::{WeirClause, WeirContent, WeirJoin};

pub(super) fn diorama_catalogue_convert(
    diorama_outcome: Result<
        (contract::DioramaStatus, Vec<contract::DioramaDocument>),
        contract::DioramaStoreRefusal,
    >,
) -> Result<(DioramaStatus, Vec<DioramaDocument>), DioramaRefusal> {
    diorama_outcome
        .map(|(diorama_status, diorama_entries)| {
            let diorama_status = match diorama_status {
                contract::DioramaStatus::DioramaLoadedStatus => DioramaStatus::DioramaLoadedStatus,
                contract::DioramaStatus::DioramaMissingStatus => {
                    DioramaStatus::DioramaMissingStatus
                }
            };
            (
                diorama_status,
                diorama_entries
                    .into_iter()
                    .map(diorama_scene_convert)
                    .collect(),
            )
        })
        .map_err(diorama_refusal_convert)
}

pub(super) fn diorama_refusal_convert(
    diorama_unit_refusal: contract::DioramaStoreRefusal,
) -> DioramaRefusal {
    use contract::DioramaStoreRefusal::*;
    match diorama_unit_refusal {
        DioramaNameRefusal => DioramaRefusal::DioramaNameRefusal,
        DioramaCorruptRefusal => DioramaRefusal::DioramaUnreadableRefusal,
        DioramaInvalidRefusal => DioramaRefusal::DioramaInvalidRefusal,
        DioramaReadRefusal(diorama_detail) => DioramaRefusal::DioramaReadRefusal(diorama_detail),
        DioramaWriteRefusal(diorama_detail) => DioramaRefusal::DioramaWriteRefusal(diorama_detail),
    }
}

pub(super) fn diorama_scene_convert(
    diorama_unit_scene: contract::DioramaDocument,
) -> DioramaDocument {
    DioramaDocument {
        diorama_revision: diorama_unit_scene.diorama_revision,
        diorama_name: diorama_unit_scene.diorama_name,
        diorama_default_tab: diorama_unit_scene.diorama_default_tab,
        diorama_tab_list: diorama_unit_scene
            .diorama_tab_list
            .into_iter()
            .map(diorama_tab_convert)
            .collect(),
        diorama_tab_index: diorama_unit_scene.diorama_tab_index,
    }
}

pub(super) fn diorama_scene_build(diorama_scene: &DioramaDocument) -> contract::DioramaDocument {
    contract::DioramaDocument {
        diorama_revision: diorama_scene.diorama_revision,
        diorama_name: diorama_scene.diorama_name.clone(),
        diorama_default_tab: diorama_scene.diorama_default_tab,
        diorama_tab_list: diorama_scene
            .diorama_tab_list
            .iter()
            .map(diorama_tab_build)
            .collect(),
        diorama_tab_index: diorama_scene.diorama_tab_index,
    }
}

fn diorama_tab_convert(diorama_unit_tab: contract::DioramaTab) -> DioramaTab {
    DioramaTab {
        diorama_tab_kind: diorama_kind_convert(diorama_unit_tab.diorama_tab_kind),
        diorama_tab_name: diorama_unit_tab.diorama_tab_name,
        diorama_tab_output: diorama_unit_tab.diorama_tab_output,
        diorama_tab_entry: diorama_entry_convert(diorama_unit_tab.diorama_tab_entry),
        diorama_tab_relay: diorama_unit_tab.diorama_tab_relay,
        diorama_tab_media: diorama_unit_tab
            .diorama_tab_media
            .map(diorama_media_convert),
    }
}

fn diorama_tab_build(diorama_tab: &DioramaTab) -> contract::DioramaTab {
    contract::DioramaTab {
        diorama_tab_kind: diorama_kind_build(diorama_tab.diorama_tab_kind),
        diorama_tab_name: diorama_tab.diorama_tab_name.clone(),
        diorama_tab_output: diorama_tab.diorama_tab_output.clone(),
        diorama_tab_entry: diorama_entry_build(&diorama_tab.diorama_tab_entry),
        diorama_tab_relay: diorama_tab.diorama_tab_relay,
        diorama_tab_media: diorama_tab
            .diorama_tab_media
            .as_ref()
            .map(diorama_media_build),
    }
}

fn diorama_kind_convert(diorama_kind: contract::DioramaTabKind) -> QuireKind {
    use QuireKind::*;
    use contract::DioramaTabKind::*;
    match diorama_kind {
        DioramaTabDivision => QuireKindDivision,
        DioramaTabEdit => QuireKindEdit,
        DioramaTabFix => QuireKindFix,
        DioramaTabAudio => QuireKindAudio,
        DioramaTabConversion => QuireKindConversion,
        DioramaTabMerger => QuireKindMerger,
        DioramaTabChannel => QuireKindChannel,
        DioramaTabBatch => QuireKindBatch,
    }
}

fn diorama_kind_build(diorama_kind: QuireKind) -> contract::DioramaTabKind {
    use QuireKind::*;
    use contract::DioramaTabKind::*;
    match diorama_kind {
        QuireKindDivision => DioramaTabDivision,
        QuireKindEdit => DioramaTabEdit,
        QuireKindFix => DioramaTabFix,
        QuireKindAudio => DioramaTabAudio,
        QuireKindConversion => DioramaTabConversion,
        QuireKindMerger => DioramaTabMerger,
        QuireKindChannel => DioramaTabChannel,
        QuireKindBatch => DioramaTabBatch,
    }
}

fn diorama_entry_convert(diorama_entry: contract::DioramaTabEntry) -> DioramaEntry {
    DioramaEntry {
        diorama_panel_width: diorama_entry.diorama_panel_width,
        diorama_export_hiding: diorama_entry.diorama_export_hiding,
        diorama_panel_fold: diorama_entry.diorama_panel_fold,
        diorama_auto_relay: diorama_entry.diorama_auto_relay,
        diorama_rule_list: diorama_entry
            .diorama_rule_list
            .into_iter()
            .map(|diorama_unit_rule| DioramaRule {
                diorama_rule_target: diorama_unit_rule.diorama_rule_target,
                diorama_rule_content: diorama_content_convert(
                    diorama_unit_rule.diorama_rule_content,
                ),
            })
            .collect(),
        diorama_detail: DioramaDetail {
            diorama_detail_inspector: diorama_entry
                .diorama_detail
                .diorama_detail_inspector
                .map(diorama_inspector_convert),
        },
    }
}

fn diorama_entry_build(diorama_entry: &DioramaEntry) -> contract::DioramaTabEntry {
    contract::DioramaTabEntry {
        diorama_panel_width: diorama_entry.diorama_panel_width.clone(),
        diorama_export_hiding: diorama_entry.diorama_export_hiding,
        diorama_panel_fold: diorama_entry.diorama_panel_fold.clone(),
        diorama_auto_relay: diorama_entry.diorama_auto_relay,
        diorama_rule_list: diorama_entry
            .diorama_rule_list
            .iter()
            .map(|diorama_rule| contract::DioramaRule {
                diorama_rule_target: diorama_rule.diorama_rule_target,
                diorama_rule_content: diorama_content_build(&diorama_rule.diorama_rule_content),
            })
            .collect(),
        diorama_detail: contract::DioramaDetail {
            diorama_detail_inspector: diorama_entry
                .diorama_detail
                .diorama_detail_inspector
                .as_ref()
                .map(diorama_inspector_build),
        },
    }
}

fn diorama_content_convert(diorama_content: contract::DioramaRuleContent) -> WeirContent {
    match diorama_content {
        contract::DioramaRuleContent::DioramaRuleFilename {
            diorama_filename_inclusion,
            diorama_filename_prefix,
            diorama_filename_end,
            diorama_filename_extension,
        } => WeirContent::WeirContentFilename {
            weir_filename_inclusion: diorama_clause_convert(diorama_filename_inclusion),
            weir_filename_prefix: diorama_clause_convert(diorama_filename_prefix),
            weir_filename_end: diorama_clause_convert(diorama_filename_end),
            weir_filename_extension: diorama_clause_convert(diorama_filename_extension),
        },
        contract::DioramaRuleContent::DioramaRulePattern {
            diorama_pattern_regex,
            diorama_whole_filename,
        } => WeirContent::WeirContentPattern {
            weir_pattern_regex: diorama_pattern_regex,
            weir_whole_filename: diorama_whole_filename,
        },
        contract::DioramaRuleContent::DioramaRuleRemainder => WeirContent::WeirContentRemainder,
    }
}

fn diorama_content_build(diorama_content: &WeirContent) -> contract::DioramaRuleContent {
    match diorama_content {
        WeirContent::WeirContentFilename {
            weir_filename_inclusion,
            weir_filename_prefix,
            weir_filename_end,
            weir_filename_extension,
        } => contract::DioramaRuleContent::DioramaRuleFilename {
            diorama_filename_inclusion: diorama_clause_build(weir_filename_inclusion),
            diorama_filename_prefix: diorama_clause_build(weir_filename_prefix),
            diorama_filename_end: diorama_clause_build(weir_filename_end),
            diorama_filename_extension: diorama_clause_build(weir_filename_extension),
        },
        WeirContent::WeirContentPattern {
            weir_pattern_regex,
            weir_whole_filename,
        } => contract::DioramaRuleContent::DioramaRulePattern {
            diorama_pattern_regex: weir_pattern_regex.clone(),
            diorama_whole_filename: *weir_whole_filename,
        },
        WeirContent::WeirContentRemainder => contract::DioramaRuleContent::DioramaRuleRemainder,
    }
}

fn diorama_clause_convert(diorama_clause: contract::DioramaRuleClause) -> WeirClause {
    WeirClause {
        weir_clause_value: diorama_clause.diorama_clause_value,
        weir_clause_case: diorama_clause.diorama_clause_case,
        weir_clause_join: match diorama_clause.diorama_clause_join {
            contract::DioramaRuleJoin::DioramaRuleAbsence => WeirJoin::WeirJoinAbsence,
            contract::DioramaRuleJoin::DioramaRuleConjunction => WeirJoin::WeirJoinConjunction,
            contract::DioramaRuleJoin::DioramaRuleDisjunction => WeirJoin::WeirJoinDisjunction,
        },
    }
}

fn diorama_clause_build(diorama_clause: &WeirClause) -> contract::DioramaRuleClause {
    contract::DioramaRuleClause {
        diorama_clause_value: diorama_clause.weir_clause_value.clone(),
        diorama_clause_case: diorama_clause.weir_clause_case,
        diorama_clause_join: match diorama_clause.weir_clause_join {
            WeirJoin::WeirJoinAbsence => contract::DioramaRuleJoin::DioramaRuleAbsence,
            WeirJoin::WeirJoinConjunction => contract::DioramaRuleJoin::DioramaRuleConjunction,
            WeirJoin::WeirJoinDisjunction => contract::DioramaRuleJoin::DioramaRuleDisjunction,
        },
    }
}

fn diorama_media_convert(diorama_unit_media: contract::DioramaMedia) -> DioramaMedia {
    DioramaMedia {
        diorama_media_paths: diorama_unit_media.diorama_media_path,
        diorama_media_source: diorama_unit_media.diorama_media_source,
        diorama_media_sections: diorama_unit_media
            .diorama_media_section
            .into_iter()
            .map(|diorama_unit_section| DioramaSection {
                diorama_section_origin: diorama_unit_section.diorama_section_origin,
                diorama_section_end: diorama_unit_section.diorama_section_end,
                diorama_section_color: diorama_unit_section.diorama_section_color,
                diorama_section_name: diorama_unit_section.diorama_section_name,
                diorama_section_prefix: diorama_unit_section.diorama_section_prefix,
                diorama_section_suffix: diorama_unit_section.diorama_section_suffix,
                diorama_section_concealment: diorama_unit_section.diorama_section_concealment,
                diorama_section_detection: diorama_unit_section.diorama_section_detection,
            })
            .collect(),
        diorama_media_selection: diorama_unit_media.diorama_media_selection,
        diorama_media_file: diorama_unit_media.diorama_media_file,
        diorama_media_origin: diorama_unit_media.diorama_media_origin,
        diorama_media_limit: diorama_unit_media.diorama_media_limit,
        diorama_media_position: diorama_unit_media.diorama_media_position,
        diorama_media_volume: diorama_unit_media.diorama_media_volume,
    }
}

fn diorama_media_build(diorama_media: &DioramaMedia) -> contract::DioramaMedia {
    contract::DioramaMedia {
        diorama_media_path: diorama_media.diorama_media_paths.clone(),
        diorama_media_source: diorama_media.diorama_media_source.clone(),
        diorama_media_section: diorama_media
            .diorama_media_sections
            .iter()
            .map(|diorama_section| contract::DioramaSection {
                diorama_section_origin: diorama_section.diorama_section_origin,
                diorama_section_end: diorama_section.diorama_section_end,
                diorama_section_color: diorama_section.diorama_section_color,
                diorama_section_name: diorama_section.diorama_section_name.clone(),
                diorama_section_prefix: diorama_section.diorama_section_prefix.clone(),
                diorama_section_suffix: diorama_section.diorama_section_suffix.clone(),
                diorama_section_concealment: diorama_section.diorama_section_concealment,
                diorama_section_detection: diorama_section.diorama_section_detection,
            })
            .collect(),
        diorama_media_selection: diorama_media.diorama_media_selection.clone(),
        diorama_media_file: diorama_media.diorama_media_file.clone(),
        diorama_media_origin: diorama_media.diorama_media_origin,
        diorama_media_limit: diorama_media.diorama_media_limit,
        diorama_media_position: diorama_media.diorama_media_position,
        diorama_media_volume: diorama_media.diorama_media_volume,
    }
}
