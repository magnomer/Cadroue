pub mod contract;
mod probe;

use alloc::{string::String, sync::Arc, vec::Vec};
use core::sync::atomic::{AtomicBool, Ordering};

use cadroue_domain::roundsman::RoundsmanEntrance as RoundsmanDomain;
use cadroue_domain::roundsman::contract::{
    ManifestFilterReading, ManifestLocation, ManifestRefusal, RoundsmanContract as _, TrialRefusal,
};
use cadroue_domain::supply::DomainSupply;

use crate::marshal::MarshalEntrance;
use crate::marshal::contract::{MarshalContract as _, MarshalStatus, MarshalToken, MarshalWake};

use self::contract::{
    RoundsmanAnswer, RoundsmanContract, RoundsmanGroup, RoundsmanOperationRefusal, RoundsmanOrder,
    RoundsmanRefusal, RoundsmanReport, RoundsmanSettlement,
};

#[derive(Clone)]
pub struct RoundsmanEntrance {
    roundsman_supply: Arc<DomainSupply>,
    marshal_entrance: MarshalEntrance,
}

impl RoundsmanEntrance {
    pub(crate) fn roundsman_entrance_create(domain_supply: Arc<DomainSupply>) -> Self {
        let marshal_entrance = MarshalEntrance::marshal_entrance_create(Arc::clone(&domain_supply));
        Self {
            roundsman_supply: domain_supply,
            marshal_entrance,
        }
    }

    fn roundsman_probe_run(
        &self,
        roundsman_folder: &str,
        roundsman_cancellation: &(dyn Fn() -> bool + Send + Sync),
    ) -> Result<RoundsmanSettlement, RoundsmanRefusal> {
        let roundsman_order = probe::roundsman_order_build(roundsman_folder, true, Vec::new());
        match self
            .roundsman_supply
            .manifest_port
            .manifest_operation_run(&roundsman_order, roundsman_cancellation)
        {
            Ok(roundsman_answer) => Ok(roundsman_settlement_resolve(
                roundsman_answer
                    .manifest_answer_evidence
                    .manifest_evidence_revision,
                roundsman_answer.manifest_answer_location,
                roundsman_answer.manifest_answer_filters,
            )),
            Err(ManifestRefusal::ManifestUnavailabilityRefusal(_, roundsman_location))
            | Err(ManifestRefusal::ManifestRefusalExecution(_, roundsman_location)) => {
                if roundsman_cancellation() {
                    return Err(RoundsmanRefusal::RoundsmanRefusalCancellation);
                }
                Ok(roundsman_settlement_resolve(None, roundsman_location, None))
            }
            Err(ManifestRefusal::ManifestCancellationRefusal) => {
                Err(RoundsmanRefusal::RoundsmanRefusalCancellation)
            }
            Err(ManifestRefusal::ManifestDriftRefusal) => {
                Err(RoundsmanRefusal::RoundsmanRefusalDrift)
            }
        }
    }

    fn roundsman_case_run(
        &self,
        roundsman_folder: &str,
        roundsman_group: RoundsmanGroup,
        roundsman_encoder: Option<&str>,
        roundsman_cancellation: &(dyn Fn() -> bool + Send + Sync),
    ) -> Result<RoundsmanAnswer, RoundsmanOperationRefusal> {
        if roundsman_cancellation() {
            return Err(RoundsmanOperationRefusal::RoundsmanOperationCancellation);
        }
        let roundsman_trial = RoundsmanDomain::roundsman_case_resolve(
            probe::roundsman_case_convert(roundsman_group),
            roundsman_encoder,
        )
        .map_err(|roundsman_refusal| match roundsman_refusal {
            TrialRefusal::TrialAbsence => RoundsmanOperationRefusal::RoundsmanOperationAbsence,
            TrialRefusal::TrialRejection => RoundsmanOperationRefusal::RoundsmanOperationRejection,
        })?;
        let roundsman_order =
            probe::roundsman_order_build(roundsman_folder, false, alloc::vec![roundsman_trial]);
        let roundsman_answer = self
            .roundsman_supply
            .manifest_port
            .manifest_operation_run(&roundsman_order, roundsman_cancellation)
            .map_err(probe::roundsman_refusal_convert)?;
        Ok(RoundsmanAnswer {
            roundsman_answer_rows: roundsman_answer
                .manifest_answer_rows
                .into_iter()
                .map(probe::roundsman_row_convert)
                .collect(),
            roundsman_answer_evidence: probe::roundsman_evidence_convert(
                roundsman_answer.manifest_answer_evidence,
            ),
        })
    }
}

