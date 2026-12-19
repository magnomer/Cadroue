use alloc::string::String;

use cadroue_application::cache::contract::{
    CacheChain, CacheChainAudio, CacheChainClause, CacheChainContent, CacheChainEncoding,
    CacheChainFolder, CacheChainInput, CacheChainJoin, CacheChainKind, CacheChainNaming,
    CacheChainRule, CacheChainSelection, CacheChainStage, CacheChainStream, CacheChainVideo,
    CacheFailure,
};

use crate::formulary::contract::{
    FormularyAudio, FormularyContent, FormularyEncoding, FormularyEntry, FormularyFolder,
    FormularyOrigin, FormularyStream, FormularyVideo,
};
use crate::sortie::contract::{
    SortieChain, SortieChainInput, SortieChainKind, SortieChainNaming, SortieChainRule,
    SortieChainStage,
};
use crate::weir::contract::{WeirClause, WeirContent, WeirJoin};

pub(super) fn sortie_failure_format(sortie_failure: CacheFailure) -> String {
    match sortie_failure {
        CacheFailure::CachePathFailure(sortie_detail)
        | CacheFailure::CacheStorageFailure(sortie_detail) => sortie_detail,
        CacheFailure::CacheInvalidFailure => String::from("Chain record is invalid."),
        CacheFailure::CacheCorruptFailure => String::from("Chain record is corrupt."),
    }
}

pub(super) fn sortie_chain_read(sortie_chain: CacheChain) -> SortieChain {
    SortieChain {
        sortie_chain_batch: sortie_chain.cache_chain_batch,
        sortie_chain_entry: sortie_chain.cache_chain_entry,
        sortie_chain_time: sortie_chain.cache_chain_time,
        sortie_chain_stage: sortie_chain
            .cache_chain_stage
            .into_iter()
            .map(sortie_stage_read)
            .collect(),
        sortie_chain_receipt: sortie_chain.cache_chain_receipt.into_iter().collect(),
    }
}

pub(super) fn sortie_chain_convert(sortie_chain: &SortieChain) -> CacheChain {
    CacheChain {
        cache_chain_batch: sortie_chain.sortie_chain_batch,
        cache_chain_entry: sortie_chain.sortie_chain_entry,
        cache_chain_time: sortie_chain.sortie_chain_time,
        cache_chain_stage: sortie_chain
            .sortie_chain_stage
            .iter()
            .map(sortie_stage_convert)
            .collect(),
        cache_chain_receipt: sortie_chain.sortie_chain_receipt.iter().copied().collect(),
    }
}

fn sortie_stage_read(sortie_stage: CacheChainStage) -> SortieChainStage {
    SortieChainStage {
        sortie_stage_key: sortie_stage.cache_stage_key,
        sortie_stage_tab: sortie_stage.cache_stage_tab,
        sortie_stage_kind: sortie_kind_read(sortie_stage.cache_stage_kind),
        sortie_stage_title: sortie_stage.cache_stage_title,
        sortie_stage_automation: sortie_stage.cache_stage_automation,
        sortie_stage_selection: sortie_stage
            .cache_stage_selection
            .map(sortie_selection_build),
        sortie_stage_grouping: sortie_stage.cache_stage_grouping,
        sortie_stage_strictness: sortie_stage.cache_stage_strictness,
        sortie_stage_naming: sortie_naming_read(sortie_stage.cache_stage_naming),
        sortie_stage_target: sortie_stage.cache_stage_target,
        sortie_stage_branch: sortie_stage.cache_stage_branch,
        sortie_stage_rule: sortie_stage
            .cache_stage_rule
            .into_iter()
            .map(sortie_rule_read)
            .collect(),
        sortie_stage_input: sortie_stage
            .cache_stage_input
            .into_iter()
            .map(|sortie_input| SortieChainInput {
                sortie_input_path: sortie_input.cache_input_path,
                sortie_input_stage: sortie_input.cache_input_stage,
            })
            .collect(),
    }
}

