use super::contract::*;
use super::conversion::{wharf_encoding_build, wharf_encoding_convert};
use super::preparation::{
    wharf_audio_convert, wharf_audio_read, wharf_color_convert, wharf_color_read,
    wharf_crop_convert, wharf_crop_read,
};
use cadroue_domain::{
    notary::contract::{NotaryPresence, NotaryRatio, NotarySize, NotarySummary},
    waybill::contract::{
        MenderIntent, MenderOperation, MenderSalvage, MenderSalvageBasis, MenderSalvageMode,
        PathologistKind, PathologistRecovery, WaybillCategory, WaybillDirective, WaybillDossier,
        WaybillItem, WaybillKind, WaybillMoment, WaybillPreservation, WaybillRunState,
        WaybillRunTime, WaybillStage, WaybillState, WaybillStream, WaybillTiming, WaybillTrack,
        WaybillValidation,
    },
};

macro_rules! wharf_variant_convert {
    ($wharf_to:ident, $wharf_vis:vis $wharf_from:ident,
     $wharf_left:ident <=> $wharf_right:ident {
        $($wharf_a:ident <=> $wharf_b:ident),+ $(,)?
    }) => {
        fn $wharf_to(wharf_value: $wharf_left) -> $wharf_right {
            match wharf_value { $($wharf_left::$wharf_a => $wharf_right::$wharf_b,)+ }
        }
        $wharf_vis fn $wharf_from(wharf_value: $wharf_right) -> $wharf_left {
            match wharf_value { $($wharf_right::$wharf_b => $wharf_left::$wharf_a,)+ }
        }
    };
}

macro_rules! wharf_record_convert {
    ($wharf_to_vis:vis $wharf_to:ident, $wharf_from_vis:vis $wharf_from:ident,
     $wharf_left:ident <=> $wharf_right:ident {
        $($wharf_a:ident <=> $wharf_b:ident
          $(: $wharf_kind:ident $wharf_f:ident <=> $wharf_g:ident)?),+ $(,)?
    }) => {
        $wharf_to_vis fn $wharf_to(wharf_value: $wharf_left) -> $wharf_right {
            $wharf_right {
                $($wharf_b: wharf_record_convert!(
                    @apply wharf_value.$wharf_a $(, $wharf_kind $wharf_f)?
                ),)+
            }
        }
        $wharf_from_vis fn $wharf_from(wharf_value: $wharf_right) -> $wharf_left {
            $wharf_left {
                $($wharf_a: wharf_record_convert!(
                    @apply wharf_value.$wharf_b $(, $wharf_kind $wharf_g)?
                ),)+
            }
        }
    };
    (@apply $wharf_expr:expr) => { $wharf_expr };
    (@apply $wharf_expr:expr, map $wharf_fn:ident) => { $wharf_fn($wharf_expr) };
    (@apply $wharf_expr:expr, opt $wharf_fn:ident) => { $wharf_expr.map($wharf_fn) };
    (@apply $wharf_expr:expr, vec $wharf_fn:ident) => {
        $wharf_expr.into_iter().map($wharf_fn).collect()
    };
    (@apply $wharf_expr:expr, opt_vec $wharf_fn:ident) => {
        $wharf_expr.map(|wharf_list| wharf_list.into_iter().map($wharf_fn).collect())
    };
}

wharf_variant_convert!(
    wharf_fault_convert, wharf_fault_read, WharfFixKind <=> PathologistKind {
    WharfKindContainer <=> PathologistKindContainer,
    WharfKindTruncation <=> PathologistKindTruncation,
    WharfKindTransport <=> PathologistKindTransport,
    WharfKindMetadata <=> PathologistKindMetadata,
    WharfKindIndex <=> PathologistKindIndex,
    WharfKindFraming <=> PathologistKindFraming,
    WharfKindConfiguration <=> PathologistKindConfiguration,
    WharfKindTiming <=> PathologistKindTiming,
    WharfSecondaryFault <=> PathologistSecondaryFault,
    WharfSliceFault <=> PathologistSliceFault,
    WharfCodedFault <=> PathologistCodedFault,
});

wharf_variant_convert!(
    wharf_restoration_convert, wharf_restoration_read, WharfRecovery <=> PathologistRecovery {
    WharfFullRestoration <=> PathologistFullRestoration,
    WharfPrefixRestoration <=> PathologistPrefixRestoration,
    WharfDerivedRestoration <=> PathologistDerivedRestoration,
    WharfLossyRestoration <=> PathologistLossyRestoration,
    WharfUnresolvedRestoration <=> PathologistUnresolvedRestoration,
});

wharf_variant_convert!(
    wharf_mode_convert, wharf_mode_read, WharfSalvageMode <=> MenderSalvageMode {
    WharfSalvageReassembly <=> MenderSalvageReassembly,
    WharfSalvageSeparation <=> MenderSalvageSeparation,
});