impl RoundsmanContract for RoundsmanEntrance {
    fn roundsman_work_start(
        &self,
        roundsman_order: RoundsmanOrder,
        roundsman_wake: Option<MarshalWake<RoundsmanReport>>,
    ) -> Result<MarshalToken, String> {
        let roundsman_entrance = self.clone();
        let roundsman_cancellation = Arc::new(AtomicBool::new(false));
        self.marshal_entrance.marshal_task_start(
            roundsman_cancellation,
            move |roundsman_flag| {
                roundsman_order_run(&roundsman_entrance, roundsman_order, roundsman_flag)
            },
            roundsman_wake,
        )
    }

    fn roundsman_work_cancel(&self, roundsman_token: MarshalToken) -> MarshalStatus {
        self.marshal_entrance.marshal_task_cancel(roundsman_token)
    }

    fn roundsman_work_clear(&self, roundsman_token: MarshalToken) -> MarshalStatus {
        self.marshal_entrance.marshal_task_clear(roundsman_token)
    }

    fn roundsman_drain_run(
        &self,
        roundsman_token_list: &[MarshalToken],
        roundsman_timeout: u64,
    ) -> Vec<MarshalStatus> {
        self.marshal_entrance
            .marshal_drain_run(roundsman_token_list, roundsman_timeout)
    }

    fn roundsman_absence_create(&self) -> RoundsmanSettlement {
        roundsman_settlement_resolve(None, ManifestLocation::ManifestLocationSearch, None)
    }
}

fn roundsman_settlement_resolve(
    roundsman_revision: Option<String>,
    roundsman_location: ManifestLocation,
    roundsman_filters: Option<ManifestFilterReading>,
) -> RoundsmanSettlement {
    let roundsman_finding = RoundsmanDomain::roundsman_finding_resolve(
        roundsman_revision.as_deref(),
        roundsman_filters.as_ref(),
    );
    probe::roundsman_settlement_create(
        roundsman_revision,
        roundsman_location,
        roundsman_finding,
        roundsman_filters.as_ref(),
    )
}

fn roundsman_order_run(
    roundsman_entrance: &RoundsmanEntrance,
    roundsman_order: RoundsmanOrder,
    roundsman_cancellation: Arc<AtomicBool>,
) -> Option<RoundsmanReport> {
    if roundsman_cancellation.load(Ordering::SeqCst) {
        return None;
    }
    let roundsman_cancel_check = || roundsman_cancellation.load(Ordering::SeqCst);
    match roundsman_order {
        RoundsmanOrder::RoundsmanProbeOrder {
            roundsman_order_folder,
        } => {
            let roundsman_result = roundsman_entrance
                .roundsman_probe_run(&roundsman_order_folder, &roundsman_cancel_check);
            if roundsman_cancellation.load(Ordering::SeqCst)
                || matches!(
                    roundsman_result,
                    Err(RoundsmanRefusal::RoundsmanRefusalCancellation)
                )
            {
                return None;
            }
            Some(RoundsmanReport::RoundsmanProbeNotice(roundsman_result))
        }
        RoundsmanOrder::RoundsmanCaseOrder {
            roundsman_order_folder,
            roundsman_order_revision,
            roundsman_order_group,
            roundsman_order_encoder,
        } => {
            let roundsman_result = roundsman_entrance.roundsman_case_run(
                &roundsman_order_folder,
                roundsman_order_group,
                roundsman_order_encoder.as_deref(),
                &roundsman_cancel_check,
            );
            if roundsman_cancellation.load(Ordering::SeqCst)
                || matches!(
                    roundsman_result,
                    Err(RoundsmanOperationRefusal::RoundsmanOperationCancellation)
                )
            {
                return None;
            }
            Some(RoundsmanReport::RoundsmanCaseNotice {
                roundsman_notice_revision: roundsman_order_revision,
                roundsman_notice_answer: roundsman_result,
            })
        }
    }
}