fn sortie_stage_convert(sortie_stage: &SortieChainStage) -> CacheChainStage {
    CacheChainStage {
        cache_stage_key: sortie_stage.sortie_stage_key,
        cache_stage_tab: sortie_stage.sortie_stage_tab,
        cache_stage_kind: sortie_kind_convert(sortie_stage.sortie_stage_kind),
        cache_stage_title: sortie_stage.sortie_stage_title.clone(),
        cache_stage_automation: sortie_stage.sortie_stage_automation,
        cache_stage_selection: sortie_stage
            .sortie_stage_selection
            .as_ref()
            .map(sortie_selection_convert),
        cache_stage_grouping: sortie_stage.sortie_stage_grouping,
        cache_stage_strictness: sortie_stage.sortie_stage_strictness,
        cache_stage_naming: sortie_naming_convert(sortie_stage.sortie_stage_naming),
        cache_stage_target: sortie_stage.sortie_stage_target,
        cache_stage_branch: sortie_stage.sortie_stage_branch.clone(),
        cache_stage_rule: sortie_stage
            .sortie_stage_rule
            .iter()
            .map(sortie_rule_convert)
            .collect(),
        cache_stage_input: sortie_stage
            .sortie_stage_input
            .iter()
            .map(|sortie_input| CacheChainInput {
                cache_input_path: sortie_input.sortie_input_path.clone(),
                cache_input_stage: sortie_input.sortie_input_stage,
            })
            .collect(),
    }
}

fn sortie_kind_read(sortie_kind: CacheChainKind) -> SortieChainKind {
    match sortie_kind {
        CacheChainKind::CacheChainDivision => SortieChainKind::SortieChainDivision,
        CacheChainKind::CacheChainEdit => SortieChainKind::SortieChainEdit,
        CacheChainKind::CacheChainFix => SortieChainKind::SortieChainFix,
        CacheChainKind::CacheChainAudio => SortieChainKind::SortieChainAudio,
        CacheChainKind::CacheChainConversion => SortieChainKind::SortieChainConversion,
        CacheChainKind::CacheChainCombination => SortieChainKind::SortieChainCombination,
        CacheChainKind::CacheChainChannel => SortieChainKind::SortieChainChannel,
    }
}

fn sortie_kind_convert(sortie_kind: SortieChainKind) -> CacheChainKind {
    match sortie_kind {
        SortieChainKind::SortieChainDivision => CacheChainKind::CacheChainDivision,
        SortieChainKind::SortieChainEdit => CacheChainKind::CacheChainEdit,
        SortieChainKind::SortieChainFix => CacheChainKind::CacheChainFix,
        SortieChainKind::SortieChainAudio => CacheChainKind::CacheChainAudio,
        SortieChainKind::SortieChainConversion => CacheChainKind::CacheChainConversion,
        SortieChainKind::SortieChainCombination => CacheChainKind::CacheChainCombination,
        SortieChainKind::SortieChainChannel => CacheChainKind::CacheChainChannel,
    }
}

fn sortie_naming_read(sortie_naming: CacheChainNaming) -> SortieChainNaming {
    match sortie_naming {
        CacheChainNaming::CacheChainBase => SortieChainNaming::SortieChainBase,
        CacheChainNaming::CacheChainStem => SortieChainNaming::SortieChainStem,
    }
}

fn sortie_naming_convert(sortie_naming: SortieChainNaming) -> CacheChainNaming {
    match sortie_naming {
        SortieChainNaming::SortieChainBase => CacheChainNaming::CacheChainBase,
        SortieChainNaming::SortieChainStem => CacheChainNaming::CacheChainStem,
    }
}

fn sortie_rule_read(sortie_rule: CacheChainRule) -> SortieChainRule {
    SortieChainRule {
        sortie_rule_target: sortie_rule.cache_rule_target,
        sortie_rule_content: match sortie_rule.cache_rule_content {
            CacheChainContent::CacheChainFilename {
                cache_filename_inclusion,
                cache_filename_prefix,
                cache_filename_end,
                cache_filename_extension,
            } => WeirContent::WeirContentFilename {
                weir_filename_inclusion: sortie_clause_read(cache_filename_inclusion),
                weir_filename_prefix: sortie_clause_read(cache_filename_prefix),
                weir_filename_end: sortie_clause_read(cache_filename_end),
                weir_filename_extension: sortie_clause_read(cache_filename_extension),
            },
            CacheChainContent::CacheChainPattern {
                cache_pattern_regex,
                cache_whole_filename,
            } => WeirContent::WeirContentPattern {
                weir_pattern_regex: cache_pattern_regex,
                weir_whole_filename: cache_whole_filename,
            },
            CacheChainContent::CacheChainRemainder => WeirContent::WeirContentRemainder,
        },
    }
}

