use alloc::{string::String, vec::Vec};

use cadroue_domain::cache::contract::{
    CacheChain, CacheChainAudio, CacheChainClause, CacheChainContent, CacheChainEncoding,
    CacheChainFolder, CacheChainInput, CacheChainJoin, CacheChainKind, CacheChainNaming,
    CacheChainRule, CacheChainSelection, CacheChainStage, CacheChainStream, CacheChainVideo,
    CacheFailure,
};
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
#[serde(remote = "CacheChainStream")]
struct CacheStreamData {
    cache_stream_selection: String,
    cache_stream_mode: String,
    cache_stream_encoder: String,
    cache_stream_rate: String,
    cache_stream_quality: String,
    cache_stream_speed: String,
    cache_stream_option: Vec<(String, String)>,
}

#[derive(Serialize, Deserialize)]
#[serde(remote = "CacheChainVideo")]
struct CacheVideoData {
    #[serde(with = "CacheStreamData")]
    cache_video_stream: CacheChainStream,
    cache_video_size: String,
    cache_video_reactivity: bool,
    cache_video_framerate: String,
    cache_video_pixel: String,
}

#[derive(Serialize, Deserialize)]
#[serde(remote = "CacheChainAudio")]
struct CacheAudioData {
    #[serde(with = "CacheStreamData")]
    cache_audio_stream: CacheChainStream,
    cache_audio_sample: String,
    cache_audio_channel: String,
}

#[derive(Serialize, Deserialize)]
#[serde(remote = "CacheChainEncoding")]
struct CacheEncodingData {
    cache_encoding_pattern: String,
    cache_encoding_container: String,
    cache_encoding_extension: String,
    cache_encoding_location: String,
    cache_encoding_folder: String,
    #[serde(with = "CacheVideoData")]
    cache_encoding_video: CacheChainVideo,
    #[serde(with = "CacheAudioData")]
    cache_encoding_audio: CacheChainAudio,
    cache_encoding_profile: String,
    cache_encoding_collision: String,
    cache_encoding_suffix: String,
}

#[derive(Serialize, Deserialize)]
#[serde(remote = "CacheChainFolder")]
struct CacheFolderData {
    cache_folder_subfolder: String,
    cache_folder_sibling: String,
    cache_folder_custom: String,
}

#[derive(Serialize, Deserialize)]
#[serde(remote = "CacheChainSelection")]
struct CacheSelectionData {
    cache_selection_identifier: u64,
    cache_selection_name: String,
    #[serde(with = "CacheEncodingData")]
    cache_selection_encoding: CacheChainEncoding,
    #[serde(with = "CacheFolderData")]
    cache_selection_folder: CacheChainFolder,
    cache_output_suffix: String,
    cache_source_suffix: String,
}

