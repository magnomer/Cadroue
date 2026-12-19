pub mod contract;
mod conversion;
mod session;
mod setting;
mod view;

use alloc::{string::String, sync::Arc, vec::Vec};

use cadroue_application::marshal::contract::{MarshalAnswer, MarshalToken};
use cadroue_application::vault::VaultEntrance;
use cadroue_application::vault::contract::VaultContract;
use cadroue_application::watchman::WatchmanEntrance as WatchmanUnit;
use cadroue_application::watchman::contract::{
    WatchmanAxis, WatchmanBounds, WatchmanContract as _, WatchmanOrder as WatchmanUnitOrder,
    WatchmanRefusal,
};
use cadroue_application::wayfinder::WayfinderEntrance;
use cadroue_application::wayfinder::contract::{WayfinderBinary, WayfinderContract as _};

use self::contract::{
    WatchmanContract, WatchmanEdit, WatchmanNotice, WatchmanPersistence, WatchmanReply,
    WatchmanReport, WatchmanSource, WatchmanView, WatchmanWakePort,
};
use self::session::{WatchmanState, WatchmanTab};

const WATCHMAN_DRAIN_TIMEOUT: u64 = 5_000;

fn watchman_bounds_read(watchman_axis: WatchmanAxis) -> WatchmanBounds {
    WatchmanUnit::watchman_bounds_read(watchman_axis)
}

pub struct WatchmanSession {
    watchman_unit: WatchmanUnit,
    watchman_vault: VaultEntrance,
    wayfinder_entrance: WayfinderEntrance,
    watchman_tools: String,
    watchman_wake: WatchmanWakePort,
    watchman_state: WatchmanState,
}

#[must_use]
pub struct WatchmanDrain {
    watchman_drain_unit: WatchmanUnit,
    watchman_drain_tokens: Vec<MarshalToken>,
}

pub struct WatchmanEntrance;

impl WatchmanEntrance {
    fn watchman_setting_save(
        watchman_vault: &VaultEntrance,
        watchman_entry: &WatchmanTab,
    ) -> Option<WatchmanReply> {
        if let Some(watchman_source) = &watchman_entry.watchman_source
            && !watchman_entry.watchman_restriction
        {
            let watchman_item = conversion::watchman_entry_build(&watchman_entry.watchman_settings);
            if VaultContract::vault_detector_write(
                watchman_vault,
                &watchman_source.watchman_source_path,
                &watchman_item,
            )
            .is_err()
            {
                return Some(WatchmanReply::WatchmanFailure(String::from(
                    "Detector settings could not be saved. Check write access and try again.",
                )));
            }
        }
        None
    }

    fn watchman_start(
        &self,
        watchman_session: &mut WatchmanSession,
        watchman_tab: [u8; 16],
    ) -> WatchmanReply {
        let Some((watchman_source, watchman_settings)) =
            session::watchman_start_check(&watchman_session.watchman_state, watchman_tab)
        else {
            return WatchmanReply::WatchmanRejection;
        };
        let watchman_path = watchman_source.watchman_source_path.clone();
        let watchman_duration = watchman_source.watchman_source_duration;
        let watchman_stages = conversion::watchman_stage_build(watchman_settings);
        if watchman_stages.is_empty() {
            return WatchmanReply::WatchmanRejection;
        }
        let Some(watchman_encoder) = watchman_session
            .wayfinder_entrance
            .wayfinder_binary_resolve(
                &watchman_session.watchman_tools,
                WayfinderBinary::WayfinderBinaryEncoder,
            )
        else {
            return WatchmanReply::WatchmanFailure(String::from("Media encoder is unavailable."));
        };
        watchman_session.watchman_state.watchman_serial = watchman_session
            .watchman_state
            .watchman_serial
            .wrapping_add(1);
        let watchman_serial = watchman_session.watchman_state.watchman_serial;
        let watchman_unit_order = WatchmanUnitOrder {
            watchman_order_encoder: watchman_encoder,
            watchman_order_path: watchman_path.clone(),
            watchman_order_duration: watchman_duration,
            watchman_order_stages: watchman_stages,
        };
        let watchman_fraction_path = watchman_path.clone();
        let watchman_fraction_wake = Arc::clone(&watchman_session.watchman_wake);
        let watchman_fraction = Arc::new(move |watchman_value: f64| {
            watchman_fraction_wake(
                watchman_tab,
                watchman_serial,
                WatchmanReport::WatchmanFractionNotice {
                    watchman_notice_path: watchman_fraction_path.clone(),
                    watchman_notice_fraction: watchman_value,
                },
            );
        });
        let watchman_completion_wake = Arc::clone(&watchman_session.watchman_wake);
        let watchman_wake = Arc::new(move |_watchman_token, watchman_answer| {
            let watchman_notice_reply = match watchman_answer {
                MarshalAnswer::MarshalAnswerValue(Ok(watchman_pieces)) => {
                    Ok(conversion::watchman_pieces_convert(watchman_pieces))
                }
                MarshalAnswer::MarshalAnswerValue(Err(watchman_refusal)) => Err(watchman_refusal),
                MarshalAnswer::MarshalAnswerCancellation => {
                    Err(WatchmanRefusal::WatchmanRefusalCancellation)
                }
                MarshalAnswer::MarshalAnswerPanic => Err(WatchmanRefusal::WatchmanRefusalFailure(
                    String::from("Detector task panicked."),
                )),
            };
            watchman_completion_wake(
                watchman_tab,
                watchman_serial,
                WatchmanReport::WatchmanCompletionNotice {
                    watchman_notice_path: watchman_path.clone(),
                    watchman_notice_reply,
                },
            );
        });
        match watchman_session.watchman_unit.watchman_work_start(
            watchman_unit_order,
            watchman_fraction,
            Some(watchman_wake),
        ) {
            Ok(watchman_token) => {
                session::watchman_activity_start(
                    &mut watchman_session.watchman_state,
                    (watchman_tab, watchman_serial),
                    watchman_token,
                );
                WatchmanReply::WatchmanAcceptance
            }
            Err(watchman_reason) => WatchmanReply::WatchmanFailure(watchman_reason),
        }
    }