fn sortie_rule_convert(sortie_rule: &SortieChainRule) -> CacheChainRule {
    CacheChainRule {
        cache_rule_target: sortie_rule.sortie_rule_target,
        cache_rule_content: match &sortie_rule.sortie_rule_content {
            WeirContent::WeirContentFilename {
                weir_filename_inclusion,
                weir_filename_prefix,
                weir_filename_end,
                weir_filename_extension,
            } => CacheChainContent::CacheChainFilename {
                cache_filename_inclusion: sortie_clause_convert(weir_filename_inclusion),
                cache_filename_prefix: sortie_clause_convert(weir_filename_prefix),
                cache_filename_end: sortie_clause_convert(weir_filename_end),
                cache_filename_extension: sortie_clause_convert(weir_filename_extension),
            },
            WeirContent::WeirContentPattern {
                weir_pattern_regex,
                weir_whole_filename,
            } => CacheChainContent::CacheChainPattern {
                cache_pattern_regex: weir_pattern_regex.clone(),
                cache_whole_filename: *weir_whole_filename,
            },
            WeirContent::WeirContentRemainder => CacheChainContent::CacheChainRemainder,
        },
    }
}

fn sortie_clause_read(sortie_clause: CacheChainClause) -> WeirClause {
    WeirClause {
        weir_clause_value: sortie_clause.cache_clause_value,
        weir_clause_case: sortie_clause.cache_clause_case,
        weir_clause_join: match sortie_clause.cache_clause_join {
            CacheChainJoin::CacheChainAbsence => WeirJoin::WeirJoinAbsence,
            CacheChainJoin::CacheChainConjunction => WeirJoin::WeirJoinConjunction,
            CacheChainJoin::CacheChainDisjunction => WeirJoin::WeirJoinDisjunction,
        },
    }
}

fn sortie_clause_convert(sortie_clause: &WeirClause) -> CacheChainClause {
    CacheChainClause {
        cache_clause_value: sortie_clause.weir_clause_value.clone(),
        cache_clause_case: sortie_clause.weir_clause_case,
        cache_clause_join: match sortie_clause.weir_clause_join {
            WeirJoin::WeirJoinAbsence => CacheChainJoin::CacheChainAbsence,
            WeirJoin::WeirJoinConjunction => CacheChainJoin::CacheChainConjunction,
            WeirJoin::WeirJoinDisjunction => CacheChainJoin::CacheChainDisjunction,
        },
    }
}

fn sortie_selection_build(sortie_selection: CacheChainSelection) -> FormularyEntry {
    let sortie_folder = sortie_selection.cache_selection_folder;
    FormularyEntry {
        formulary_entry_identifier: sortie_selection.cache_selection_identifier,
        formulary_entry_label: sortie_selection.cache_selection_name.clone(),
        formulary_entry_name: sortie_selection.cache_selection_name,
        formulary_entry_group: None,
        formulary_entry_origin: FormularyOrigin::FormularyOriginUser,
        formulary_entry_content: FormularyContent {
            formulary_entry_encoding: sortie_encoding_read(
                sortie_selection.cache_selection_encoding,
            ),
            formulary_entry_folder: FormularyFolder {
                formulary_folder_subfolder: sortie_folder.cache_folder_subfolder,
                formulary_folder_sibling: sortie_folder.cache_folder_sibling,
                formulary_folder_custom: sortie_folder.cache_folder_custom,
            },
            formulary_output_suffix: sortie_selection.cache_output_suffix,
            formulary_source_suffix: sortie_selection.cache_source_suffix,
        },
    }
}

fn sortie_selection_convert(sortie_selection: &FormularyEntry) -> CacheChainSelection {
    let sortie_content = &sortie_selection.formulary_entry_content;
    let sortie_folder = &sortie_content.formulary_entry_folder;
    CacheChainSelection {
        cache_selection_identifier: sortie_selection.formulary_entry_identifier,
        cache_selection_name: sortie_selection.formulary_entry_name.clone(),
        cache_selection_encoding: sortie_encoding_convert(&sortie_content.formulary_entry_encoding),
        cache_selection_folder: CacheChainFolder {
            cache_folder_subfolder: sortie_folder.formulary_folder_subfolder.clone(),
            cache_folder_sibling: sortie_folder.formulary_folder_sibling.clone(),
            cache_folder_custom: sortie_folder.formulary_folder_custom.clone(),
        },
        cache_output_suffix: sortie_content.formulary_output_suffix.clone(),
        cache_source_suffix: sortie_content.formulary_source_suffix.clone(),
    }
}