#[derive(Serialize, Deserialize)]
#[serde(transparent)]
struct CacheSelectionItem(#[serde(with = "CacheSelectionData")] CacheChainSelection);

#[derive(Serialize, Deserialize)]
struct CacheClauseData {
    cache_clause_value: String,
    cache_clause_case: bool,
    cache_clause_join: u8,
}

#[derive(Serialize, Deserialize)]
enum CacheContentData {
    CacheFilenameData {
        cache_filename_inclusion: CacheClauseData,
        cache_filename_prefix: CacheClauseData,
        cache_filename_end: CacheClauseData,
        cache_filename_extension: CacheClauseData,
    },
    CachePatternData {
        cache_pattern_regex: String,
        cache_whole_filename: bool,
    },
    CacheRemainderData,
}

#[derive(Serialize, Deserialize)]
struct CacheRuleData {
    cache_rule_target: [u8; 16],
    cache_rule_content: CacheContentData,
}

#[derive(Serialize, Deserialize)]
struct CacheInputData {
    cache_input_path: String,
    cache_input_stage: [u8; 16],
}

#[derive(Serialize, Deserialize)]
struct CacheStageData {
    cache_stage_key: [u8; 16],
    cache_stage_tab: [u8; 16],
    cache_stage_kind: u8,
    cache_stage_title: String,
    cache_stage_automation: bool,
    cache_stage_selection: Option<CacheSelectionItem>,
    cache_stage_grouping: bool,
    cache_stage_strictness: bool,
    cache_stage_naming: u8,
    cache_stage_target: [u8; 16],
    cache_stage_branch: Vec<[u8; 16]>,
    cache_stage_rule: Vec<CacheRuleData>,
    cache_stage_input: Vec<CacheInputData>,
}

#[derive(Serialize, Deserialize)]
struct CacheChainData {
    cache_chain_tag: String,
    cache_chain_revision: u32,
    cache_chain_batch: [u8; 16],
    cache_chain_entry: [u8; 16],
    cache_chain_time: i64,
    cache_chain_stage: Vec<CacheStageData>,
    cache_chain_receipt: Vec<[u8; 16]>,
}

pub(super) fn cache_chain_format(cache_chain: &CacheChain) -> Result<String, CacheFailure> {
    let cache_data = CacheChainData {
        cache_chain_tag: String::from("Cadroue.Cache.Chain"),
        cache_chain_revision: 1,
        cache_chain_batch: cache_chain.cache_chain_batch,
        cache_chain_entry: cache_chain.cache_chain_entry,
        cache_chain_time: cache_chain.cache_chain_time,
        cache_chain_stage: cache_chain
            .cache_chain_stage
            .iter()
            .map(cache_stage_format)
            .collect(),
        cache_chain_receipt: cache_chain.cache_chain_receipt.clone(),
    };
    serde_json::to_string(&cache_data).map_err(|_| CacheFailure::CacheInvalidFailure)
}

pub(super) fn cache_chain_parse(cache_bytes: &[u8]) -> Result<CacheChain, CacheFailure> {
    let cache_data: CacheChainData =
        serde_json::from_slice(cache_bytes).map_err(|_| CacheFailure::CacheCorruptFailure)?;
    if cache_data.cache_chain_tag != "Cadroue.Cache.Chain" || cache_data.cache_chain_revision != 1 {
        return Err(CacheFailure::CacheCorruptFailure);
    }
    Ok(CacheChain {
        cache_chain_batch: cache_data.cache_chain_batch,
        cache_chain_entry: cache_data.cache_chain_entry,
        cache_chain_time: cache_data.cache_chain_time,
        cache_chain_stage: cache_data
            .cache_chain_stage
            .into_iter()
            .map(cache_stage_parse)
            .collect::<Result<Vec<_>, _>>()?,
        cache_chain_receipt: cache_data.cache_chain_receipt,
    })
}

fn cache_stage_format(cache_stage: &CacheChainStage) -> CacheStageData {
    CacheStageData {
        cache_stage_key: cache_stage.cache_stage_key,
        cache_stage_tab: cache_stage.cache_stage_tab,
        cache_stage_kind: match cache_stage.cache_stage_kind {
            CacheChainKind::CacheChainDivision => 0,
            CacheChainKind::CacheChainEdit => 1,
            CacheChainKind::CacheChainFix => 2,
            CacheChainKind::CacheChainAudio => 3,
            CacheChainKind::CacheChainConversion => 4,
            CacheChainKind::CacheChainCombination => 5,
            CacheChainKind::CacheChainChannel => 6,
        },
        cache_stage_title: cache_stage.cache_stage_title.clone(),
        cache_stage_automation: cache_stage.cache_stage_automation,
        cache_stage_selection: cache_stage
            .cache_stage_selection
            .clone()
            .map(CacheSelectionItem),
        cache_stage_grouping: cache_stage.cache_stage_grouping,
        cache_stage_strictness: cache_stage.cache_stage_strictness,
        cache_stage_naming: match cache_stage.cache_stage_naming {
            CacheChainNaming::CacheChainBase => 0,
            CacheChainNaming::CacheChainStem => 1,
        },
        cache_stage_target: cache_stage.cache_stage_target,
        cache_stage_branch: cache_stage.cache_stage_branch.clone(),
        cache_stage_rule: cache_stage
            .cache_stage_rule
            .iter()
            .map(|cache_rule| CacheRuleData {
                cache_rule_target: cache_rule.cache_rule_target,
                cache_rule_content: cache_content_format(&cache_rule.cache_rule_content),
            })
            .collect(),
        cache_stage_input: cache_stage
            .cache_stage_input
            .iter()
            .map(|cache_input| CacheInputData {
                cache_input_path: cache_input.cache_input_path.clone(),
                cache_input_stage: cache_input.cache_input_stage,
            })
            .collect(),
    }
}

fn cache_stage_parse(cache_data: CacheStageData) -> Result<CacheChainStage, CacheFailure> {
    let cache_kind = match cache_data.cache_stage_kind {
        0 => CacheChainKind::CacheChainDivision,
        1 => CacheChainKind::CacheChainEdit,
        2 => CacheChainKind::CacheChainFix,
        3 => CacheChainKind::CacheChainAudio,
        4 => CacheChainKind::CacheChainConversion,
        5 => CacheChainKind::CacheChainCombination,
        6 => CacheChainKind::CacheChainChannel,
        _ => return Err(CacheFailure::CacheCorruptFailure),
    };
    let cache_naming = match cache_data.cache_stage_naming {
        0 => CacheChainNaming::CacheChainBase,
        1 => CacheChainNaming::CacheChainStem,
        _ => return Err(CacheFailure::CacheCorruptFailure),
    };
    let cache_rules = cache_data
        .cache_stage_rule
        .into_iter()
        .map(|cache_rule| {
            Ok(CacheChainRule {
                cache_rule_target: cache_rule.cache_rule_target,
                cache_rule_content: cache_content_parse(cache_rule.cache_rule_content)?,
            })
        })
        .collect::<Result<Vec<_>, CacheFailure>>()?;
    Ok(CacheChainStage {
        cache_stage_key: cache_data.cache_stage_key,
        cache_stage_tab: cache_data.cache_stage_tab,
        cache_stage_kind: cache_kind,
        cache_stage_title: cache_data.cache_stage_title,
        cache_stage_automation: cache_data.cache_stage_automation,
        cache_stage_selection: cache_data
            .cache_stage_selection
            .map(|cache_item| cache_item.0),
        cache_stage_grouping: cache_data.cache_stage_grouping,
        cache_stage_strictness: cache_data.cache_stage_strictness,
        cache_stage_naming: cache_naming,
        cache_stage_target: cache_data.cache_stage_target,
        cache_stage_branch: cache_data.cache_stage_branch,
        cache_stage_rule: cache_rules,
        cache_stage_input: cache_data
            .cache_stage_input
            .into_iter()
            .map(|cache_input| CacheChainInput {
                cache_input_path: cache_input.cache_input_path,
                cache_input_stage: cache_input.cache_input_stage,
            })
            .collect(),
    })
}

fn cache_clause_format(cache_clause: &CacheChainClause) -> CacheClauseData {
    CacheClauseData {
        cache_clause_value: cache_clause.cache_clause_value.clone(),
        cache_clause_case: cache_clause.cache_clause_case,
        cache_clause_join: match cache_clause.cache_clause_join {
            CacheChainJoin::CacheChainAbsence => 0,
            CacheChainJoin::CacheChainConjunction => 1,
            CacheChainJoin::CacheChainDisjunction => 2,
        },
    }
}

fn cache_clause_parse(cache_data: CacheClauseData) -> Result<CacheChainClause, CacheFailure> {
    let cache_join = match cache_data.cache_clause_join {
        0 => CacheChainJoin::CacheChainAbsence,
        1 => CacheChainJoin::CacheChainConjunction,
        2 => CacheChainJoin::CacheChainDisjunction,
        _ => return Err(CacheFailure::CacheCorruptFailure),
    };
    Ok(CacheChainClause {
        cache_clause_value: cache_data.cache_clause_value,
        cache_clause_case: cache_data.cache_clause_case,
        cache_clause_join: cache_join,
    })
}

fn cache_content_format(cache_content: &CacheChainContent) -> CacheContentData {
    match cache_content {
        CacheChainContent::CacheChainFilename {
            cache_filename_inclusion,
            cache_filename_prefix,
            cache_filename_end,
            cache_filename_extension,
        } => CacheContentData::CacheFilenameData {
            cache_filename_inclusion: cache_clause_format(cache_filename_inclusion),
            cache_filename_prefix: cache_clause_format(cache_filename_prefix),
            cache_filename_end: cache_clause_format(cache_filename_end),
            cache_filename_extension: cache_clause_format(cache_filename_extension),
        },
        CacheChainContent::CacheChainPattern {
            cache_pattern_regex,
            cache_whole_filename,
        } => CacheContentData::CachePatternData {
            cache_pattern_regex: cache_pattern_regex.clone(),
            cache_whole_filename: *cache_whole_filename,
        },
        CacheChainContent::CacheChainRemainder => CacheContentData::CacheRemainderData,
    }
}

fn cache_content_parse(cache_data: CacheContentData) -> Result<CacheChainContent, CacheFailure> {
    match cache_data {
        CacheContentData::CacheFilenameData {
            cache_filename_inclusion,
            cache_filename_prefix,
            cache_filename_end,
            cache_filename_extension,
        } => Ok(CacheChainContent::CacheChainFilename {
            cache_filename_inclusion: cache_clause_parse(cache_filename_inclusion)?,
            cache_filename_prefix: cache_clause_parse(cache_filename_prefix)?,
            cache_filename_end: cache_clause_parse(cache_filename_end)?,
            cache_filename_extension: cache_clause_parse(cache_filename_extension)?,
        }),
        CacheContentData::CachePatternData {
            cache_pattern_regex,
            cache_whole_filename,
        } => Ok(CacheChainContent::CacheChainPattern {
            cache_pattern_regex,
            cache_whole_filename,
        }),
        CacheContentData::CacheRemainderData => Ok(CacheChainContent::CacheChainRemainder),
    }
}