wharf_variant_convert!(
    wharf_basis_convert, wharf_basis_read, WharfSalvageBasis <=> MenderSalvageBasis {
    WharfSalvageOrigin <=> MenderSalvageOrigin,
    WharfRepairedBasis <=> MenderRepairedBasis,
});

wharf_variant_convert!(
    wharf_category_convert, wharf_category_read, WharfCategory <=> WaybillCategory {
    WharfCategoryEquivalence <=> WaybillCategoryEquivalence,
    WharfCategoryContainer <=> WaybillCategoryContainer,
    WharfCategoryTruncation <=> WaybillCategoryTruncation,
    WharfCategoryTransport <=> WaybillCategoryTransport,
    WharfCategoryMetadata <=> WaybillCategoryMetadata,
    WharfCategoryIndex <=> WaybillCategoryIndex,
    WharfCategoryPacket <=> WaybillCategoryPacket,
    WharfCategoryConfiguration <=> WaybillCategoryConfiguration,
    WharfCategoryTimeline <=> WaybillCategoryTimeline,
    WharfSecondaryCategory <=> WaybillSecondaryCategory,
    WharfSelectiveCategory <=> WaybillSelectiveCategory,
    WharfRecodedCategory <=> WaybillRecodedCategory,
});

wharf_variant_convert!(
    wharf_preservation_convert, wharf_preservation_read, WharfPreservation <=> WaybillPreservation {
    WharfExactPreservation <=> WaybillExactPreservation,
    WharfPreservationPacket <=> WaybillPreservationPacket,
    WharfCodedPreservation <=> WaybillCodedPreservation,
    WharfDecodedPreservation <=> WaybillDecodedPreservation,
    WharfPreservationLoss <=> WaybillPreservationLoss,
    WharfPreservationApproximation <=> WaybillPreservationApproximation,
    WharfPreservationUncertainty <=> WaybillPreservationUncertainty,
});

wharf_variant_convert!(
    wharf_validation_convert, wharf_validation_read, WharfValidation <=> WaybillValidation {
    WharfValidationAbsence <=> WaybillValidationAbsence,
    WharfValidationSuccess <=> WaybillValidationSuccess,
    WharfValidationFailure <=> WaybillValidationFailure,
    WharfValidationIndeterminacy <=> WaybillValidationIndeterminacy,
});

wharf_variant_convert!(
    wharf_directive_convert, wharf_directive_read, WharfDirective <=> WaybillDirective {
    WharfDirectiveAbsence <=> WaybillDirectiveAbsence,
    WharfDirectiveDump <=> WaybillDirectiveDump,
    WharfDirectiveExtraction <=> WaybillDirectiveExtraction,
    WharfStandardAnnex <=> WaybillStandardAnnex,
    WharfEfficiencyAnnex <=> WaybillEfficiencyAnnex,
});

wharf_variant_convert!(
    wharf_kind_convert, wharf_kind_read, WharfKind <=> WaybillKind {
    WharfKindDivision <=> WaybillKindDivision,
    WharfKindEdit <=> WaybillKindEdit,
    WharfKindFix <=> WaybillKindFix,
    WharfKindAudio <=> WaybillKindAudio,
    WharfKindConversion <=> WaybillKindConversion,
    WharfKindCombination <=> WaybillKindCombination,
});

wharf_variant_convert!(
    wharf_stream_convert, wharf_stream_read, WharfStream <=> WaybillStream {
    WharfStreamVideo <=> WaybillStreamVideo,
    WharfStreamAudio <=> WaybillStreamAudio,
});

wharf_variant_convert!(
    wharf_state_convert, pub(super) wharf_state_read, WharfState <=> WaybillState {
    WharfPendingState <=> WaybillPendingState,
    WharfStateRunning <=> WaybillStateRunning,
    WharfStateCompletion <=> WaybillStateCompletion,
    WharfStateFailure <=> WaybillStateFailure,
    WharfUnresolvedState <=> WaybillUnresolvedState,
    WharfPartialState <=> WaybillPartialState,
    WharfStateBlockage <=> WaybillStateBlockage,
    WharfStateCancellation <=> WaybillStateCancellation,
});

wharf_variant_convert!(
    wharf_stage_convert, pub(super) wharf_stage_read, WharfStage <=> WaybillStage {
    WharfStageAbsence <=> WaybillStageAbsence,
    WharfStageEncoding <=> WaybillStageEncoding,
    WharfStageExtract <=> WaybillStageExtract,
    WharfStageAnalysis <=> WaybillStageAnalysis,
    WharfStageTreatment <=> WaybillStageTreatment,
    WharfMultiplexingStage <=> WaybillMultiplexingStage,
    WharfStageDuplicate <=> WaybillStageDuplicate,
    WharfStageVerification <=> WaybillStageVerification,
    WharfStageRepair <=> WaybillStageRepair,
    WharfUnalteredStage <=> WaybillUnalteredStage,
});