fn sortie_encoding_read(sortie_encoding: CacheChainEncoding) -> FormularyEncoding {
    let sortie_video = sortie_encoding.cache_encoding_video;
    let sortie_audio = sortie_encoding.cache_encoding_audio;
    FormularyEncoding {
        formulary_encoding_pattern: sortie_encoding.cache_encoding_pattern,
        formulary_encoding_container: sortie_encoding.cache_encoding_container,
        formulary_encoding_extension: sortie_encoding.cache_encoding_extension,
        formulary_encoding_location: sortie_encoding.cache_encoding_location,
        formulary_encoding_folder: sortie_encoding.cache_encoding_folder,
        formulary_encoding_video: FormularyVideo {
            formulary_video_stream: sortie_stream_read(sortie_video.cache_video_stream),
            formulary_video_size: sortie_video.cache_video_size,
            formulary_video_reactivity: sortie_video.cache_video_reactivity,
            formulary_video_framerate: sortie_video.cache_video_framerate,
            formulary_video_pixel: sortie_video.cache_video_pixel,
        },
        formulary_encoding_audio: FormularyAudio {
            formulary_audio_stream: sortie_stream_read(sortie_audio.cache_audio_stream),
            formulary_audio_sample: sortie_audio.cache_audio_sample,
            formulary_audio_channel: sortie_audio.cache_audio_channel,
        },
        formulary_encoding_profile: sortie_encoding.cache_encoding_profile,
        formulary_encoding_collision: sortie_encoding.cache_encoding_collision,
        formulary_encoding_suffix: sortie_encoding.cache_encoding_suffix,
    }
}

fn sortie_encoding_convert(sortie_encoding: &FormularyEncoding) -> CacheChainEncoding {
    let sortie_video = &sortie_encoding.formulary_encoding_video;
    let sortie_audio = &sortie_encoding.formulary_encoding_audio;
    CacheChainEncoding {
        cache_encoding_pattern: sortie_encoding.formulary_encoding_pattern.clone(),
        cache_encoding_container: sortie_encoding.formulary_encoding_container.clone(),
        cache_encoding_extension: sortie_encoding.formulary_encoding_extension.clone(),
        cache_encoding_location: sortie_encoding.formulary_encoding_location.clone(),
        cache_encoding_folder: sortie_encoding.formulary_encoding_folder.clone(),
        cache_encoding_video: CacheChainVideo {
            cache_video_stream: sortie_stream_convert(&sortie_video.formulary_video_stream),
            cache_video_size: sortie_video.formulary_video_size.clone(),
            cache_video_reactivity: sortie_video.formulary_video_reactivity,
            cache_video_framerate: sortie_video.formulary_video_framerate.clone(),
            cache_video_pixel: sortie_video.formulary_video_pixel.clone(),
        },
        cache_encoding_audio: CacheChainAudio {
            cache_audio_stream: sortie_stream_convert(&sortie_audio.formulary_audio_stream),
            cache_audio_sample: sortie_audio.formulary_audio_sample.clone(),
            cache_audio_channel: sortie_audio.formulary_audio_channel.clone(),
        },
        cache_encoding_profile: sortie_encoding.formulary_encoding_profile.clone(),
        cache_encoding_collision: sortie_encoding.formulary_encoding_collision.clone(),
        cache_encoding_suffix: sortie_encoding.formulary_encoding_suffix.clone(),
    }
}

fn sortie_stream_read(sortie_stream: CacheChainStream) -> FormularyStream {
    FormularyStream {
        formulary_stream_selection: sortie_stream.cache_stream_selection,
        formulary_stream_mode: sortie_stream.cache_stream_mode,
        formulary_stream_encoder: sortie_stream.cache_stream_encoder,
        formulary_stream_rate: sortie_stream.cache_stream_rate,
        formulary_stream_quality: sortie_stream.cache_stream_quality,
        formulary_stream_speed: sortie_stream.cache_stream_speed,
        formulary_stream_option: sortie_stream.cache_stream_option,
    }
}

fn sortie_stream_convert(sortie_stream: &FormularyStream) -> CacheChainStream {
    CacheChainStream {
        cache_stream_selection: sortie_stream.formulary_stream_selection.clone(),
        cache_stream_mode: sortie_stream.formulary_stream_mode.clone(),
        cache_stream_encoder: sortie_stream.formulary_stream_encoder.clone(),
        cache_stream_rate: sortie_stream.formulary_stream_rate.clone(),
        cache_stream_quality: sortie_stream.formulary_stream_quality.clone(),
        cache_stream_speed: sortie_stream.formulary_stream_speed.clone(),
        cache_stream_option: sortie_stream.formulary_stream_option.clone(),
    }
}
