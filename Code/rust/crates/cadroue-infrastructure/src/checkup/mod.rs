pub mod contract;
mod facts;

use alloc::{format, string::String, sync::Arc, vec::Vec};

use cadroue_domain::notary::contract::{NotaryAcquisitionPort, NotarySource};
use cadroue_domain::waybill::contract::{CheckupReading, CheckupRefusal, CheckupScanPort};

use crate::checkup::contract::CheckupContract;
use crate::checkup::facts::CheckupOutcome;
use crate::courier::contract::{
    COURIER_PIPE_MILLISECONDS, COURIER_SLICE_MILLISECONDS, COURIER_WAIT_MILLISECONDS,
    CourierStreamEnd, CourierStreamOrder, CourierStreamPort, CourierStreamSink,
};
use crate::wicket::WicketEntrance;
use crate::wicket::contract::{WicketContract as _, WicketPort};

pub struct CheckupEntrance {
    checkup_entrance_runner: Arc<dyn CourierStreamPort>,
    checkup_entrance_probe: Arc<dyn NotaryAcquisitionPort>,
    checkup_entrance_gate: Arc<dyn WicketPort>,
}

impl CheckupContract for CheckupEntrance {
    fn checkup_entrance_create(
        checkup_runner: Arc<dyn CourierStreamPort>,
        checkup_probe: Arc<dyn NotaryAcquisitionPort>,
        checkup_gate: Arc<dyn WicketPort>,
    ) -> Self {
        CheckupEntrance {
            checkup_entrance_runner: checkup_runner,
            checkup_entrance_probe: checkup_probe,
            checkup_entrance_gate: checkup_gate,
        }
    }
}

impl CheckupScanPort for CheckupEntrance {
    fn checkup_source_scan(
        &self,
        checkup_encoder: &str,
        checkup_probe: &str,
        checkup_path: &str,
        checkup_cancellation: &(dyn Fn() -> bool + Send + Sync),
    ) -> Result<CheckupReading, CheckupRefusal> {
        WicketEntrance.wicket_work_apply(
            self.checkup_entrance_gate.as_ref(),
            checkup_cancellation,
            || CheckupRefusal::CheckupRefusalCancellation,
            || {
                if checkup_path.trim().is_empty() {
                    return Err(CheckupRefusal::CheckupRefusalFailure(String::from(
                        "Diagnosis source is missing or unreadable.",
                    )));
                }
                self.checkup_passes_run(
                    checkup_encoder,
                    checkup_probe,
                    checkup_path,
                    checkup_cancellation,
                )
            },
        )
    }
}

impl CheckupEntrance {
    fn checkup_passes_run(
        &self,
        checkup_encoder: &str,
        checkup_probe: &str,
        checkup_path: &str,
        checkup_cancellation: &(dyn Fn() -> bool + Send + Sync),
    ) -> Result<CheckupReading, CheckupRefusal> {
        let (checkup_observation, checkup_probe_detail) =
            match self.checkup_entrance_probe.notary_observation_read(
                checkup_probe,
                NotarySource {
                    notary_source_path: String::from(checkup_path),
                },
                checkup_cancellation,
            ) {
                Ok(checkup_observation) => (Some(checkup_observation), String::new()),
                Err(checkup_refusal) => match facts::checkup_refusal_resolve(checkup_refusal) {
                    Ok(checkup_detail) => (None, checkup_detail),
                    Err(checkup_error) => return Err(checkup_error),
                },
            };

        let checkup_run = |checkup_stage| {
            self.checkup_stage_run(
                checkup_encoder,
                checkup_path,
                checkup_stage,
                checkup_cancellation,
            )
        };
        let Some(checkup_observation) = checkup_observation else {
            let (_, checkup_stream_detail) = checkup_run(CheckupStage::CheckupStageStream)?;
            return Ok(facts::checkup_facts_build(
                None,
                &checkup_probe_detail,
                &checkup_stream_detail,
            ));
        };

        let (checkup_stream_flag, checkup_stream_detail) =
            checkup_run(CheckupStage::CheckupStageStream)?;
        let (checkup_linear_flag, _) = checkup_run(CheckupStage::CheckupLinearStage)?;
        let (checkup_boundary_flag, checkup_boundary_detail) =
            checkup_run(CheckupStage::CheckupStageBoundary)?;
        let (checkup_secondary_flag, _) = checkup_run(CheckupStage::CheckupSecondaryStage)?;
        let checkup_outcome = CheckupOutcome {
            checkup_stream_flag,
            checkup_stream_detail,
            checkup_linear_flag,
            checkup_boundary_flag,
            checkup_boundary_detail,
            checkup_secondary_flag,
            checkup_coded_flag: !facts::checkup_video_check(&checkup_observation)
                || checkup_run(CheckupStage::CheckupCodedStage)?.0,
            checkup_slice_flag: !facts::checkup_slice_check(&checkup_observation)
                || checkup_run(CheckupStage::CheckupStageSlice)?.0,
        };
        Ok(facts::checkup_facts_build(
            Some((&checkup_observation, &checkup_outcome)),
            &checkup_probe_detail,
            &checkup_outcome.checkup_stream_detail,
        ))
    }

