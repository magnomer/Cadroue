pub mod contract;
mod finding;

use alloc::{string::String, sync::Arc, vec::Vec};
use core::sync::atomic::{AtomicBool, Ordering};

use cadroue_domain::forge::{ForgeEntrance, contract::ForgeContract as _};
use cadroue_domain::supply::DomainSupply;
use cadroue_domain::surveyor::SurveyorEntrance;
use cadroue_domain::surveyor::contract::{
    CalibratorBounds, SurveyorContract as _, SurveyorFinding,
    WatchmanRefusal as WatchmanScanRefusal,
};

use crate::marshal::MarshalEntrance;
use crate::marshal::contract::{MarshalContract as _, MarshalStatus, MarshalToken, MarshalWake};

use self::contract::{
    WatchmanAxis, WatchmanBounds, WatchmanContract, WatchmanExit, WatchmanFraction, WatchmanOrder,
    WatchmanPiece, WatchmanRefusal, WatchmanReply, WatchmanStage,
};

#[derive(Clone)]
pub struct WatchmanEntrance {
    watchman_supply: Arc<DomainSupply>,
    marshal_entrance: MarshalEntrance,
}

impl WatchmanEntrance {
    pub(crate) fn watchman_entrance_create(domain_supply: Arc<DomainSupply>) -> Self {
        let marshal_entrance = MarshalEntrance::marshal_entrance_create(Arc::clone(&domain_supply));
        Self {
            watchman_supply: domain_supply,
            marshal_entrance,
        }
    }

    fn watchman_stage_scan(
        &self,
        watchman_order: &WatchmanOrder,
        watchman_stage: &WatchmanStage,
        watchman_cancellation: &(dyn Fn() -> bool + Send + Sync),
        watchman_fraction: &dyn Fn(f64),
    ) -> Result<SurveyorFinding, WatchmanRefusal> {
        let watchman_threshold = match *watchman_stage {
            WatchmanStage::WatchmanStageScene {
                watchman_stage_sensitivity,
                ..
            } => SurveyorEntrance::surveyor_threshold_resolve(watchman_stage_sensitivity).map_err(
                |_| {
                    WatchmanRefusal::WatchmanRefusalFailure(String::from(
                        "Scene sensitivity is invalid.",
                    ))
                },
            )?,
            _ => 0.0,
        };
        let watchman_scan_order = finding::watchman_order_build(watchman_order);
        let watchman_pass = finding::watchman_pass_build(watchman_stage, watchman_threshold);
        let watchman_reading = self
            .watchman_supply
            .watchman_scan_port
            .watchman_pass_scan(
                &watchman_scan_order,
                &watchman_pass,
                watchman_cancellation,
                watchman_fraction,
            )
            .map_err(|watchman_refusal| match watchman_refusal {
                WatchmanScanRefusal::WatchmanRefusalCancellation => {
                    WatchmanRefusal::WatchmanRefusalCancellation
                }
                WatchmanScanRefusal::WatchmanRefusalFailure(watchman_message) => {
                    WatchmanRefusal::WatchmanRefusalFailure(watchman_message)
                }
                WatchmanScanRefusal::WatchmanRefusalExit {
                    watchman_exit_code,
                    watchman_exit_detail,
                } => {
                    let watchman_reading = ForgeEntrance::forge_exit_read(watchman_exit_code);
                    WatchmanRefusal::WatchmanRefusalExit(
                        WatchmanExit {
                            watchman_exit_code: watchman_reading.forge_exit_code,
                            watchman_exit_key: watchman_reading.forge_exit_key,
                            watchman_exit_symbol: watchman_reading.forge_exit_symbol,
                            watchman_exit_visibility: watchman_reading.forge_exit_visibility,
                        },
                        watchman_exit_detail,
                    )
                }
            })?;
        finding::watchman_finding_build(watchman_stage, watchman_reading)
    }

    fn watchman_findings_combine(
        &self,
        watchman_findings: Vec<SurveyorFinding>,
        watchman_duration: f64,
    ) -> Result<Vec<WatchmanPiece>, WatchmanRefusal> {
        let watchman_span = SurveyorEntrance::surveyor_span_resolve(watchman_duration);
        let watchman_harvest =
            SurveyorEntrance::surveyor_finding_resolve(watchman_findings, watchman_span);
        SurveyorEntrance::surveyor_combine_resolve(
            &[],
            &watchman_harvest.surveyor_harvest_exclusions,
            &watchman_harvest.surveyor_harvest_inclusions,
            &watchman_harvest.surveyor_harvest_boundaries,
            watchman_span,
        )
        .map(|watchman_pieces| {
            watchman_pieces
                .into_iter()
                .map(finding::watchman_piece_convert)
                .collect()
        })
        .map_err(finding::watchman_refusal_resolve)
    }
}

