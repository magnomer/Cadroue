pub mod contract;
mod conversion;

use alloc::{string::String, sync::Arc, vec::Vec};
use core::sync::atomic::{AtomicBool, Ordering};

use cadroue_domain::nomenclator::contract::NomenclatorBinary;
use cadroue_domain::notary::NotaryEntrance;
use cadroue_domain::notary::contract::{NotaryContract as _, NotarySource};
use cadroue_domain::supply::DomainSupply;

use crate::marshal::MarshalEntrance;
use crate::marshal::contract::{MarshalContract as _, MarshalStatus, MarshalToken, MarshalWake};

use self::contract::{
    SubsidiaryContract, SubsidiaryDiagnostic, SubsidiaryObservation, SubsidiaryOrder,
    SubsidiaryRefusal, SubsidiaryReport,
};

#[derive(Clone)]
pub struct SubsidiaryEntrance {
    subsidiary_supply: Arc<DomainSupply>,
    marshal_entrance: MarshalEntrance,
}

impl SubsidiaryEntrance {
    pub(crate) fn subsidiary_entrance_create(domain_supply: Arc<DomainSupply>) -> Self {
        let marshal_entrance = MarshalEntrance::marshal_entrance_create(Arc::clone(&domain_supply));
        Self {
            subsidiary_supply: domain_supply,
            marshal_entrance,
        }
    }
}

impl SubsidiaryContract for SubsidiaryEntrance {
    fn subsidiary_work_start(
        &self,
        subsidiary_order: SubsidiaryOrder,
        subsidiary_wake: Option<MarshalWake<SubsidiaryReport>>,
    ) -> Result<MarshalToken, String> {
        let subsidiary_entrance = self.clone();
        let subsidiary_cancellation = Arc::new(AtomicBool::new(false));
        self.marshal_entrance.marshal_task_start(
            subsidiary_cancellation,
            move |subsidiary_flag| {
                subsidiary_order_run(&subsidiary_entrance, subsidiary_order, subsidiary_flag)
            },
            subsidiary_wake,
        )
    }

    fn subsidiary_work_cancel(&self, subsidiary_token: MarshalToken) -> MarshalStatus {
        self.marshal_entrance.marshal_task_cancel(subsidiary_token)
    }

    fn subsidiary_work_clear(&self, subsidiary_token: MarshalToken) -> MarshalStatus {
        self.marshal_entrance.marshal_task_clear(subsidiary_token)
    }

    fn subsidiary_drain_run(
        &self,
        subsidiary_token_list: &[MarshalToken],
        subsidiary_timeout: u64,
    ) -> Vec<MarshalStatus> {
        self.marshal_entrance
            .marshal_drain_run(subsidiary_token_list, subsidiary_timeout)
    }
}

fn subsidiary_observation_read(
    subsidiary_entrance: &SubsidiaryEntrance,
    subsidiary_probe: &str,
    subsidiary_source: String,
    subsidiary_cancellation: &(dyn Fn() -> bool + Send + Sync),
) -> Result<SubsidiaryObservation, SubsidiaryRefusal> {
    if subsidiary_cancellation() {
        return Err(SubsidiaryRefusal::SubsidiaryRefusalCancellation);
    }
    let subsidiary_observation = subsidiary_entrance
        .subsidiary_supply
        .notary_acquisition_port
        .notary_observation_read(
            subsidiary_probe,
            NotarySource {
                notary_source_path: subsidiary_source,
            },
            subsidiary_cancellation,
        )
        .map_err(|subsidiary_refusal| {
            conversion::subsidiary_refusal_resolve(subsidiary_refusal, subsidiary_cancellation())
        })?;
    if subsidiary_cancellation() {
        return Err(SubsidiaryRefusal::SubsidiaryRefusalCancellation);
    }
    let subsidiary_tracks = conversion::subsidiary_tracks_convert(&subsidiary_observation);
    let subsidiary_channel = conversion::subsidiary_channel_read(&subsidiary_observation);
    let subsidiary_summary = NotaryEntrance::notary_summary_resolve(subsidiary_observation)
        .map_err(|subsidiary_verdict| {
            SubsidiaryRefusal::SubsidiaryRefusalFault(conversion::subsidiary_fault_convert(
                subsidiary_verdict,
            ))
        })?;
    Ok(SubsidiaryObservation {
        subsidiary_observation_summary: conversion::subsidiary_summary_convert(
            subsidiary_summary,
            subsidiary_channel,
        ),
        subsidiary_observation_tracks: subsidiary_tracks,
    })
}

fn subsidiary_order_run(
    subsidiary_entrance: &SubsidiaryEntrance,
    subsidiary_order: SubsidiaryOrder,
    subsidiary_cancellation: Arc<AtomicBool>,
) -> Option<SubsidiaryReport> {
    if subsidiary_cancellation.load(Ordering::SeqCst) {
        return None;
    }
    let subsidiary_cancel_check = || subsidiary_cancellation.load(Ordering::SeqCst);
    match subsidiary_order {
        SubsidiaryOrder::SubsidiaryObservationOrder {
            subsidiary_order_path,
            subsidiary_order_folder,
        } => {
            let subsidiary_result = subsidiary_entrance
                .subsidiary_supply
                .nomenclator_path_port
                .nomenclator_binary_resolve(
                    &subsidiary_order_folder,
                    NomenclatorBinary::NomenclatorBinaryProbe,
                )
                .ok_or_else(|| {
                    SubsidiaryRefusal::SubsidiaryRefusalUnavailability(SubsidiaryDiagnostic)
                })
                .and_then(|subsidiary_probe| {
                    subsidiary_observation_read(
                        subsidiary_entrance,
                        &subsidiary_probe,
                        subsidiary_order_path,
                        &subsidiary_cancel_check,
                    )
                });
            if subsidiary_cancellation.load(Ordering::SeqCst)
                || matches!(
                    subsidiary_result,
                    Err(SubsidiaryRefusal::SubsidiaryRefusalCancellation)
                )
            {
                return None;
            }
            Some(SubsidiaryReport::SubsidiaryObservationNotice(
                subsidiary_result,
            ))
        }
    }
}