wharf_variant_convert!(
    wharf_presence_convert, wharf_presence_read, WharfPresence <=> NotaryPresence {
    WharfPresenceAbsence <=> NotaryPresenceAbsence,
    WharfPresenceExistence <=> NotaryPresenceExistence,
});

wharf_record_convert!(
    wharf_timing_convert, wharf_timing_read, WharfTiming <=> WaybillTiming {
    wharf_timing_presentation <=> waybill_timing_presentation,
    wharf_timing_decoding <=> waybill_timing_decoding,
    wharf_timing_discard <=> waybill_timing_discard,
    wharf_timing_tolerance <=> waybill_timing_tolerance,
});

wharf_record_convert!(
    wharf_moment_convert, pub(super) wharf_moment_read, WharfMoment <=> WaybillMoment {
    wharf_moment_ticks <=> waybill_moment_ticks,
    wharf_moment_offset <=> waybill_moment_offset,
});

wharf_record_convert!(
    wharf_ratio_convert, wharf_ratio_read, WharfRatio <=> NotaryRatio {
    wharf_ratio_numerator <=> notary_rational_numerator,
    wharf_ratio_denominator <=> notary_rational_denominator,
});

wharf_record_convert!(
    wharf_operation_convert, wharf_operation_read, WharfOperation <=> MenderOperation {
    wharf_operation_kind <=> mender_operation_kind : map wharf_fault_convert <=> wharf_fault_read,
    wharf_operation_repair <=> mender_operation_repair,
    wharf_operation_persistence <=> mender_operation_persistence,
});

wharf_record_convert!(
    wharf_salvage_convert, wharf_salvage_read, WharfSalvage <=> MenderSalvage {
    wharf_salvage_activity <=> mender_salvage_activity,
    wharf_salvage_mode <=> mender_salvage_mode : map wharf_mode_convert <=> wharf_mode_read,
    wharf_salvage_basis <=> mender_salvage_basis : map wharf_basis_convert <=> wharf_basis_read,
    wharf_salvage_persistence <=> mender_salvage_persistence,
});

wharf_record_convert!(
    pub(super) wharf_fix_convert, wharf_fix_read, WharfFixIntent <=> MenderIntent {
    wharf_fix_operations <=> mender_intent_operations
        : vec wharf_operation_convert <=> wharf_operation_read,
    wharf_fix_salvage <=> mender_intent_salvage : map wharf_salvage_convert <=> wharf_salvage_read,
});

wharf_record_convert!(
    pub(super) wharf_finding_convert, pub(super) wharf_finding_read,
    WharfDossier <=> WaybillDossier {
    wharf_finding_kind <=> dossier_kind : map wharf_fault_convert <=> wharf_fault_read,
    wharf_finding_category <=> dossier_category
        : map wharf_category_convert <=> wharf_category_read,
    wharf_finding_preservation <=> dossier_preservation
        : map wharf_preservation_convert <=> wharf_preservation_read,
    wharf_finding_validation <=> dossier_validation
        : map wharf_validation_convert <=> wharf_validation_read,
    wharf_finding_restoration <=> dossier_recovery
        : map wharf_restoration_convert <=> wharf_restoration_read,
    wharf_finding_confidence <=> dossier_confidence,
    wharf_finding_evidence <=> dossier_evidence,
    wharf_finding_offset <=> dossier_offset,
    wharf_finding_directive <=> dossier_directive
        : map wharf_directive_convert <=> wharf_directive_read,
    wharf_finding_timing <=> dossier_timing : map wharf_timing_convert <=> wharf_timing_read,
});

wharf_record_convert!(
    wharf_track_convert, wharf_track_read, WharfTrack <=> WaybillTrack {
    wharf_track_index <=> waybill_track_index,
    wharf_track_stream <=> waybill_track_stream : map wharf_stream_convert <=> wharf_stream_read,
});

wharf_record_convert!(
    wharf_time_convert, wharf_time_read, WharfRunTime <=> WaybillRunTime {
    wharf_start_time <=> waybill_start_time : opt wharf_moment_convert <=> wharf_moment_read,
    wharf_finish_time <=> waybill_finish_time : opt wharf_moment_convert <=> wharf_moment_read,
});

wharf_record_convert!(
    wharf_run_convert, wharf_run_read, WharfRunState <=> WaybillRunState {
    wharf_run_time <=> waybill_run_time : map wharf_time_convert <=> wharf_time_read,
    wharf_run_bytes <=> waybill_run_bytes,
    wharf_run_media <=> waybill_run_media : opt wharf_media_convert <=> wharf_media_read,
    wharf_run_stage <=> waybill_run_stage : map wharf_stage_convert <=> wharf_stage_read,
    wharf_state <=> waybill_state : map wharf_state_convert <=> wharf_state_read,
    wharf_run_message <=> waybill_run_message,
    wharf_run_fraction <=> waybill_run_fraction,
    wharf_run_code <=> waybill_run_code,
});

