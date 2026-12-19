pub mod contract;
mod course;
mod session;

use alloc::{string::String, sync::Arc};

use cadroue_application::marshal::contract::{MarshalAnswer, MarshalToken, MarshalWake};
use cadroue_application::subsidiary::SubsidiaryEntrance;
use cadroue_application::subsidiary::contract::{
    SubsidiaryContract as _, SubsidiaryOrder, SubsidiaryReport,
};

use crate::footage::contract::{
    FootageAdmission, FootageContract, FootageCounter, FootageMedia, FootageMediaRefusal,
    FootageObservationReading, FootageRefusal, FootageReport, FootageSelectionOrder,
    FootageSelectionReply, FootageSourceAnswer, FootageSourceReceipt, FootageSourceReply,
    FootageTab, FootageWake,
};
use crate::preference::PreferenceEntrance;
use crate::preference::contract::{PreferenceContract, PreferenceSession};

pub use self::contract::{FootageDrain, FootageSession};

const FOOTAGE_DRAIN_TIMEOUT: u64 = 5_000;

pub struct FootageEntrance;

impl FootageEntrance {
    pub(crate) fn footage_shared_create(
        &self,
        footage_subsidiary: SubsidiaryEntrance,
        footage_wake: Option<FootageWake>,
        footage_tab_counter: Arc<FootageCounter>,
    ) -> FootageSession {
        FootageSession {
            footage_subsidiary,
            footage_wake,
            footage_state: session::FootageState::footage_create(
                footage_tab_counter,
                Arc::default(),
            ),
        }
    }
    pub fn footage_observation_record(
        &self,
        footage_session: &mut FootageSession,
        footage_serial: u64,
        footage_result: Result<FootageObservationReading, FootageRefusal>,
    ) {
        footage_session
            .footage_state
            .footage_observation_completions
            .insert(footage_serial, footage_result);
    }
    pub fn footage_selection_apply(
        &self,
        footage_session: &mut FootageSession,
        footage_order: FootageSelectionOrder,
    ) -> Option<FootageSelectionReply> {
        footage_session
            .footage_state
            .footage_selection_apply(footage_order)
    }
    fn footage_wake_build(
        footage_wake: &Option<FootageWake>,
        footage_serial: u64,
    ) -> Option<MarshalWake<SubsidiaryReport>> {
        footage_wake.as_ref().map(|footage_wake| {
            let footage_wake = Arc::clone(footage_wake);
            Arc::new(move |_footage_token, footage_answer| {
                let footage_result = match footage_answer {
                    MarshalAnswer::MarshalAnswerCancellation => {
                        Err(FootageRefusal::FootageRefusalCancellation)
                    }
                    MarshalAnswer::MarshalAnswerPanic => Err(FootageRefusal::FootageRefusalFault),
                    MarshalAnswer::MarshalAnswerValue(
                        SubsidiaryReport::SubsidiaryObservationNotice(footage_result),
                    ) => footage_result
                        .map(course::footage_reading_convert)
                        .map_err(course::footage_refusal_convert),
                };
                footage_wake(
                    footage_serial,
                    FootageReport::FootageObservationNotice(footage_result),
                );
            }) as MarshalWake<SubsidiaryReport>
        })
    }
    fn footage_tokens_clear(
        footage_subsidiary: &SubsidiaryEntrance,
        footage_tokens: &[MarshalToken],
    ) {
        for &footage_token in footage_tokens {
            let _ = footage_subsidiary.subsidiary_work_cancel(footage_token);
            let _ = footage_subsidiary.subsidiary_work_clear(footage_token);
        }
    }
}

