mod color;
mod types;

use alloc::{string::String, vec::Vec};

pub use self::color::*;
pub use self::types::*;
pub use crate::regimen::RegimenSession;

pub type RegimenRetention = (CropboxPlan, CropboxRetention, Option<RegimenBalance>);

pub trait RegimenContract {
    fn regimen_sample_read(
        &self,
        regimen_session: &RegimenSession,
        regimen_sample_source: &str,
        regimen_sample_cursor: f64,
        regimen_sample_region: Option<(f64, f64)>,
        regimen_sample_method: RegimenBalanceMethod,
        regimen_cancellation: &(dyn Fn() -> bool + Send + Sync),
    ) -> Option<[u8; 3]>;

    fn regimen_histogram_read(
        &self,
        regimen_session: &RegimenSession,
        regimen_sample_source: &str,
        regimen_sample_cursor: f64,
        regimen_cancellation: &(dyn Fn() -> bool + Send + Sync),
    ) -> Option<RegimenHistogram>;

    fn regimen_create(
        &self,
        regimen_unit: cadroue_application::regimen::RegimenEntrance,
        wayfinder_entrance: cadroue_application::wayfinder::WayfinderEntrance,
        regimen_vault: cadroue_application::vault::VaultEntrance,
    ) -> RegimenSession;

    fn regimen_tools_set(&self, regimen_session: &mut RegimenSession, regimen_tools: String);

    fn regimen_tab_add(&self, regimen_session: &mut RegimenSession, regimen_tab: [u8; 16]);

    fn regimen_tab_remove(&self, regimen_session: &mut RegimenSession, regimen_tab: [u8; 16]);

    fn regimen_source_sync(
        &self,
        regimen_session: &mut RegimenSession,
        regimen_tab: [u8; 16],
        regimen_path: Option<String>,
        regimen_duration: Option<u128>,
        regimen_source: CropboxSource,
        regimen_access_flag: bool,
    ) -> Result<(), String>;

    fn regimen_capability_sync(
        &self,
        regimen_session: &mut RegimenSession,
        roundsman_result: crate::roundsman::contract::RoundsmanResult,
    );

    fn regimen_snapshot_read(
        &self,
        regimen_session: &RegimenSession,
        regimen_tab: [u8; 16],
    ) -> Option<RegimenSnapshot>;

    fn regimen_section_enable(
        &self,
        regimen_session: &mut RegimenSession,
        regimen_file_paths: &[String],
        regimen_tab: [u8; 16],
        regimen_section: RegimenSection,
        regimen_flag: bool,
    ) -> Result<RegimenVerdict, String>;

    fn regimen_section_persist(
        &self,
        regimen_session: &mut RegimenSession,
        regimen_file_paths: &[String],
        regimen_tab: [u8; 16],
        regimen_section: RegimenSection,
        regimen_flag: bool,
    ) -> Result<RegimenVerdict, String>;

    fn regimen_inset_set(
        &self,
        regimen_session: &mut RegimenSession,
        regimen_file_paths: &[String],
        regimen_tab: [u8; 16],
        regimen_slot: RegimenSlot,
        regimen_value: u32,
    ) -> Result<RegimenVerdict, String>;

    fn regimen_ratio_set(
        &self,
        regimen_session: &mut RegimenSession,
        regimen_file_paths: &[String],
        regimen_tab: [u8; 16],
        regimen_width: u32,
        regimen_height: u32,
    ) -> Result<RegimenVerdict, String>;

    fn regimen_option_select(
        &self,
        regimen_session: &mut RegimenSession,
        regimen_file_paths: &[String],
        regimen_tab: [u8; 16],
        regimen_option: RegimenOption,
    ) -> Result<RegimenVerdict, String>;

    fn regimen_flag_change(
        &self,
        regimen_session: &mut RegimenSession,
        regimen_file_paths: &[String],
        regimen_tab: [u8; 16],
        regimen_flag: RegimenFlag,
        regimen_value: bool,
    ) -> Result<RegimenVerdict, String>;

    fn regimen_crop_draw(
        &self,
        regimen_session: &mut RegimenSession,
        regimen_file_paths: &[String],
        regimen_tab: [u8; 16],
        regimen_gesture: CropboxGesture,
    ) -> Result<RegimenVerdict, String>;

    fn regimen_balance_apply(
        &self,
        regimen_session: &mut RegimenSession,
        regimen_tab: [u8; 16],
        regimen_balance_action: RegimenBalanceAction,
        regimen_file_paths: &[String],
    ) -> Result<RegimenVerdict, String>;

    fn regimen_color_apply(
        &self,
        regimen_session: &mut RegimenSession,
        regimen_tab: [u8; 16],
        regimen_color_action: RegimenColorAction,
        regimen_file_paths: &[String],
    ) -> Result<RegimenVerdict, String>;

    fn regimen_work_resolve(
        &self,
        regimen_session: &RegimenSession,
        regimen_tab: [u8; 16],
    ) -> (FramerIntent, Option<RegimenBalance>);

    fn regimen_color_resolve(
        &self,
        regimen_session: &RegimenSession,
        regimen_tab: [u8; 16],
    ) -> Vec<RegimenDraft>;

    fn regimen_retention_read(
        &self,
        regimen_session: &RegimenSession,
        regimen_tab: [u8; 16],
    ) -> (Option<RegimenRetention>, Option<RegimenColorRetention>);

    fn regimen_retention_write(
        &self,
        regimen_session: &mut RegimenSession,
        regimen_tab: [u8; 16],
        regimen_edit: Option<RegimenRetention>,
        regimen_color: Option<RegimenColorRetention>,
    );
}
