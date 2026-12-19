use cadroue_domain::diorama::contract as domain;

use super::contract;
use super::inspector::{diorama_inspector_build, diorama_inspector_convert};

macro_rules! diorama_kind_convert {
    (
        $diorama_name:ident,
        $diorama_from:path => $diorama_to:path,
        $($diorama_variant:ident),+ $(,)?
    ) => {
        fn $diorama_name(diorama_value: $diorama_from) -> $diorama_to {
            match diorama_value {
                $(<$diorama_from>::$diorama_variant => <$diorama_to>::$diorama_variant,)+
            }
        }
    };
}

diorama_kind_convert!(
    diorama_kind_build,
    domain::DioramaTabKind => contract::DioramaTabKind,
    DioramaTabDivision,
    DioramaTabEdit,
    DioramaTabFix,
    DioramaTabAudio,
    DioramaTabConversion,
    DioramaTabMerger,
    DioramaTabChannel,
    DioramaTabBatch,
);

diorama_kind_convert!(
    diorama_kind_read,
    contract::DioramaTabKind => domain::DioramaTabKind,
    DioramaTabDivision,
    DioramaTabEdit,
    DioramaTabFix,
    DioramaTabAudio,
    DioramaTabConversion,
    DioramaTabMerger,
    DioramaTabChannel,
    DioramaTabBatch,
);

diorama_kind_convert!(
    diorama_join_build,
    domain::DioramaRuleJoin => contract::DioramaRuleJoin,
    DioramaRuleAbsence,
    DioramaRuleConjunction,
    DioramaRuleDisjunction,
);

diorama_kind_convert!(
    diorama_join_convert,
    contract::DioramaRuleJoin => domain::DioramaRuleJoin,
    DioramaRuleAbsence,
    DioramaRuleConjunction,
    DioramaRuleDisjunction,
);

pub(super) fn diorama_status_convert(
    diorama_status: domain::DioramaStatus,
) -> contract::DioramaStatus {
    match diorama_status {
        domain::DioramaStatus::DioramaLoadedStatus => contract::DioramaStatus::DioramaLoadedStatus,
        domain::DioramaStatus::DioramaMissingStatus => {
            contract::DioramaStatus::DioramaMissingStatus
        }
    }
}

pub(super) fn diorama_refusal_convert(
    diorama_refusal: domain::DioramaStoreRefusal,
) -> contract::DioramaStoreRefusal {
    match diorama_refusal {
        domain::DioramaStoreRefusal::DioramaNameRefusal => {
            contract::DioramaStoreRefusal::DioramaNameRefusal
        }
        domain::DioramaStoreRefusal::DioramaInvalidRefusal => {
            contract::DioramaStoreRefusal::DioramaInvalidRefusal
        }
        domain::DioramaStoreRefusal::DioramaCorruptRefusal => {
            contract::DioramaStoreRefusal::DioramaCorruptRefusal
        }
        domain::DioramaStoreRefusal::DioramaReadRefusal(diorama_detail) => {
            contract::DioramaStoreRefusal::DioramaReadRefusal(diorama_detail)
        }
        domain::DioramaStoreRefusal::DioramaWriteRefusal(diorama_detail) => {
            contract::DioramaStoreRefusal::DioramaWriteRefusal(diorama_detail)
        }
    }
}

pub(super) fn diorama_scene_build(
    diorama_document: domain::DioramaDocument,
) -> contract::DioramaDocument {
    contract::DioramaDocument {
        diorama_revision: diorama_document.diorama_revision,
        diorama_name: diorama_document.diorama_name,
        diorama_default_tab: diorama_document.diorama_default_tab,
        diorama_tab_list: diorama_document
            .diorama_tab_list
            .into_iter()
            .map(diorama_tab_build)
            .collect(),
        diorama_tab_index: diorama_document.diorama_tab_index,
    }
}

pub(super) fn diorama_scene_convert(
    diorama_document: &contract::DioramaDocument,
) -> domain::DioramaDocument {
    domain::DioramaDocument {
        diorama_revision: diorama_document.diorama_revision,
        diorama_name: diorama_document.diorama_name.clone(),
        diorama_default_tab: diorama_document.diorama_default_tab,
        diorama_tab_list: diorama_document
            .diorama_tab_list
            .iter()
            .map(diorama_tab_convert)
            .collect(),
        diorama_tab_index: diorama_document.diorama_tab_index,
    }
}