impl FootageContract for FootageEntrance {
    fn footage_media_read(&self, footage_session: &FootageSession) -> FootageMedia {
        footage_session.footage_state.footage_media_read()
    }
    fn footage_opening_read(&self, footage_session: &FootageSession) -> Option<u64> {
        let footage_holding = footage_session.footage_state.footage_holding_read();
        (footage_holding != 0).then_some(footage_holding)
    }
    fn footage_tab_read<'session>(
        &self,
        footage_session: &'session FootageSession,
        footage_identity: u64,
    ) -> Option<&'session FootageTab> {
        footage_session
            .footage_state
            .footage_tab_find(footage_identity)
    }
    fn footage_open_start(
        &self,
        footage_session: &mut FootageSession,
        preference_session: &PreferenceSession,
        footage_path: String,
    ) -> FootageSourceAnswer {
        if let Err(footage_reply) = footage_session.footage_state.footage_open_check() {
            return course::footage_answer_create(footage_reply);
        }
        let Ok(footage_serial) = footage_session.footage_state.footage_serial_create() else {
            return course::footage_answer_create(FootageSourceReply::FootageSourceIdentifier);
        };
        let footage_folder = <PreferenceEntrance as PreferenceContract>::preference_media_read(
            &PreferenceEntrance,
            preference_session,
        );
        let footage_order = SubsidiaryOrder::SubsidiaryObservationOrder {
            subsidiary_order_path: footage_path.clone(),
            subsidiary_order_folder: footage_folder,
        };
        let footage_wake = Self::footage_wake_build(&footage_session.footage_wake, footage_serial);
        let footage_token = match footage_session
            .footage_subsidiary
            .subsidiary_work_start(footage_order, footage_wake)
        {
            Ok(footage_token) => footage_token,
            Err(_) => {
                return footage_session.footage_state.footage_failure_set(
                    FootageMediaRefusal::FootageMediaRefusal(
                        FootageRefusal::FootageRefusalAcquisition,
                    ),
                    false,
                );
            }
        };
        footage_session
            .footage_state
            .footage_open_set(footage_serial, footage_path, footage_token);
        course::footage_answer_create(FootageSourceReply::FootageSourceInitiation)
    }
    fn footage_open_cancel(&self, footage_session: &mut FootageSession) -> FootageSourceAnswer {
        let Some(footage_token) = footage_session.footage_state.footage_open_cancel() else {
            return course::footage_answer_create(FootageSourceReply::FootageSourceInactivity);
        };
        Self::footage_tokens_clear(&footage_session.footage_subsidiary, &[footage_token]);
        course::footage_answer_create(FootageSourceReply::FootageSourceCancellation)
    }
    fn footage_wake_run(
        &self,
        footage_session: &mut FootageSession,
        footage_serial: u64,
    ) -> Option<FootageSourceAnswer> {
        if !footage_session
            .footage_state
            .footage_wake_check(footage_serial)
        {
            return None;
        }
        let footage_result = footage_session
            .footage_state
            .footage_observation_completions
            .remove(&footage_serial)?;
        Some(
            footage_session
                .footage_state
                .footage_open_finish(footage_result),
        )
    }
    fn footage_admission_apply(
        &self,
        footage_session: &mut FootageSession,
        footage_identity: u64,
        footage_admission: FootageAdmission,
        footage_receipt: Option<&mut FootageSourceReceipt>,
    ) -> Option<FootageSourceAnswer> {
        footage_session.footage_state.footage_admission_apply(
            footage_identity,
            footage_admission,
            footage_receipt,
        )
    }
    fn footage_tab_close(
        &self,
        footage_session: &mut FootageSession,
        footage_identity: u64,
    ) -> FootageSourceAnswer {
        let (footage_answer, footage_cancellation_token) = footage_session
            .footage_state
            .footage_tab_close(footage_identity);
        if let Some(footage_token) = footage_cancellation_token {
            Self::footage_tokens_clear(&footage_session.footage_subsidiary, &[footage_token]);
        }
        footage_answer
    }
    fn footage_tabs_release(&self, footage_session: &mut FootageSession) {
        let footage_tokens = footage_session.footage_state.footage_drain_read();
        if !footage_tokens.is_empty() {
            Self::footage_tokens_clear(&footage_session.footage_subsidiary, &footage_tokens);
        }
    }
    fn footage_close(&self, footage_session: &mut FootageSession) -> FootageDrain {
        FootageDrain {
            footage_drain_unit: footage_session.footage_subsidiary.clone(),
            footage_drain_tokens: footage_session.footage_state.footage_drain_read(),
        }
    }
    fn footage_drain_run(&self, footage_drain: FootageDrain) {
        if !footage_drain.footage_drain_tokens.is_empty() {
            let _ = footage_drain
                .footage_drain_unit
                .subsidiary_drain_run(&footage_drain.footage_drain_tokens, FOOTAGE_DRAIN_TIMEOUT);
        }
    }
}
