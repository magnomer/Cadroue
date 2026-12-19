use alloc::{string::String, sync::Arc, vec::Vec};

use cadroue_application::watchman::contract::WatchmanRefusal;

use crate::cantle::contract::CantlePiece;

pub use crate::watchman::{WatchmanDrain, WatchmanSession};

#[derive(Clone, Debug, PartialEq)]
pub struct WatchmanSource {
    pub watchman_source_path: String,
    pub watchman_source_duration: f64,
    pub watchman_source_opening: u64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct WatchmanSetting {
    pub watchman_setting_kind: i32,
    pub watchman_setting_activation: bool,
    pub watchman_setting_mode: i32,
    pub watchman_setting_profile: String,
    pub watchman_setting_minimum: f64,
    pub watchman_setting_coverage: f64,
    pub watchman_setting_tolerance: f64,
    pub watchman_setting_sensitivity: f64,
    pub watchman_setting_threshold: f64,
    pub watchman_setting_interval: f64,
    pub watchman_setting_hue: f64,
    pub watchman_setting_saturation: f64,
    pub watchman_setting_brightness: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct WatchmanPersistence {
    pub watchman_persistence_items: Vec<WatchmanSetting>,
    pub watchman_persistence_flag: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct WatchmanView {
    pub watchman_view_fraction: Option<f64>,
    pub watchman_view_persistence: bool,
    pub watchman_view_readiness: bool,
    pub watchman_view_restriction: bool,
    pub watchman_view_activation: bool,
    pub watchman_view_fields: Vec<WatchmanField>,
    pub watchman_view_mode: i32,
    pub watchman_view_profiles: &'static [&'static str],
    pub watchman_view_profile: Option<&'static str>,
    pub watchman_view_color: Option<[f64; 3]>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WatchmanField {
    pub watchman_field_name: &'static str,
    pub watchman_field_value: f64,
    pub watchman_field_minimum: f64,
    pub watchman_field_maximum: f64,
}

pub enum WatchmanEdit<'watchman> {
    WatchmanEditActivation(bool),
    WatchmanEditValue(&'watchman str, Option<f64>),
    WatchmanEditPayload(&'watchman str, &'watchman str),
    WatchmanEditOption(&'watchman str, &'watchman str),
    WatchmanEditColor([f64; 3]),
}

pub enum WatchmanReply {
    WatchmanAcceptance,
    WatchmanRejection,
    WatchmanFailure(String),
}

#[derive(Clone, Debug, PartialEq)]
pub enum WatchmanReport {
    WatchmanStartFailure(u64, String),
    WatchmanFractionNotice {
        watchman_notice_path: String,
        watchman_notice_fraction: f64,
    },
    WatchmanCompletionNotice {
        watchman_notice_path: String,
        watchman_notice_reply: Result<Vec<CantlePiece>, WatchmanRefusal>,
    },
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct WatchmanExit {
    pub watchman_exit_code: i32,
    pub watchman_exit_key: String,
    pub watchman_exit_symbol: Option<String>,
    pub watchman_exit_visibility: bool,
}

pub enum WatchmanNotice {
    WatchmanFractionNotice(u64),
    WatchmanNoticeCancellation(u64),
    WatchmanNoticeCeiling(u64),
    WatchmanNoticeFailure(u64, Option<WatchmanExit>, String),
    WatchmanNoticeCompletion(u64, Vec<CantlePiece>),
}

pub type WatchmanWakePort = Arc<dyn Fn([u8; 16], u64, WatchmanReport) + Send + Sync>;

pub trait WatchmanContract {
    fn watchman_create(
        &self,
        watchman_unit: cadroue_application::watchman::WatchmanEntrance,
        watchman_vault: cadroue_application::vault::VaultEntrance,
        wayfinder_entrance: cadroue_application::wayfinder::WayfinderEntrance,
        watchman_wake: WatchmanWakePort,
    ) -> WatchmanSession;

    fn watchman_tools_set(&self, watchman_session: &mut WatchmanSession, watchman_tools: String);

    fn watchman_read(
        &self,
        watchman_session: &WatchmanSession,
        watchman_tab: [u8; 16],
        watchman_stage: &str,
    ) -> Option<WatchmanView>;

    fn watchman_edit_apply(
        &self,
        watchman_session: &mut WatchmanSession,
        watchman_tab: [u8; 16],
        watchman_stage: &str,
        watchman_edit: WatchmanEdit<'_>,
    ) -> WatchmanReply;

    fn watchman_source_sync(
        &self,
        watchman_session: &mut WatchmanSession,
        watchman_tab: [u8; 16],
        watchman_source: Option<WatchmanSource>,
        watchman_restriction: bool,
    ) -> bool;

    fn watchman_toggle(
        &self,
        watchman_session: &mut WatchmanSession,
        watchman_tab: [u8; 16],
    ) -> WatchmanReply;

    fn watchman_persist(
        &self,
        watchman_session: &mut WatchmanSession,
        watchman_tab: [u8; 16],
        watchman_value: bool,
    ) -> WatchmanReply;

    fn watchman_persistence_read(
        &self,
        watchman_session: &WatchmanSession,
        watchman_tab: [u8; 16],
    ) -> WatchmanPersistence;

    fn watchman_persistence_write(
        &self,
        watchman_session: &mut WatchmanSession,
        watchman_tab: [u8; 16],
        watchman_persistence: WatchmanPersistence,
    );

    fn watchman_finish(
        &self,
        watchman_session: &mut WatchmanSession,
        watchman_tab: [u8; 16],
        watchman_serial: u64,
        watchman_report: WatchmanReport,
    ) -> Option<WatchmanNotice>;

    fn watchman_tab_remove(&self, watchman_session: &mut WatchmanSession, watchman_tab: [u8; 16]);

    fn watchman_close(&self, watchman_session: &mut WatchmanSession) -> WatchmanDrain;

    fn watchman_drain_run(&self, watchman_drain: WatchmanDrain);
}
