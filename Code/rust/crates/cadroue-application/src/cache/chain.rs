use cadroue_domain::cache::contract as domain;

use super::contract;

macro_rules! cache_kind_convert {
    (
        $cache_build:ident, $cache_convert:ident,
        $cache_domain:path, $cache_contract:path,
        $($cache_variant:ident),+ $(,)?
    ) => {
        fn $cache_build(cache_value: $cache_domain) -> $cache_contract {
            match cache_value {
                $(<$cache_domain>::$cache_variant => <$cache_contract>::$cache_variant,)+
            }
        }
        fn $cache_convert(cache_value: $cache_contract) -> $cache_domain {
            match cache_value {
                $(<$cache_contract>::$cache_variant => <$cache_domain>::$cache_variant,)+
            }
        }
    };
}

macro_rules! cache_form_convert {
    (
        $cache_build:ident, $cache_convert:ident,
        $cache_domain:path, $cache_contract:path,
        copy: [$($cache_copy:ident),*],
        clone: [$($cache_clone:ident),*]
    ) => {
        fn $cache_build(cache_item: $cache_domain) -> $cache_contract {
            $cache_contract {
                $($cache_copy: cache_item.$cache_copy,)*
                $($cache_clone: cache_item.$cache_clone,)*
            }
        }
        fn $cache_convert(cache_item: &$cache_contract) -> $cache_domain {
            $cache_domain {
                $($cache_copy: cache_item.$cache_copy,)*
                $($cache_clone: cache_item.$cache_clone.clone(),)*
            }
        }
    };
}

cache_kind_convert!(
    cache_category_build,
    cache_category_convert,
    domain::CacheChainKind,
    contract::CacheChainKind,
    CacheChainDivision,
    CacheChainEdit,
    CacheChainFix,
    CacheChainAudio,
    CacheChainConversion,
    CacheChainCombination,
    CacheChainChannel,
);
cache_kind_convert!(
    cache_naming_build,
    cache_naming_convert,
    domain::CacheChainNaming,
    contract::CacheChainNaming,
    CacheChainBase,
    CacheChainStem,
);
cache_kind_convert!(
    cache_join_build,
    cache_join_convert,
    domain::CacheChainJoin,
    contract::CacheChainJoin,
    CacheChainAbsence,
    CacheChainConjunction,
    CacheChainDisjunction,
);
cache_form_convert!(
    cache_input_build, cache_input_convert,
    domain::CacheChainInput, contract::CacheChainInput,
    copy: [cache_input_stage],
    clone: [cache_input_path]
);
cache_form_convert!(
    cache_stream_build, cache_stream_convert,
    domain::CacheChainStream, contract::CacheChainStream,
    copy: [],
    clone: [
        cache_stream_selection, cache_stream_mode, cache_stream_encoder,
        cache_stream_rate, cache_stream_quality, cache_stream_speed, cache_stream_option
    ]
);
cache_form_convert!(
    cache_folder_build, cache_folder_convert,
    domain::CacheChainFolder, contract::CacheChainFolder,
    copy: [],
    clone: [cache_folder_subfolder, cache_folder_sibling, cache_folder_custom]
);

pub(super) fn cache_chain_build(cache_chain: domain::CacheChain) -> contract::CacheChain {
    contract::CacheChain {
        cache_chain_batch: cache_chain.cache_chain_batch,
        cache_chain_entry: cache_chain.cache_chain_entry,
        cache_chain_time: cache_chain.cache_chain_time,
        cache_chain_stage: cache_chain
            .cache_chain_stage
            .into_iter()
            .map(cache_stage_build)
            .collect(),
        cache_chain_receipt: cache_chain.cache_chain_receipt,
    }
}

pub(super) fn cache_chain_convert(cache_chain: &contract::CacheChain) -> domain::CacheChain {
    domain::CacheChain {
        cache_chain_batch: cache_chain.cache_chain_batch,
        cache_chain_entry: cache_chain.cache_chain_entry,
        cache_chain_time: cache_chain.cache_chain_time,
        cache_chain_stage: cache_chain
            .cache_chain_stage
            .iter()
            .map(cache_stage_convert)
            .collect(),
        cache_chain_receipt: cache_chain.cache_chain_receipt.clone(),
    }
}