    fn watchman_stop(
        &self,
        watchman_session: &mut WatchmanSession,
        watchman_tab: [u8; 16],
    ) -> WatchmanReply {
        let (watchman_token, watchman_reply) =
            session::watchman_work_cancel(&mut watchman_session.watchman_state, watchman_tab);
        if let Some(watchman_token) = watchman_token {
            let _ = watchman_session
                .watchman_unit
                .watchman_work_cancel(watchman_token);
        }
        watchman_reply
    }
}

impl WatchmanContract for WatchmanEntrance {
    fn watchman_create(
        &self,
        watchman_unit: WatchmanUnit,
        watchman_vault: VaultEntrance,
        wayfinder_entrance: WayfinderEntrance,
        watchman_wake: WatchmanWakePort,
    ) -> WatchmanSession {
        WatchmanSession {
            watchman_unit,
            watchman_vault,
            wayfinder_entrance,
            watchman_tools: String::new(),
            watchman_wake,
            watchman_state: WatchmanState::default(),
        }
    }

    fn watchman_tools_set(&self, watchman_session: &mut WatchmanSession, watchman_tools: String) {
        watchman_session.watchman_tools = watchman_tools;
    }

    fn watchman_read(
        &self,
        watchman_session: &WatchmanSession,
        watchman_tab: [u8; 16],
        watchman_stage: &str,
    ) -> Option<WatchmanView> {
        let watchman_kind = conversion::watchman_stage_parse(watchman_stage)?;
        Some(view::watchman_view_read(
            &watchman_session.watchman_state,
            watchman_tab,
            watchman_kind,
        ))
    }

    fn watchman_edit_apply(
        &self,
        watchman_session: &mut WatchmanSession,
        watchman_tab: [u8; 16],
        watchman_stage: &str,
        watchman_edit: WatchmanEdit<'_>,
    ) -> WatchmanReply {
        let Some(watchman_kind) = conversion::watchman_kind_parse(watchman_stage) else {
            return WatchmanReply::WatchmanRejection;
        };
        let watchman_entry = session::watchman_entry_open(
            &mut watchman_session.watchman_state.watchman_tabs,
            watchman_tab,
        );
        let Some(watchman_setting) = session::watchman_setting_find(watchman_entry, watchman_kind)
        else {
            return WatchmanReply::WatchmanRejection;
        };
        let Some(watchman_reply) =
            setting::watchman_edit_apply(watchman_setting, watchman_kind, watchman_edit)
        else {
            return WatchmanReply::WatchmanRejection;
        };
        Self::watchman_setting_save(&watchman_session.watchman_vault, watchman_entry)
            .unwrap_or(watchman_reply)
    }

