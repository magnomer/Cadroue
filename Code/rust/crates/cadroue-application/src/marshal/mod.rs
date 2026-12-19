pub mod contract;

use alloc::boxed::Box;
use alloc::vec::Vec;
use alloc::{string::String, sync::Arc};
use core::sync::atomic::AtomicBool;

use cadroue_domain::marshal::contract::{
    MarshalNotice as MarshalSupplyNotice, MarshalStatus as MarshalSupplyStatus,
    MarshalWake as MarshalSupplyWake,
};
use cadroue_domain::supply::DomainSupply;

use self::contract::{MarshalAnswer, MarshalContract, MarshalStatus, MarshalToken, MarshalWake};

#[derive(Clone)]
pub struct MarshalEntrance {
    marshal_entrance_supply: Arc<DomainSupply>,
}

impl MarshalEntrance {
    pub(crate) fn marshal_entrance_create(domain_supply: Arc<DomainSupply>) -> Self {
        MarshalEntrance {
            marshal_entrance_supply: domain_supply,
        }
    }

    pub fn marshal_task_start<Item: Send + 'static>(
        &self,
        marshal_cancellation: Arc<AtomicBool>,
        marshal_job: impl FnOnce(Arc<AtomicBool>) -> Option<Item> + Send + 'static,
        marshal_wake: Option<MarshalWake<Item>>,
    ) -> Result<MarshalToken, String> {
        let marshal_value_wake = marshal_wake.clone();
        let marshal_supply_notice: Option<MarshalSupplyNotice> = marshal_wake.map(|marshal_wake| {
            Box::new(
                move |marshal_token: u64, marshal_status: MarshalSupplyStatus| {
                    let marshal_answer = match marshal_status {
                        MarshalSupplyStatus::MarshalPanic => MarshalAnswer::MarshalAnswerPanic,
                        _ => MarshalAnswer::MarshalAnswerCancellation,
                    };
                    marshal_wake(MarshalToken(marshal_token), marshal_answer);
                },
            ) as MarshalSupplyNotice
        });
        self.marshal_entrance_supply
            .marshal_port
            .marshal_task_start(
                Arc::clone(&marshal_cancellation),
                Box::new(move || {
                    let marshal_item = marshal_job(marshal_cancellation)?;
                    let marshal_delivery: MarshalSupplyWake =
                        Box::new(move |marshal_token: u64| {
                            if let Some(marshal_wake) = marshal_value_wake {
                                marshal_wake(
                                    MarshalToken(marshal_token),
                                    MarshalAnswer::MarshalAnswerValue(marshal_item),
                                );
                            }
                        });
                    Some(marshal_delivery)
                }),
                marshal_supply_notice,
            )
            .map(MarshalToken)
    }
}

impl MarshalContract for MarshalEntrance {
    fn marshal_task_clear(&self, marshal_token: MarshalToken) -> MarshalStatus {
        marshal_status_convert(
            self.marshal_entrance_supply
                .marshal_port
                .marshal_task_clear(marshal_token.0),
        )
    }

    fn marshal_task_cancel(&self, marshal_token: MarshalToken) -> MarshalStatus {
        marshal_status_convert(
            self.marshal_entrance_supply
                .marshal_port
                .marshal_task_cancel(marshal_token.0),
        )
    }

    fn marshal_drain_run(
        &self,
        marshal_token_list: &[MarshalToken],
        marshal_timeout: u64,
    ) -> Vec<MarshalStatus> {
        self.marshal_entrance_supply
            .marshal_port
            .marshal_drain_run(
                &marshal_token_list
                    .iter()
                    .map(|marshal_token| marshal_token.0)
                    .collect::<Vec<_>>(),
                marshal_timeout,
            )
            .into_iter()
            .map(marshal_status_convert)
            .collect()
    }
}

fn marshal_status_convert(marshal_status: MarshalSupplyStatus) -> MarshalStatus {
    match marshal_status {
        MarshalSupplyStatus::MarshalActivity => MarshalStatus::MarshalActivity,
        MarshalSupplyStatus::MarshalSignal => MarshalStatus::MarshalSignal,
        MarshalSupplyStatus::MarshalCompletion => MarshalStatus::MarshalCompletion,
        MarshalSupplyStatus::MarshalCancellation => MarshalStatus::MarshalCancellation,
        MarshalSupplyStatus::MarshalPanic => MarshalStatus::MarshalPanic,
        MarshalSupplyStatus::MarshalAbsence => MarshalStatus::MarshalAbsence,
        MarshalSupplyStatus::MarshalTimeout => MarshalStatus::MarshalTimeout,
    }
}