fn cache_stage_build(cache_stage: domain::CacheChainStage) -> contract::CacheChainStage {
    contract::CacheChainStage {
        cache_stage_key: cache_stage.cache_stage_key,
        cache_stage_tab: cache_stage.cache_stage_tab,
        cache_stage_kind: cache_category_build(cache_stage.cache_stage_kind),
        cache_stage_title: cache_stage.cache_stage_title,
        cache_stage_automation: cache_stage.cache_stage_automation,
        cache_stage_selection: cache_stage.cache_stage_selection.map(cache_selection_build),
        cache_stage_grouping: cache_stage.cache_stage_grouping,
        cache_stage_strictness: cache_stage.cache_stage_strictness,
        cache_stage_naming: cache_naming_build(cache_stage.cache_stage_naming),
        cache_stage_target: cache_stage.cache_stage_target,
        cache_stage_branch: cache_stage.cache_stage_branch,
        cache_stage_rule: cache_stage
            .cache_stage_rule
            .into_iter()
            .map(|cache_rule| contract::CacheChainRule {
                cache_rule_target: cache_rule.cache_rule_target,
                cache_rule_content: cache_content_build(cache_rule.cache_rule_content),
            })
            .collect(),
        cache_stage_input: cache_stage
            .cache_stage_input
            .into_iter()
            .map(cache_input_build)
            .collect(),
    }
}

fn cache_stage_convert(cache_stage: &contract::CacheChainStage) -> domain::CacheChainStage {
    domain::CacheChainStage {
        cache_stage_key: cache_stage.cache_stage_key,
        cache_stage_tab: cache_stage.cache_stage_tab,
        cache_stage_kind: cache_category_convert(cache_stage.cache_stage_kind),
        cache_stage_title: cache_stage.cache_stage_title.clone(),
        cache_stage_automation: cache_stage.cache_stage_automation,
        cache_stage_selection: cache_stage
            .cache_stage_selection
            .as_ref()
            .map(cache_selection_convert),
        cache_stage_grouping: cache_stage.cache_stage_grouping,
        cache_stage_strictness: cache_stage.cache_stage_strictness,
        cache_stage_naming: cache_naming_convert(cache_stage.cache_stage_naming),
        cache_stage_target: cache_stage.cache_stage_target,
        cache_stage_branch: cache_stage.cache_stage_branch.clone(),
        cache_stage_rule: cache_stage
            .cache_stage_rule
            .iter()
            .map(|cache_rule| domain::CacheChainRule {
                cache_rule_target: cache_rule.cache_rule_target,
                cache_rule_content: cache_content_convert(&cache_rule.cache_rule_content),
            })
            .collect(),
        cache_stage_input: cache_stage
            .cache_stage_input
            .iter()
            .map(cache_input_convert)
            .collect(),
    }
}

fn cache_clause_build(cache_clause: domain::CacheChainClause) -> contract::CacheChainClause {
    contract::CacheChainClause {
        cache_clause_value: cache_clause.cache_clause_value,
        cache_clause_case: cache_clause.cache_clause_case,
        cache_clause_join: cache_join_build(cache_clause.cache_clause_join),
    }
}

fn cache_clause_convert(cache_clause: &contract::CacheChainClause) -> domain::CacheChainClause {
    domain::CacheChainClause {
        cache_clause_value: cache_clause.cache_clause_value.clone(),
        cache_clause_case: cache_clause.cache_clause_case,
        cache_clause_join: cache_join_convert(cache_clause.cache_clause_join),
    }
}

fn cache_content_build(cache_content: domain::CacheChainContent) -> contract::CacheChainContent {
    match cache_content {
        domain::CacheChainContent::CacheChainFilename {
            cache_filename_inclusion,
            cache_filename_prefix,
            cache_filename_end,
            cache_filename_extension,
        } => contract::CacheChainContent::CacheChainFilename {
            cache_filename_inclusion: cache_clause_build(cache_filename_inclusion),
            cache_filename_prefix: cache_clause_build(cache_filename_prefix),
            cache_filename_end: cache_clause_build(cache_filename_end),
            cache_filename_extension: cache_clause_build(cache_filename_extension),
        },
        domain::CacheChainContent::CacheChainPattern {
            cache_pattern_regex,
            cache_whole_filename,
        } => contract::CacheChainContent::CacheChainPattern {
            cache_pattern_regex,
            cache_whole_filename,
        },
        domain::CacheChainContent::CacheChainRemainder => {
            contract::CacheChainContent::CacheChainRemainder
        }
    }
}

fn cache_content_convert(cache_content: &contract::CacheChainContent) -> domain::CacheChainContent {
    match cache_content {
        contract::CacheChainContent::CacheChainFilename {
            cache_filename_inclusion,
            cache_filename_prefix,
            cache_filename_end,
            cache_filename_extension,
        } => domain::CacheChainContent::CacheChainFilename {
            cache_filename_inclusion: cache_clause_convert(cache_filename_inclusion),
            cache_filename_prefix: cache_clause_convert(cache_filename_prefix),
            cache_filename_end: cache_clause_convert(cache_filename_end),
            cache_filename_extension: cache_clause_convert(cache_filename_extension),
        },
        contract::CacheChainContent::CacheChainPattern {
            cache_pattern_regex,
            cache_whole_filename,
        } => domain::CacheChainContent::CacheChainPattern {
            cache_pattern_regex: cache_pattern_regex.clone(),
            cache_whole_filename: *cache_whole_filename,
        },
        contract::CacheChainContent::CacheChainRemainder => {
            domain::CacheChainContent::CacheChainRemainder
        }
    }
}