fn diorama_tab_build(diorama_tab: domain::DioramaTab) -> contract::DioramaTab {
    contract::DioramaTab {
        diorama_tab_kind: diorama_kind_build(diorama_tab.diorama_tab_kind),
        diorama_tab_name: diorama_tab.diorama_tab_name,
        diorama_tab_output: diorama_tab.diorama_tab_output,
        diorama_tab_entry: contract::DioramaTabEntry {
            diorama_panel_width: diorama_tab.diorama_tab_entry.diorama_panel_width,
            diorama_export_hiding: diorama_tab.diorama_tab_entry.diorama_export_hiding,
            diorama_panel_fold: diorama_tab.diorama_tab_entry.diorama_panel_fold,
            diorama_auto_relay: diorama_tab.diorama_tab_entry.diorama_auto_relay,
            diorama_rule_list: diorama_tab
                .diorama_tab_entry
                .diorama_rule_list
                .into_iter()
                .map(diorama_rule_build)
                .collect(),
            diorama_detail: contract::DioramaDetail {
                diorama_detail_inspector: diorama_tab
                    .diorama_tab_entry
                    .diorama_detail
                    .diorama_detail_inspector
                    .map(diorama_inspector_build),
            },
        },
        diorama_tab_relay: diorama_tab.diorama_tab_relay,
        diorama_tab_media: diorama_tab.diorama_tab_media.map(|diorama_media| {
            contract::DioramaMedia {
                diorama_media_path: diorama_media.diorama_media_path,
                diorama_media_source: diorama_media.diorama_media_source,
                diorama_media_section: diorama_media
                    .diorama_media_section
                    .into_iter()
                    .map(|diorama_section| contract::DioramaSection {
                        diorama_section_origin: diorama_section.diorama_section_origin,
                        diorama_section_end: diorama_section.diorama_section_end,
                        diorama_section_color: diorama_section.diorama_section_color,
                        diorama_section_name: diorama_section.diorama_section_name,
                        diorama_section_prefix: diorama_section.diorama_section_prefix,
                        diorama_section_suffix: diorama_section.diorama_section_suffix,
                        diorama_section_concealment: diorama_section.diorama_section_concealment,
                        diorama_section_detection: diorama_section.diorama_section_detection,
                    })
                    .collect(),
                diorama_media_selection: diorama_media.diorama_media_selection,
                diorama_media_file: diorama_media.diorama_media_file,
                diorama_media_origin: diorama_media.diorama_media_origin,
                diorama_media_limit: diorama_media.diorama_media_limit,
                diorama_media_position: diorama_media.diorama_media_position,
                diorama_media_volume: diorama_media.diorama_media_volume,
            }
        }),
    }
}

