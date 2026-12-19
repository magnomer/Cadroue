use alloc::{collections::BTreeMap, string::String, sync::Arc, vec::Vec};

use cadroue_application::marshal::contract::MarshalToken;

use crate::footage::contract::{
    FootageAdmission, FootageCounter, FootageMedia, FootageMediaRefusal, FootageObservationReading,
    FootageRefusal, FootageSelectionOrder, FootageSelectionReply, FootageSourceAnswer,
    FootageSourceReceipt, FootageSourceReply, FootageSourceStage, FootageTab,
};

use super::course;

struct FootageOpening {
    footage_open_serial: u64,
    footage_open_path: Option<String>,
    footage_open_token: Option<MarshalToken>,
    footage_open_reply: FootageMedia,
}

pub(super) struct FootageState {
    footage_tabs: Vec<FootageTab>,
    footage_opening: FootageOpening,
    footage_tab_counter: Arc<FootageCounter>,
    footage_serial_counter: Arc<FootageCounter>,
    footage_admission_tab: Option<u64>,
    pub(super) footage_observation_completions:
        BTreeMap<u64, Result<FootageObservationReading, FootageRefusal>>,
}

impl FootageState {
    pub(super) fn footage_create(
        footage_tab_counter: Arc<FootageCounter>,
        footage_serial_counter: Arc<FootageCounter>,
    ) -> Self {
        Self {
            footage_tabs: Vec::new(),
            footage_opening: FootageOpening {
                footage_open_serial: 0,
                footage_open_path: None,
                footage_open_token: None,
                footage_open_reply: FootageMedia::FootageMediaInactivity,
            },
            footage_tab_counter,
            footage_serial_counter,
            footage_admission_tab: None,
            footage_observation_completions: BTreeMap::new(),
        }
    }

    pub(super) fn footage_serial_create(&self) -> Result<u64, FootageRefusal> {
        course::footage_counter_create(&self.footage_serial_counter)
    }
    pub(super) fn footage_media_read(&self) -> FootageMedia {
        self.footage_opening.footage_open_reply
    }
    pub(super) fn footage_holding_read(&self) -> u64 {
        self.footage_tabs
            .iter()
            .find(|footage_tab| footage_tab.footage_tab_holding)
            .map_or(0, |footage_tab| footage_tab.footage_identity)
    }
    pub(super) fn footage_tab_find(&self, footage_identity: u64) -> Option<&FootageTab> {
        self.footage_tabs
            .iter()
            .find(|footage_tab| footage_tab.footage_identity == footage_identity)
    }
    pub(super) fn footage_open_check(&self) -> Result<(), FootageSourceReply> {
        self.footage_opening
            .footage_open_token
            .is_none()
            .then_some(())
            .ok_or(FootageSourceReply::FootageSourceActivity)
    }

    pub(super) fn footage_open_set(
        &mut self,
        footage_serial: u64,
        footage_path: String,
        footage_token: MarshalToken,
    ) {
        self.footage_admission_tab = None;
        self.footage_opening.footage_open_serial = footage_serial;
        self.footage_opening.footage_open_path = Some(footage_path);
        self.footage_opening.footage_open_token = Some(footage_token);
        self.footage_opening.footage_open_reply = FootageMedia::FootageMediaRunning;
    }

    pub(super) fn footage_failure_set(
        &mut self,
        footage_refusal: FootageMediaRefusal,
        footage_finality: bool,
    ) -> FootageSourceAnswer {
        self.footage_admission_tab = None;
        self.footage_opening.footage_open_path = None;
        self.footage_opening.footage_open_token = None;
        self.footage_opening.footage_open_reply =
            FootageMedia::FootageMediaFailure(footage_refusal);
        FootageSourceAnswer {
            footage_source_finality: footage_finality,
            footage_source_reply: FootageSourceReply::FootageSourceRefusal(footage_refusal),
        }
    }

    pub(super) fn footage_wake_check(&self, footage_serial: u64) -> bool {
        self.footage_opening.footage_open_token.is_some()
            && self.footage_opening.footage_open_serial == footage_serial
    }

    pub(super) fn footage_open_finish(
        &mut self,
        footage_result: Result<FootageObservationReading, FootageRefusal>,
    ) -> FootageSourceAnswer {
        let footage_path = self.footage_opening.footage_open_path.take();
        self.footage_opening.footage_open_token = None;
        let footage_outcome = footage_result.and_then(|footage_observation| {
            let footage_path = footage_path.ok_or(FootageRefusal::FootageRefusalAbsence)?;
            let footage_identity = course::footage_counter_create(&self.footage_tab_counter)?;
            Ok((footage_path, footage_observation, footage_identity))
        });
        let (footage_path, footage_observation, footage_identity) = match footage_outcome {
            Ok(footage_entry) => footage_entry,
            Err(footage_refusal) => {
                return self.footage_failure_set(
                    FootageMediaRefusal::FootageMediaRefusal(footage_refusal),
                    false,
                );
            }
        };
        for footage_tab in &mut self.footage_tabs {
            footage_tab.footage_tab_holding = false;
        }
        self.footage_tabs.push(FootageTab {
            footage_tab_facts: Some((
                footage_path,
                footage_observation.footage_reading_observation,
            )),
            footage_tab_tracks: footage_observation.footage_reading_tracks,
            footage_tab_selection: None,
            footage_tab_restriction: false,
            footage_identity,
            footage_tab_holding: true,
        });
        self.footage_admission_tab = Some(footage_identity);
        course::footage_answer_create(FootageSourceReply::FootageSourceAdmission(footage_identity))
    }