wharf_record_convert!(
    wharf_media_convert, pub(super) wharf_media_read, WharfMedia <=> NotarySummary {
    wharf_media_duration <=> notary_summary_duration,
    wharf_media_video <=> notary_summary_video : map wharf_presence_convert <=> wharf_presence_read,
    wharf_media_audio <=> notary_summary_audio : map wharf_presence_convert <=> wharf_presence_read,
    wharf_media_size <=> notary_summary_size : map wharf_size_convert <=> wharf_size_read,
    wharf_media_origin <=> notary_summary_origin,
    wharf_media_coding <=> notary_summary_coding,
    wharf_audio_coding <=> notary_audio_coding,
    wharf_media_bitrate <=> notary_summary_bitrate,
    wharf_media_rate <=> notary_summary_rate : opt wharf_ratio_convert <=> wharf_ratio_read,
    wharf_media_samplerate <=> notary_summary_samplerate,
    wharf_media_pixel <=> notary_summary_pixel,
    wharf_media_range <=> notary_summary_range,
    wharf_media_aspect <=> notary_summary_aspect : opt wharf_ratio_convert <=> wharf_ratio_read,
    wharf_media_rotation <=> notary_summary_rotation,
});

wharf_record_convert!(
    pub(super) wharf_item_convert, pub(super) wharf_item_read, WharfItem <=> WaybillItem {
    wharf_identity <=> waybill_identity,
    wharf_batch <=> waybill_batch,
    wharf_kind <=> waybill_kind : map wharf_kind_convert <=> wharf_kind_read,
    wharf_source <=> waybill_source,
    wharf_origin <=> waybill_origin,
    wharf_end <=> waybill_end,
    wharf_output_name <=> waybill_output_name,
    wharf_output_path <=> waybill_output_path,
    wharf_output <=> waybill_output : map wharf_encoding_convert <=> wharf_encoding_build,
    wharf_crop <=> waybill_crop : map wharf_crop_convert <=> wharf_crop_read,
    wharf_video <=> waybill_video : map wharf_color_convert <=> wharf_color_read,
    wharf_audio <=> waybill_audio : map wharf_audio_convert <=> wharf_audio_read,
    wharf_merge_sources <=> waybill_merge_sources,
    wharf_dossiers <=> waybill_dossiers : vec wharf_finding_convert <=> wharf_finding_read,
    wharf_fix <=> waybill_fix : map wharf_fix_convert <=> wharf_fix_read,
    wharf_time <=> waybill_time : map wharf_moment_convert <=> wharf_moment_read,
    wharf_source_bytes <=> waybill_source_bytes,
    wharf_merge_bytes <=> waybill_merge_bytes,
    wharf_source_media <=> waybill_source_media : opt wharf_media_convert <=> wharf_media_read,
    wharf_run_state <=> waybill_run_state : map wharf_run_convert <=> wharf_run_read,
    wharf_tracks <=> waybill_tracks : opt_vec wharf_track_convert <=> wharf_track_read,
});

fn wharf_size_convert(wharf_value: WharfSize) -> NotarySize {
    match wharf_value {
        WharfSize::WharfSizeAbsence => NotarySize::NotarySizeAbsence,
        WharfSize::WharfSizeFraction => NotarySize::NotarySizeFraction,
        WharfSize::WharfSizeDimensions {
            wharf_size_width,
            wharf_size_height,
        } => NotarySize::NotarySizeDimensions {
            notary_size_width: wharf_size_width,
            notary_size_height: wharf_size_height,
        },
        WharfSize::WharfSizeMultiplicity {
            wharf_size_width,
            wharf_size_height,
        } => NotarySize::NotarySizeMultiplicity {
            notary_size_width: wharf_size_width,
            notary_size_height: wharf_size_height,
        },
    }
}

fn wharf_size_read(wharf_value: NotarySize) -> WharfSize {
    match wharf_value {
        NotarySize::NotarySizeAbsence => WharfSize::WharfSizeAbsence,
        NotarySize::NotarySizeFraction => WharfSize::WharfSizeFraction,
        NotarySize::NotarySizeDimensions {
            notary_size_width,
            notary_size_height,
        } => WharfSize::WharfSizeDimensions {
            wharf_size_width: notary_size_width,
            wharf_size_height: notary_size_height,
        },
        NotarySize::NotarySizeMultiplicity {
            notary_size_width,
            notary_size_height,
        } => WharfSize::WharfSizeMultiplicity {
            wharf_size_width: notary_size_width,
            wharf_size_height: notary_size_height,
        },
    }
}
