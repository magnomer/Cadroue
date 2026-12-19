use alloc::{string::String, vec::Vec};

use cadroue_domain::diorama::contract::{
    DioramaDetail, DioramaDocument, DioramaMedia, DioramaRule, DioramaRuleClause,
    DioramaRuleContent, DioramaRuleJoin, DioramaSection, DioramaStoreRefusal, DioramaTab,
    DioramaTabEntry, DioramaTabKind,
};
use serde::{Deserialize, Serialize};

use super::inspector::{DioramaInspectorData, diorama_inspector_format, diorama_inspector_parse};

macro_rules! diorama_code_build {
    ($format:ident, $parse:ident, $kind:ty, [$($variant:ident => $code:expr),+ $(,)?]) => {
        fn $format(diorama_item: $kind) -> u8 {
            match diorama_item {
                $(<$kind>::$variant => $code,)+
            }
        }

        fn $parse(diorama_code: u8) -> Result<$kind, DioramaStoreRefusal> {
            match diorama_code {
                $($code => Ok(<$kind>::$variant),)+
                _ => Err(DioramaStoreRefusal::DioramaCorruptRefusal),
            }
        }
    };
}

pub(super) use diorama_code_build;

diorama_code_build!(diorama_kind_format, diorama_kind_parse, DioramaTabKind, [
    DioramaTabDivision => 0,
    DioramaTabEdit => 1,
    DioramaTabFix => 2,
    DioramaTabAudio => 3,
    DioramaTabConversion => 4,
    DioramaTabMerger => 5,
    DioramaTabChannel => 6,
    DioramaTabBatch => 7,
]);

diorama_code_build!(diorama_join_format, diorama_join_parse, DioramaRuleJoin, [
    DioramaRuleAbsence => 0,
    DioramaRuleConjunction => 1,
    DioramaRuleDisjunction => 2,
]);

#[derive(Serialize, Deserialize)]
struct DioramaClauseData {
    diorama_clause_value: String,
    diorama_clause_case: bool,
    diorama_clause_join: u8,
}

#[derive(Serialize, Deserialize)]
enum DioramaContentData {
    DioramaFilenameData {
        diorama_filename_inclusion: DioramaClauseData,
        diorama_filename_prefix: DioramaClauseData,
        diorama_filename_end: DioramaClauseData,
        diorama_filename_extension: DioramaClauseData,
    },
    DioramaPatternData {
        diorama_pattern_regex: String,
        diorama_whole_filename: bool,
    },
    DioramaRemainderData,
}

#[derive(Serialize, Deserialize)]
struct DioramaRuleData {
    diorama_rule_target: Option<usize>,
    diorama_rule_content: DioramaContentData,
}

#[derive(Serialize, Deserialize)]
struct DioramaEntryData {
    diorama_panel_width: Vec<u64>,
    diorama_export_hiding: bool,
    diorama_panel_fold: Vec<usize>,
    diorama_auto_relay: bool,
    diorama_rule_list: Vec<DioramaRuleData>,
    diorama_detail_inspector: Option<DioramaInspectorData>,
}

#[derive(Serialize, Deserialize)]
struct DioramaSectionData {
    diorama_section_origin: u64,
    diorama_section_end: u64,
    diorama_section_color: u32,
    diorama_section_name: String,
    diorama_section_prefix: String,
    diorama_section_suffix: String,
    diorama_section_concealment: bool,
    diorama_section_detection: bool,
}

#[derive(Serialize, Deserialize)]
struct DioramaMediaData {
    diorama_media_path: Vec<String>,
    diorama_media_source: Option<String>,
    diorama_media_section: Vec<DioramaSectionData>,
    diorama_media_selection: Vec<usize>,
    diorama_media_file: Vec<usize>,
    diorama_media_origin: Option<u64>,
    diorama_media_limit: Option<u64>,
    diorama_media_position: i64,
    diorama_media_volume: Option<u64>,
}

#[derive(Serialize, Deserialize)]
struct DioramaTabData {
    diorama_tab_kind: u8,
    diorama_tab_name: String,
    diorama_tab_output: Option<String>,
    diorama_tab_entry: DioramaEntryData,
    diorama_tab_relay: i32,
    diorama_tab_media: Option<DioramaMediaData>,
}

#[derive(Serialize, Deserialize)]
struct DioramaSceneData {
    diorama_scene_tag: String,
    diorama_revision: u32,
    diorama_name: String,
    diorama_default_tab: bool,
    diorama_tab_list: Vec<DioramaTabData>,
    diorama_tab_index: usize,
}

