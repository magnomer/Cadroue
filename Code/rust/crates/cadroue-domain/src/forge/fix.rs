use alloc::string::String;

use crate::forge::contract::job_process::{JobProcessRecipe, JobProcessRepair, JobProcessSalvage};
use crate::waybill::contract::{
    PathologistKind, PathologistRecovery, WaybillDirective, WaybillDossier, WaybillTiming,
};

const FORGE_CODED_ENCODER: &str = "libx264";
const FORGE_CODED_FLAG: &str = "+discardcorrupt+genpts";
const FORGE_CODED_DETECTION: &str = "ignore_err";
const FORGE_TRANSPORT_MUXER: &str = "mpegts";

pub(super) fn forge_repair_build(
    forge_dossier: &WaybillDossier,
    forge_input: &str,
    forge_output: &str,
    forge_extension: &str,
    forge_encoder: Option<&str>,
) -> Option<JobProcessRecipe> {
    if forge_dossier.dossier_kind == PathologistKind::PathologistSliceFault
        || forge_dossier.dossier_recovery == PathologistRecovery::PathologistUnresolvedRestoration
    {
        return None;
    }

    let mut forge_repair = JobProcessRepair {
        job_repair_input: String::from(forge_input),
        job_repair_output: String::from(forge_output),
        job_repair_flag: None,
        job_repair_detection: None,
        job_repair_encoder: None,
        job_repair_argument: None,
        job_repair_muxer: None,
        job_repair_header: forge_header_check(forge_extension),
    };
    match forge_dossier.dossier_kind {
        PathologistKind::PathologistKindTransport => {
            forge_repair.job_repair_muxer = Some(String::from(FORGE_TRANSPORT_MUXER));
            forge_repair.job_repair_header = false;
        }
        PathologistKind::PathologistKindFraming | PathologistKind::PathologistKindConfiguration => {
            forge_repair.job_repair_argument =
                forge_directive_read(forge_dossier.dossier_directive);
        }
        PathologistKind::PathologistKindTiming => {
            forge_repair.job_repair_flag = forge_flag_build(forge_dossier.dossier_timing);
        }
        PathologistKind::PathologistCodedFault => {
            forge_repair.job_repair_flag = forge_flag_build(forge_dossier.dossier_timing)
                .or_else(|| Some(String::from(FORGE_CODED_FLAG)));
            forge_repair.job_repair_detection = Some(String::from(FORGE_CODED_DETECTION));
            forge_repair.job_repair_encoder = Some(forge_encoder_read(forge_encoder));
        }
        _ => {}
    }

    Some(JobProcessRecipe::JobRepairRecipe(forge_repair))
}

pub(super) fn forge_verification_build(forge_input: &str) -> JobProcessRecipe {
    JobProcessRecipe::JobVerificationRecipe {
        job_recipe_input: String::from(forge_input),
    }
}

pub(super) fn forge_salvage_build(
    forge_input: &str,
    forge_origin: f64,
    forge_length: f64,
    forge_output: &str,
) -> JobProcessRecipe {
    let forge_value_normalize = |forge_value: f64| {
        if forge_value.is_finite() && forge_value > 0.0 {
            forge_value
        } else {
            0.0
        }
    };
    JobProcessRecipe::JobSalvageRecipe(JobProcessSalvage {
        job_salvage_input: String::from(forge_input),
        job_salvage_origin: forge_value_normalize(forge_origin),
        job_salvage_length: forge_value_normalize(forge_length),
        job_salvage_output: String::from(forge_output),
    })
}

fn forge_header_check(forge_extension: &str) -> bool {
    ["mp4", "m4v", "m4a", "mov"]
        .iter()
        .any(|forge_item| forge_extension.eq_ignore_ascii_case(forge_item))
}

fn forge_directive_read(forge_directive: WaybillDirective) -> Option<String> {
    let forge_word = match forge_directive {
        WaybillDirective::WaybillDirectiveAbsence => return None,
        WaybillDirective::WaybillDirectiveDump => "dump_extra",
        WaybillDirective::WaybillDirectiveExtraction => "extract_extradata",
        WaybillDirective::WaybillStandardAnnex => "h264_mp4toannexb",
        WaybillDirective::WaybillEfficiencyAnnex => "hevc_mp4toannexb",
    };
    Some(String::from(forge_word))
}

fn forge_flag_build(forge_timing: WaybillTiming) -> Option<String> {
    let mut forge_flags = String::new();
    for (forge_flag, forge_token) in [
        (forge_timing.waybill_timing_discard, "+discardcorrupt"),
        (forge_timing.waybill_timing_presentation, "+genpts"),
        (forge_timing.waybill_timing_decoding, "+igndts"),
        (forge_timing.waybill_timing_tolerance, "+ignidx"),
    ] {
        if forge_flag {
            forge_flags.push_str(forge_token);
        }
    }
    (!forge_flags.is_empty()).then_some(forge_flags)
}

fn forge_encoder_read(forge_encoder: Option<&str>) -> String {
    match forge_encoder.map(str::trim) {
        Some(forge_name) if !forge_name.is_empty() => String::from(forge_name),
        _ => String::from(FORGE_CODED_ENCODER),
    }
}