fn cache_selection_build(
    cache_selection: domain::CacheChainSelection,
) -> contract::CacheChainSelection {
    let cache_encoding = cache_selection.cache_selection_encoding;
    let cache_video = cache_encoding.cache_encoding_video;
    let cache_audio = cache_encoding.cache_encoding_audio;
    contract::CacheChainSelection {
        cache_selection_identifier: cache_selection.cache_selection_identifier,
        cache_selection_name: cache_selection.cache_selection_name,
        cache_selection_encoding: contract::CacheChainEncoding {
            cache_encoding_pattern: cache_encoding.cache_encoding_pattern,
            cache_encoding_container: cache_encoding.cache_encoding_container,
            cache_encoding_extension: cache_encoding.cache_encoding_extension,
            cache_encoding_location: cache_encoding.cache_encoding_location,
            cache_encoding_folder: cache_encoding.cache_encoding_folder,
            cache_encoding_video: contract::CacheChainVideo {
                cache_video_stream: cache_stream_build(cache_video.cache_video_stream),
                cache_video_size: cache_video.cache_video_size,
                cache_video_reactivity: cache_video.cache_video_reactivity,
                cache_video_framerate: cache_video.cache_video_framerate,
                cache_video_pixel: cache_video.cache_video_pixel,
            },
            cache_encoding_audio: contract::CacheChainAudio {
                cache_audio_stream: cache_stream_build(cache_audio.cache_audio_stream),
                cache_audio_sample: cache_audio.cache_audio_sample,
                cache_audio_channel: cache_audio.cache_audio_channel,
            },
            cache_encoding_profile: cache_encoding.cache_encoding_profile,
            cache_encoding_collision: cache_encoding.cache_encoding_collision,
            cache_encoding_suffix: cache_encoding.cache_encoding_suffix,
        },
        cache_selection_folder: cache_folder_build(cache_selection.cache_selection_folder),
        cache_output_suffix: cache_selection.cache_output_suffix,
        cache_source_suffix: cache_selection.cache_source_suffix,
    }
}

fn cache_selection_convert(
    cache_selection: &contract::CacheChainSelection,
) -> domain::CacheChainSelection {
    let cache_encoding = &cache_selection.cache_selection_encoding;
    let cache_video = &cache_encoding.cache_encoding_video;
    let cache_audio = &cache_encoding.cache_encoding_audio;
    domain::CacheChainSelection {
        cache_selection_identifier: cache_selection.cache_selection_identifier,
        cache_selection_name: cache_selection.cache_selection_name.clone(),
        cache_selection_encoding: domain::CacheChainEncoding {
            cache_encoding_pattern: cache_encoding.cache_encoding_pattern.clone(),
            cache_encoding_container: cache_encoding.cache_encoding_container.clone(),
            cache_encoding_extension: cache_encoding.cache_encoding_extension.clone(),
            cache_encoding_location: cache_encoding.cache_encoding_location.clone(),
            cache_encoding_folder: cache_encoding.cache_encoding_folder.clone(),
            cache_encoding_video: domain::CacheChainVideo {
                cache_video_stream: cache_stream_convert(&cache_video.cache_video_stream),
                cache_video_size: cache_video.cache_video_size.clone(),
                cache_video_reactivity: cache_video.cache_video_reactivity,
                cache_video_framerate: cache_video.cache_video_framerate.clone(),
                cache_video_pixel: cache_video.cache_video_pixel.clone(),
            },
            cache_encoding_audio: domain::CacheChainAudio {
                cache_audio_stream: cache_stream_convert(&cache_audio.cache_audio_stream),
                cache_audio_sample: cache_audio.cache_audio_sample.clone(),
                cache_audio_channel: cache_audio.cache_audio_channel.clone(),
            },
            cache_encoding_profile: cache_encoding.cache_encoding_profile.clone(),
            cache_encoding_collision: cache_encoding.cache_encoding_collision.clone(),
            cache_encoding_suffix: cache_encoding.cache_encoding_suffix.clone(),
        },
        cache_selection_folder: cache_folder_convert(&cache_selection.cache_selection_folder),
        cache_output_suffix: cache_selection.cache_output_suffix.clone(),
        cache_source_suffix: cache_selection.cache_source_suffix.clone(),
    }
}