    fn checkup_stage_run(
        &self,
        checkup_encoder: &str,
        checkup_path: &str,
        checkup_stage: CheckupStage,
        checkup_cancellation: &(dyn Fn() -> bool + Send + Sync),
    ) -> Result<(bool, String), CheckupRefusal> {
        const CHECKUP_DETAIL_LIMIT: usize = 16_384;
        if checkup_cancellation() {
            return Err(CheckupRefusal::CheckupRefusalCancellation);
        }
        let checkup_stream_order = CourierStreamOrder {
            courier_stream_executable: String::from(checkup_encoder),
            courier_stream_arguments: checkup_stage_build(checkup_stage, checkup_path),
            courier_stream_level: String::new(),
            courier_stream_slice: COURIER_SLICE_MILLISECONDS,
            courier_stream_timeout: COURIER_WAIT_MILLISECONDS,
            courier_stream_drain: COURIER_PIPE_MILLISECONDS,
        };
        let mut checkup_detail = String::new();
        let mut checkup_sink = CourierStreamSink {
            courier_stream_output: &mut |_| {},
            courier_stream_diagnostic: &mut |checkup_line| {
                if !checkup_line.is_empty() && checkup_detail.len() < CHECKUP_DETAIL_LIMIT {
                    if !checkup_detail.is_empty() {
                        checkup_detail.push('\n');
                    }
                    checkup_detail.push_str(&String::from_utf8_lossy(checkup_line));
                }
            },
        };
        let checkup_outcome = self.checkup_entrance_runner.courier_stream_run(
            &checkup_stream_order,
            &mut checkup_sink,
            checkup_cancellation,
        );
        match checkup_outcome.courier_stream_end {
            CourierStreamEnd::CourierStreamStoppage => {
                Err(CheckupRefusal::CheckupRefusalCancellation)
            }
            CourierStreamEnd::CourierStreamRefusal(checkup_error)
            | CourierStreamEnd::CourierStreamUncertainty(checkup_error) => {
                Err(CheckupRefusal::CheckupRefusalFailure(checkup_error))
            }
            CourierStreamEnd::CourierStreamExit(0) => {
                if let Some(checkup_error) = checkup_outcome
                    .courier_stream_output
                    .or(checkup_outcome.courier_stream_diagnostic)
                {
                    return Err(CheckupRefusal::CheckupRefusalFailure(checkup_error));
                }
                Ok((true, checkup_detail))
            }
            CourierStreamEnd::CourierStreamExit(_) => Ok((false, checkup_detail)),
        }
    }
}

#[derive(Clone, Copy)]
enum CheckupStage {
    CheckupStageStream,
    CheckupLinearStage,
    CheckupStageBoundary,
    CheckupSecondaryStage,
    CheckupCodedStage,
    CheckupStageSlice,
}

fn checkup_stage_build(checkup_stage: CheckupStage, checkup_path: &str) -> Vec<String> {
    const CHECKUP_PREFIX: &[&str] = &["-hide_banner", "-nostdin", "-v", "error", "-xerror"];
    const CHECKUP_COPY_ARGUMENTS: &[&str] = &["-map", "0", "-c", "copy"];
    const CHECKUP_VIDEO_ARGUMENTS: &[&str] = &["-an", "-map", "0:v?"];
    const CHECKUP_SUFFIX: &[&str] = &["-f", "null", "-"];

    let (checkup_prefix, checkup_suffix): (&[&str], &[&str]) = match checkup_stage {
        CheckupStage::CheckupStageStream => (&[], CHECKUP_COPY_ARGUMENTS),
        CheckupStage::CheckupLinearStage => (&["-fflags", "+ignidx"], CHECKUP_COPY_ARGUMENTS),
        CheckupStage::CheckupStageBoundary => (&["-sseof", "-1"], CHECKUP_COPY_ARGUMENTS),
        CheckupStage::CheckupSecondaryStage => {
            (&[], &["-map", "0:s?", "-map", "0:d?", "-c", "copy"])
        }
        CheckupStage::CheckupCodedStage => (&["-err_detect", "+explode"], CHECKUP_VIDEO_ARGUMENTS),
        CheckupStage::CheckupStageSlice => (
            &["-err_detect", "+crccheck+explode"],
            CHECKUP_VIDEO_ARGUMENTS,
        ),
    };
    let checkup_source = format!("file:{checkup_path}");
    [
        CHECKUP_PREFIX,
        checkup_prefix,
        &["-protocol_whitelist", "file", "-i", &checkup_source],
        checkup_suffix,
        CHECKUP_SUFFIX,
    ]
    .into_iter()
    .flatten()
    .map(|checkup_item| String::from(*checkup_item))
    .collect()
}