fn diorama_tab_convert(diorama_tab: &contract::DioramaTab) -> domain::DioramaTab {
    domain::DioramaTab {
        diorama_tab_kind: diorama_kind_read(diorama_tab.diorama_tab_kind),
        diorama_tab_name: diorama_tab.diorama_tab_name.clone(),
        diorama_tab_output: diorama_tab.diorama_tab_output.clone(),
        diorama_tab_entry: domain::DioramaTabEntry {
            diorama_panel_width: diorama_tab.diorama_tab_entry.diorama_panel_width.clone(),
            diorama_export_hiding: diorama_tab.diorama_tab_entry.diorama_export_hiding,
            diorama_panel_fold: diorama_tab.diorama_tab_entry.diorama_panel_fold.clone(),
            diorama_auto_relay: diorama_tab.diorama_tab_entry.diorama_auto_relay,
            diorama_rule_list: diorama_tab
                .diorama_tab_entry
                .diorama_rule_list
                .iter()
                .map(diorama_rule_convert)
                .collect(),
            diorama_detail: domain::DioramaDetail {
                diorama_detail_inspector: diorama_tab
                    .diorama_tab_entry
                    .diorama_detail
                    .diorama_detail_inspector
                    .as_ref()
                    .map(diorama_inspector_convert),
            },
        },
        diorama_tab_relay: diorama_tab.diorama_tab_relay,
        diorama_tab_media: diorama_tab.diorama_tab_media.as_ref().map(|diorama_media| {
            domain::DioramaMedia {
                diorama_media_path: diorama_media.diorama_media_path.clone(),
                diorama_media_source: diorama_media.diorama_media_source.clone(),
                diorama_media_section: diorama_media
                    .diorama_media_section
                    .iter()
                    .map(|diorama_section| domain::DioramaSection {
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
        }),
    }
}

fn diorama_clause_build(diorama_clause: domain::DioramaRuleClause) -> contract::DioramaRuleClause {
    contract::DioramaRuleClause {
        diorama_clause_value: diorama_clause.diorama_clause_value,
        diorama_clause_case: diorama_clause.diorama_clause_case,
        diorama_clause_join: diorama_join_build(diorama_clause.diorama_clause_join),
    }
}

fn diorama_clause_convert(
    diorama_clause: &contract::DioramaRuleClause,
) -> domain::DioramaRuleClause {
    domain::DioramaRuleClause {
        diorama_clause_value: diorama_clause.diorama_clause_value.clone(),
        diorama_clause_case: diorama_clause.diorama_clause_case,
        diorama_clause_join: diorama_join_convert(diorama_clause.diorama_clause_join),
    }
}

fn diorama_rule_build(diorama_rule: domain::DioramaRule) -> contract::DioramaRule {
    contract::DioramaRule {
        diorama_rule_target: diorama_rule.diorama_rule_target,
        diorama_rule_content: match diorama_rule.diorama_rule_content {
            domain::DioramaRuleContent::DioramaRuleFilename {
                diorama_filename_inclusion,
                diorama_filename_prefix,
                diorama_filename_end,
                diorama_filename_extension,
            } => contract::DioramaRuleContent::DioramaRuleFilename {
                diorama_filename_inclusion: diorama_clause_build(diorama_filename_inclusion),
                diorama_filename_prefix: diorama_clause_build(diorama_filename_prefix),
                diorama_filename_end: diorama_clause_build(diorama_filename_end),
                diorama_filename_extension: diorama_clause_build(diorama_filename_extension),
            },
            domain::DioramaRuleContent::DioramaRulePattern {
                diorama_pattern_regex,
                diorama_whole_filename,
            } => contract::DioramaRuleContent::DioramaRulePattern {
                diorama_pattern_regex,
                diorama_whole_filename,
            },
            domain::DioramaRuleContent::DioramaRuleRemainder => {
                contract::DioramaRuleContent::DioramaRuleRemainder
            }
        },
    }
}

fn diorama_rule_convert(diorama_rule: &contract::DioramaRule) -> domain::DioramaRule {
    domain::DioramaRule {
        diorama_rule_target: diorama_rule.diorama_rule_target,
        diorama_rule_content: match &diorama_rule.diorama_rule_content {
            contract::DioramaRuleContent::DioramaRuleFilename {
                diorama_filename_inclusion,
                diorama_filename_prefix,
                diorama_filename_end,
                diorama_filename_extension,
            } => domain::DioramaRuleContent::DioramaRuleFilename {
                diorama_filename_inclusion: diorama_clause_convert(diorama_filename_inclusion),
                diorama_filename_prefix: diorama_clause_convert(diorama_filename_prefix),
                diorama_filename_end: diorama_clause_convert(diorama_filename_end),
                diorama_filename_extension: diorama_clause_convert(diorama_filename_extension),
            },
            contract::DioramaRuleContent::DioramaRulePattern {
                diorama_pattern_regex,
                diorama_whole_filename,
            } => domain::DioramaRuleContent::DioramaRulePattern {
                diorama_pattern_regex: diorama_pattern_regex.clone(),
                diorama_whole_filename: *diorama_whole_filename,
            },
            contract::DioramaRuleContent::DioramaRuleRemainder => {
                domain::DioramaRuleContent::DioramaRuleRemainder
            }
        },
    }
}