    pub(super) fn footage_open_cancel(&mut self) -> Option<MarshalToken> {
        let footage_token = self.footage_opening.footage_open_token.take()?;
        self.footage_opening.footage_open_path = None;
        self.footage_opening.footage_open_reply = FootageMedia::FootageMediaCancellation;
        self.footage_observation_completions
            .remove(&self.footage_opening.footage_open_serial);
        Some(footage_token)
    }

    pub(super) fn footage_admission_apply(
        &mut self,
        footage_identity: u64,
        footage_admission: FootageAdmission,
        footage_receipt: Option<&mut FootageSourceReceipt>,
    ) -> Option<FootageSourceAnswer> {
        if self.footage_admission_tab != Some(footage_identity)
            || self.footage_open_check().is_err()
            || footage_receipt.as_ref().is_some_and(|footage_receipt| {
                let footage_reply = footage_receipt.footage_source_reply;
                footage_receipt.footage_source_stage != FootageSourceStage::FootageSourceOpening
                    || footage_receipt.footage_source_serial
                        != self.footage_opening.footage_open_serial
                    || (footage_reply != FootageSourceReply::FootageSourceInitiation
                        && footage_reply
                            != FootageSourceReply::FootageSourceAdmission(footage_identity))
            })
        {
            return None;
        }
        let footage_answer = match footage_admission {
            FootageAdmission::FootageAdmissionAcceptance => {
                self.footage_admission_tab = None;
                self.footage_opening.footage_open_reply =
                    FootageMedia::FootageMediaCompletion(footage_identity);
                course::footage_answer_create(FootageSourceReply::FootageSourceCompletion(
                    footage_identity,
                ))
            }
        };
        if let Some(footage_receipt) = footage_receipt {
            footage_receipt.footage_source_reply = footage_answer.footage_source_reply;
        }
        Some(footage_answer)
    }

    pub(super) fn footage_tab_close(
        &mut self,
        footage_identity: u64,
    ) -> (FootageSourceAnswer, Option<MarshalToken>) {
        let Some(footage_tab) = self.footage_tab_find(footage_identity) else {
            return (
                course::footage_answer_create(FootageSourceReply::FootageSourceAbsence),
                None,
            );
        };
        let footage_finality = self.footage_tabs.len() == 1;
        let footage_holding = footage_tab.footage_tab_holding;
        let footage_cancellation_token = footage_finality
            .then(|| self.footage_open_cancel())
            .flatten();
        self.footage_tabs
            .retain(|footage_item| footage_item.footage_identity != footage_identity);
        if footage_holding && let Some(footage_survivor) = self.footage_tabs.last_mut() {
            footage_survivor.footage_tab_holding = true;
        }
        if footage_finality || self.footage_admission_tab == Some(footage_identity) {
            self.footage_admission_tab = None;
            self.footage_opening.footage_open_reply = FootageMedia::FootageMediaInactivity;
        }
        (
            FootageSourceAnswer {
                footage_source_finality: footage_finality,
                footage_source_reply: if footage_cancellation_token.is_some() {
                    FootageSourceReply::FootageSourceCancellation
                } else {
                    FootageSourceReply::FootageSourceAcceptance
                },
            },
            footage_cancellation_token,
        )
    }

    pub(super) fn footage_selection_apply(
        &mut self,
        footage_order: FootageSelectionOrder,
    ) -> Option<FootageSelectionReply> {
        let footage_tab = self.footage_tabs.iter_mut().find(|footage_tab| {
            footage_tab.footage_identity == footage_order.footage_selection_opening
                && footage_tab.footage_tab_holding
        })?;
        let Some(footage_selection) = &footage_order.footage_selection_action else {
            return Some(if footage_tab.footage_tab_selection.take().is_some() {
                FootageSelectionReply::FootageSelectionAcceptance
            } else {
                FootageSelectionReply::FootageSelectionStasis
            });
        };
        let footage_seed: &[u32] = match &footage_tab.footage_tab_selection {
            Some(footage_tracks) => footage_tracks,
            None => &footage_selection.footage_selection_seed,
        };
        let mut footage_indices: Vec<u32> = Vec::new();
        let mut footage_found = false;
        for footage_track in &footage_tab.footage_tab_tracks {
            let footage_chosen =
                if footage_track.footage_track_index == footage_selection.footage_selection_index {
                    footage_found = true;
                    footage_selection.footage_selection_presence
                } else {
                    footage_seed.contains(&footage_track.footage_track_index)
                };
            if footage_chosen {
                footage_indices.push(footage_track.footage_track_index);
            }
        }
        if !footage_found {
            return Some(FootageSelectionReply::FootageSelectionAbsence);
        }
        if footage_indices.is_empty() {
            return Some(FootageSelectionReply::FootageSelectionEmptiness);
        }
        footage_tab.footage_tab_selection = Some(footage_indices);
        Some(FootageSelectionReply::FootageSelectionAcceptance)
    }

    pub(super) fn footage_drain_read(&mut self) -> Vec<MarshalToken> {
        let footage_tokens: Vec<MarshalToken> = self.footage_open_cancel().into_iter().collect();
        self.footage_observation_completions.clear();
        self.footage_tabs.clear();
        if self.footage_admission_tab.take().is_some() {
            self.footage_opening.footage_open_reply = FootageMedia::FootageMediaInactivity;
        }
        footage_tokens
    }
}
