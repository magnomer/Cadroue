use super::representation::{depot_record_build, depot_variant_build};
use cadroue_domain::waybill::contract::{
    MenderIntent, MenderOperation, MenderSalvage, MenderSalvageBasis, MenderSalvageMode,
    PathologistKind, PathologistRecovery, WaybillCategory, WaybillDirective, WaybillDossier,
    WaybillPreservation, WaybillTiming, WaybillValidation,
};

depot_variant_build!(
    depot_kind_format,
    depot_kind_parse,
    PathologistKind,
    [
        PathologistKindContainer,
        PathologistKindTruncation,
        PathologistKindTransport,
        PathologistKindMetadata,
        PathologistKindIndex,
        PathologistKindFraming,
        PathologistKindConfiguration,
        PathologistKindTiming,
        PathologistSecondaryFault,
        PathologistSliceFault,
        PathologistCodedFault,
    ]
);

depot_variant_build!(
    depot_restoration_format,
    depot_restoration_parse,
    PathologistRecovery,
    [
        PathologistFullRestoration,
        PathologistPrefixRestoration,
        PathologistDerivedRestoration,
        PathologistLossyRestoration,
        PathologistUnresolvedRestoration,
    ]
);

depot_variant_build!(
    depot_preservation_format,
    depot_preservation_parse,
    WaybillPreservation,
    [
        WaybillExactPreservation,
        WaybillPreservationPacket,
        WaybillCodedPreservation,
        WaybillDecodedPreservation,
        WaybillPreservationLoss,
        WaybillPreservationApproximation,
        WaybillPreservationUncertainty,
    ]
);

depot_variant_build!(
    depot_validation_format,
    depot_validation_parse,
    WaybillValidation,
    [
        WaybillValidationAbsence,
        WaybillValidationSuccess,
        WaybillValidationFailure,
        WaybillValidationIndeterminacy,
    ]
);

depot_variant_build!(
    depot_category_format,
    depot_category_parse,
    WaybillCategory,
    [
        WaybillCategoryEquivalence,
        WaybillCategoryContainer,
        WaybillCategoryTruncation,
        WaybillCategoryTransport,
        WaybillCategoryMetadata,
        WaybillCategoryIndex,
        WaybillCategoryPacket,
        WaybillCategoryConfiguration,
        WaybillCategoryTimeline,
        WaybillSecondaryCategory,
        WaybillSelectiveCategory,
        WaybillRecodedCategory,
    ]
);

depot_variant_build!(
    depot_directive_format,
    depot_directive_parse,
    WaybillDirective,
    [
        WaybillDirectiveAbsence,
        WaybillDirectiveDump,
        WaybillDirectiveExtraction,
        WaybillStandardAnnex,
        WaybillEfficiencyAnnex,
    ]
);

depot_record_build!(
    depot_timing_format,
    depot_timing_parse,
    WaybillTiming {
        waybill_timing_presentation: scalar,
        waybill_timing_decoding: scalar,
        waybill_timing_discard: scalar,
        waybill_timing_tolerance: scalar,
    }
);

depot_record_build!(pub(super) depot_finding_format, depot_finding_parse, WaybillDossier {
    dossier_kind: (depot_kind_format, depot_kind_parse),
    dossier_category: (depot_category_format, depot_category_parse),
    dossier_preservation: (depot_preservation_format, depot_preservation_parse),
    dossier_validation: (depot_validation_format, depot_validation_parse),
    dossier_recovery: (depot_restoration_format, depot_restoration_parse),
    dossier_confidence: float,
    dossier_evidence: scalar,
    dossier_offset: option_scalar,
    dossier_directive: (depot_directive_format, depot_directive_parse),
    dossier_timing: (depot_timing_format, depot_timing_parse),
});

depot_record_build!(
    depot_operation_format,
    depot_operation_parse,
    MenderOperation {
        mender_operation_kind: (depot_kind_format, depot_kind_parse),
        mender_operation_repair: scalar,
        mender_operation_persistence: scalar,
    }
);

depot_variant_build!(
    depot_mode_format,
    depot_mode_parse,
    MenderSalvageMode,
    [MenderSalvageReassembly, MenderSalvageSeparation,]
);

depot_variant_build!(
    depot_basis_format,
    depot_basis_parse,
    MenderSalvageBasis,
    [MenderSalvageOrigin, MenderRepairedBasis,]
);

depot_record_build!(
    depot_salvage_format,
    depot_salvage_parse,
    MenderSalvage {
        mender_salvage_activity: scalar,
        mender_salvage_mode: (depot_mode_format, depot_mode_parse),
        mender_salvage_basis: (depot_basis_format, depot_basis_parse),
        mender_salvage_persistence: scalar,
    }
);

depot_record_build!(pub(super) depot_intent_format, depot_intent_parse, MenderIntent {
    mender_intent_operations: (list: depot_operation_format, depot_operation_parse),
    mender_intent_salvage: (depot_salvage_format, depot_salvage_parse),
});