pub(super) fn diorama_scene_format(
    diorama_document: &DioramaDocument,
) -> Result<String, DioramaStoreRefusal> {
    let diorama_data = DioramaSceneData {
        diorama_scene_tag: String::from("Cadroue.Diorama.Scene"),
        diorama_revision: diorama_document.diorama_revision,
        diorama_name: diorama_document.diorama_name.clone(),
        diorama_default_tab: diorama_document.diorama_default_tab,
        diorama_tab_list: diorama_document
            .diorama_tab_list
            .iter()
            .map(diorama_tab_format)
            .collect(),
        diorama_tab_index: diorama_document.diorama_tab_index,
    };
    serde_json::to_string(&diorama_data).map_err(|_| DioramaStoreRefusal::DioramaInvalidRefusal)
}

pub(super) fn diorama_scene_parse(
    diorama_content: &str,
) -> Result<DioramaDocument, DioramaStoreRefusal> {
    let diorama_data: DioramaSceneData = serde_json::from_str(diorama_content)
        .map_err(|_| DioramaStoreRefusal::DioramaCorruptRefusal)?;
    if diorama_data.diorama_scene_tag != "Cadroue.Diorama.Scene" {
        return Err(DioramaStoreRefusal::DioramaCorruptRefusal);
    }
    Ok(DioramaDocument {
        diorama_revision: diorama_data.diorama_revision,
        diorama_name: diorama_data.diorama_name,
        diorama_default_tab: diorama_data.diorama_default_tab,
        diorama_tab_list: diorama_data
            .diorama_tab_list
            .into_iter()
            .map(diorama_tab_parse)
            .collect::<Result<Vec<_>, _>>()?,
        diorama_tab_index: diorama_data.diorama_tab_index,
    })
}