impl WatchmanContract for WatchmanEntrance {
    fn watchman_work_start(
        &self,
        watchman_order: WatchmanOrder,
        watchman_fraction: WatchmanFraction,
        watchman_wake: Option<MarshalWake<WatchmanReply>>,
    ) -> Result<MarshalToken, String> {
        let watchman_entrance = self.clone();
        let watchman_cancellation = Arc::new(AtomicBool::new(false));
        self.marshal_entrance.marshal_task_start(
            watchman_cancellation,
            move |watchman_flag| {
                watchman_order_run(
                    &watchman_entrance,
                    &watchman_order,
                    &watchman_flag,
                    watchman_fraction.as_ref(),
                )
            },
            watchman_wake,
        )
    }

    fn watchman_work_cancel(&self, watchman_token: MarshalToken) -> MarshalStatus {
        self.marshal_entrance.marshal_task_cancel(watchman_token)
    }

    fn watchman_drain_run(
        &self,
        watchman_token_list: &[MarshalToken],
        watchman_timeout: u64,
    ) -> Vec<MarshalStatus> {
        self.marshal_entrance
            .marshal_drain_run(watchman_token_list, watchman_timeout)
    }

    fn watchman_bounds_read(watchman_axis: WatchmanAxis) -> WatchmanBounds {
        let (watchman_bounds_minimum, watchman_bounds_maximum, watchman_bounds_default) =
            match SurveyorEntrance::surveyor_bounds_read(finding::watchman_axis_convert(
                watchman_axis,
            )) {
                CalibratorBounds::CalibratorBoundsInclusion {
                    calibrator_bounds_minimum,
                    calibrator_bounds_maximum,
                    calibrator_bounds_default,
                } => (
                    calibrator_bounds_minimum,
                    calibrator_bounds_maximum,
                    calibrator_bounds_default,
                ),
                CalibratorBounds::CalibratorBoundsExclusion {
                    calibrator_bounds_minimum,
                    calibrator_bounds_limit,
                    calibrator_bounds_default,
                } => (
                    calibrator_bounds_minimum,
                    calibrator_bounds_limit,
                    calibrator_bounds_default,
                ),
            };
        WatchmanBounds {
            watchman_bounds_minimum,
            watchman_bounds_maximum,
            watchman_bounds_default,
        }
    }
}

fn watchman_order_run(
    watchman_entrance: &WatchmanEntrance,
    watchman_order: &WatchmanOrder,
    watchman_cancellation: &AtomicBool,
    watchman_fraction: &dyn Fn(f64),
) -> Option<WatchmanReply> {
    if watchman_cancellation.load(Ordering::SeqCst) {
        return None;
    }
    let watchman_total = watchman_order.watchman_order_stages.len().max(1) as f64;
    let mut watchman_findings = Vec::with_capacity(watchman_order.watchman_order_stages.len());
    for (watchman_index, watchman_stage) in watchman_order.watchman_order_stages.iter().enumerate()
    {
        if watchman_cancellation.load(Ordering::SeqCst) {
            return None;
        }
        let watchman_base = watchman_index as f64;
        let watchman_stage_result = watchman_entrance.watchman_stage_scan(
            watchman_order,
            watchman_stage,
            &|| watchman_cancellation.load(Ordering::SeqCst),
            &|watchman_value| {
                watchman_fraction((watchman_base + watchman_value) * watchman_total.recip());
            },
        );
        match watchman_stage_result {
            Ok(watchman_finding) => watchman_findings.push(watchman_finding),
            Err(WatchmanRefusal::WatchmanRefusalCancellation) => return None,
            Err(watchman_refusal) => return Some(Err(watchman_refusal)),
        }
    }
    if watchman_cancellation.load(Ordering::SeqCst) {
        return None;
    }
    watchman_fraction(1.0);
    Some(
        watchman_entrance
            .watchman_findings_combine(watchman_findings, watchman_order.watchman_order_duration),
    )
}