    fn watchman_source_sync(
        &self,
        watchman_session: &mut WatchmanSession,
        watchman_tab: [u8; 16],
        watchman_source: Option<WatchmanSource>,
        watchman_restriction: bool,
    ) -> bool {
        let watchman_entry = session::watchman_entry_open(
            &mut watchman_session.watchman_state.watchman_tabs,
            watchman_tab,
        );
        let watchman_plan = match session::watchman_source_update(
            watchman_entry,
            watchman_source,
            watchman_restriction,
            &mut watchman_session.watchman_state.watchman_barriers,
        ) {
            Ok(watchman_plan) => watchman_plan,
            Err(watchman_difference) => return watchman_difference,
        };
        if let Some(watchman_token) = watchman_plan.watchman_token {
            let _ = watchman_session
                .watchman_unit
                .watchman_work_cancel(watchman_token);
        }
        if watchman_plan.watchman_absence {
            watchman_entry.watchman_settings = setting::watchman_defaults_create();
            if let Some(watchman_path) = watchman_plan.watchman_path
                && let Ok(Some(watchman_item)) = VaultContract::vault_detector_read(
                    &watchman_session.watchman_vault,
                    &watchman_path,
                )
            {
                let watchman_settings = conversion::watchman_entry_read(watchman_item);
                session::watchman_setting_apply(watchman_entry, watchman_settings);
            }
        } else if let Some(watchman_opening) = watchman_plan.watchman_opening {
            let watchman_receipt =
                Self::watchman_setting_save(&watchman_session.watchman_vault, watchman_entry);
            let watchman_reply = self.watchman_start(watchman_session, watchman_tab);
            if let Some(watchman_report) =
                view::watchman_failure_build(watchman_opening, watchman_receipt, watchman_reply)
            {
                (watchman_session.watchman_wake)(
                    watchman_tab,
                    watchman_session.watchman_state.watchman_serial,
                    watchman_report,
                );
            }
        }
        true
    }

    fn watchman_toggle(
        &self,
        watchman_session: &mut WatchmanSession,
        watchman_tab: [u8; 16],
    ) -> WatchmanReply {
        if session::watchman_activity_check(&watchman_session.watchman_state, watchman_tab) {
            self.watchman_stop(watchman_session, watchman_tab)
        } else {
            self.watchman_start(watchman_session, watchman_tab)
        }
    }

    fn watchman_persist(
        &self,
        watchman_session: &mut WatchmanSession,
        watchman_tab: [u8; 16],
        watchman_value: bool,
    ) -> WatchmanReply {
        let watchman_entry = session::watchman_entry_open(
            &mut watchman_session.watchman_state.watchman_tabs,
            watchman_tab,
        );
        let Some(watchman_initiation) =
            session::watchman_persist_update(watchman_entry, watchman_value)
        else {
            return WatchmanReply::WatchmanRejection;
        };
        if let Some(watchman_reply) =
            Self::watchman_setting_save(&watchman_session.watchman_vault, watchman_entry)
        {
            return watchman_reply;
        }
        if watchman_initiation {
            return self.watchman_start(watchman_session, watchman_tab);
        }
        WatchmanReply::WatchmanAcceptance
    }

    fn watchman_persistence_read(
        &self,
        watchman_session: &WatchmanSession,
        watchman_tab: [u8; 16],
    ) -> WatchmanPersistence {
        session::watchman_persistence_read(&watchman_session.watchman_state, watchman_tab)
    }

    fn watchman_persistence_write(
        &self,
        watchman_session: &mut WatchmanSession,
        watchman_tab: [u8; 16],
        watchman_persistence: WatchmanPersistence,
    ) {
        session::watchman_persistence_write(
            &mut watchman_session.watchman_state,
            watchman_tab,
            watchman_persistence,
        );
    }

    fn watchman_finish(
        &self,
        watchman_session: &mut WatchmanSession,
        watchman_tab: [u8; 16],
        watchman_serial: u64,
        watchman_report: WatchmanReport,
    ) -> Option<WatchmanNotice> {
        view::watchman_notice_apply(
            &mut watchman_session.watchman_state,
            watchman_tab,
            watchman_serial,
            watchman_report,
        )
    }

    fn watchman_tab_remove(&self, watchman_session: &mut WatchmanSession, watchman_tab: [u8; 16]) {
        if let Some(watchman_token) =
            session::watchman_tab_remove(&mut watchman_session.watchman_state, watchman_tab)
        {
            let _ = watchman_session
                .watchman_unit
                .watchman_work_cancel(watchman_token);
        }
    }

    fn watchman_close(&self, watchman_session: &mut WatchmanSession) -> WatchmanDrain {
        let (watchman_tokens, watchman_drain_tokens) =
            session::watchman_tabs_clear(&mut watchman_session.watchman_state);
        for watchman_token in watchman_tokens {
            let _ = watchman_session
                .watchman_unit
                .watchman_work_cancel(watchman_token);
        }
        WatchmanDrain {
            watchman_drain_unit: watchman_session.watchman_unit.clone(),
            watchman_drain_tokens,
        }
    }

    fn watchman_drain_run(&self, watchman_drain: WatchmanDrain) {
        if !watchman_drain.watchman_drain_tokens.is_empty() {
            let _ = watchman_drain.watchman_drain_unit.watchman_drain_run(
                &watchman_drain.watchman_drain_tokens,
                WATCHMAN_DRAIN_TIMEOUT,
            );
        }
    }
}