fn diorama_tab_format(diorama_tab: &DioramaTab) -> DioramaTabData {
    DioramaTabData {
        diorama_tab_kind: diorama_kind_format(diorama_tab.diorama_tab_kind),
        diorama_tab_name: diorama_tab.diorama_tab_name.clone(),
        diorama_tab_output: diorama_tab.diorama_tab_output.clone(),
        diorama_tab_entry: DioramaEntryData {
            diorama_panel_width: diorama_tab
                .diorama_tab_entry
                .diorama_panel_width
                .iter()
                .copied()
                .map(f64::to_bits)
                .collect(),
            diorama_export_hiding: diorama_tab.diorama_tab_entry.diorama_export_hiding,
            diorama_panel_fold: diorama_tab.diorama_tab_entry.diorama_panel_fold.clone(),
            diorama_auto_relay: diorama_tab.diorama_tab_entry.diorama_auto_relay,
            diorama_rule_list: diorama_tab
                .diorama_tab_entry
                .diorama_rule_list
                .iter()
                .map(diorama_rule_format)
                .collect(),
            diorama_detail_inspector: diorama_tab
                .diorama_tab_entry
                .diorama_detail
                .diorama_detail_inspector
                .as_ref()
                .map(diorama_inspector_format),
        },
        diorama_tab_relay: diorama_tab.diorama_tab_relay,
        diorama_tab_media: diorama_tab.diorama_tab_media.as_ref().map(|diorama_media| {
            DioramaMediaData {
                diorama_media_path: diorama_media.diorama_media_path.clone(),
                diorama_media_source: diorama_media.diorama_media_source.clone(),
                diorama_media_section: diorama_media
                    .diorama_media_section
                    .iter()
                    .map(|diorama_section| DioramaSectionData {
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
                diorama_media_volume: diorama_media.diorama_media_volume.map(f64::to_bits),
            }
        }),
    }
}

fn diorama_tab_parse(diorama_data: DioramaTabData) -> Result<DioramaTab, DioramaStoreRefusal> {
    Ok(DioramaTab {
        diorama_tab_kind: diorama_kind_parse(diorama_data.diorama_tab_kind)?,
        diorama_tab_name: diorama_data.diorama_tab_name,
        diorama_tab_output: diorama_data.diorama_tab_output,
        diorama_tab_entry: DioramaTabEntry {
            diorama_panel_width: diorama_data
                .diorama_tab_entry
                .diorama_panel_width
                .into_iter()
                .map(f64::from_bits)
                .collect(),
            diorama_export_hiding: diorama_data.diorama_tab_entry.diorama_export_hiding,
            diorama_panel_fold: diorama_data.diorama_tab_entry.diorama_panel_fold,
            diorama_auto_relay: diorama_data.diorama_tab_entry.diorama_auto_relay,
            diorama_rule_list: diorama_data
                .diorama_tab_entry
                .diorama_rule_list
                .into_iter()
                .map(diorama_rule_parse)
                .collect::<Result<Vec<_>, _>>()?,
            diorama_detail: DioramaDetail {
                diorama_detail_inspector: diorama_data
                    .diorama_tab_entry
                    .diorama_detail_inspector
                    .map(diorama_inspector_parse)
                    .transpose()?,
            },
        },
        diorama_tab_relay: diorama_data.diorama_tab_relay,
        diorama_tab_media: diorama_data
            .diorama_tab_media
            .map(|diorama_media| DioramaMedia {
                diorama_media_path: diorama_media.diorama_media_path,
                diorama_media_source: diorama_media.diorama_media_source,
                diorama_media_section: diorama_media
                    .diorama_media_section
                    .into_iter()
                    .map(|diorama_section| DioramaSection {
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
                diorama_media_volume: diorama_media.diorama_media_volume.map(f64::from_bits),
            }),
    })
}

fn diorama_clause_format(diorama_clause: &DioramaRuleClause) -> DioramaClauseData {
    DioramaClauseData {
        diorama_clause_value: diorama_clause.diorama_clause_value.clone(),
        diorama_clause_case: diorama_clause.diorama_clause_case,
        diorama_clause_join: diorama_join_format(diorama_clause.diorama_clause_join),
    }
}

fn diorama_clause_parse(
    diorama_data: DioramaClauseData,
) -> Result<DioramaRuleClause, DioramaStoreRefusal> {
    Ok(DioramaRuleClause {
        diorama_clause_value: diorama_data.diorama_clause_value,
        diorama_clause_case: diorama_data.diorama_clause_case,
        diorama_clause_join: diorama_join_parse(diorama_data.diorama_clause_join)?,
    })
}

fn diorama_rule_format(diorama_rule: &DioramaRule) -> DioramaRuleData {
    DioramaRuleData {
        diorama_rule_target: diorama_rule.diorama_rule_target,
        diorama_rule_content: match &diorama_rule.diorama_rule_content {
            DioramaRuleContent::DioramaRuleFilename {
                diorama_filename_inclusion,
                diorama_filename_prefix,
                diorama_filename_end,
                diorama_filename_extension,
            } => DioramaContentData::DioramaFilenameData {
                diorama_filename_inclusion: diorama_clause_format(diorama_filename_inclusion),
                diorama_filename_prefix: diorama_clause_format(diorama_filename_prefix),
                diorama_filename_end: diorama_clause_format(diorama_filename_end),
                diorama_filename_extension: diorama_clause_format(diorama_filename_extension),
            },
            DioramaRuleContent::DioramaRulePattern {
                diorama_pattern_regex,
                diorama_whole_filename,
            } => DioramaContentData::DioramaPatternData {
                diorama_pattern_regex: diorama_pattern_regex.clone(),
                diorama_whole_filename: *diorama_whole_filename,
            },
            DioramaRuleContent::DioramaRuleRemainder => DioramaContentData::DioramaRemainderData,
        },
    }
}

fn diorama_rule_parse(diorama_data: DioramaRuleData) -> Result<DioramaRule, DioramaStoreRefusal> {
    let diorama_content = match diorama_data.diorama_rule_content {
        DioramaContentData::DioramaFilenameData {
            diorama_filename_inclusion,
            diorama_filename_prefix,
            diorama_filename_end,
            diorama_filename_extension,
        } => DioramaRuleContent::DioramaRuleFilename {
            diorama_filename_inclusion: diorama_clause_parse(diorama_filename_inclusion)?,
            diorama_filename_prefix: diorama_clause_parse(diorama_filename_prefix)?,
            diorama_filename_end: diorama_clause_parse(diorama_filename_end)?,
            diorama_filename_extension: diorama_clause_parse(diorama_filename_extension)?,
        },
        DioramaContentData::DioramaPatternData {
            diorama_pattern_regex,
            diorama_whole_filename,
        } => DioramaRuleContent::DioramaRulePattern {
            diorama_pattern_regex,
            diorama_whole_filename,
        },
        DioramaContentData::DioramaRemainderData => DioramaRuleContent::DioramaRuleRemainder,
    };
    Ok(DioramaRule {
        diorama_rule_target: diorama_data.diorama_rule_target,
        diorama_rule_content: diorama_content,
    })
}
