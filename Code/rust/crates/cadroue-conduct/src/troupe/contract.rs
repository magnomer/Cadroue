use cadroue_workbench::preference::contract::{PreferenceRefusal, PreferenceStartupStatus};

use crate::conduct::ConductStringItem;
use crate::conduct::contract::ConductSession;

pub trait TroupeContract {
    fn troupe_startup_run(
        &self,
        conduct_session: &mut ConductSession,
    ) -> Result<PreferenceStartupStatus, PreferenceRefusal>;
}

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct TroupeWideItem {
    pub troupe_unit: *const u16,
    pub troupe_length: usize,
}

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct TroupeSnapshotInput {
    pub troupe_confirmation: u8,
    pub troupe_relay_emptying: u8,
    pub troupe_verbosity: u8,
    pub troupe_storage_mode: u8,
    pub troupe_overlap_allowance: u8,
    pub troupe_failure_suspension: u8,
    pub troupe_format_level: TroupeWideItem,
    pub troupe_frame_level: TroupeWideItem,
    pub troupe_wave_level: TroupeWideItem,
    pub troupe_auto_activity: u8,
    pub troupe_cleanup_activity: u8,
    pub troupe_cleanup_days: u32,
    pub troupe_media_folder: TroupeWideItem,
    pub troupe_list_sharing: u8,
    pub troupe_location_folder: TroupeWideItem,
    pub troupe_layout_mode: TroupeWideItem,
    pub troupe_wheel_mode: TroupeWideItem,
    pub troupe_drag_mode: u8,
    pub troupe_developer_mode: u8,
    pub troupe_language: TroupeWideItem,
    pub troupe_startup_mode: TroupeWideItem,
    pub troupe_startup_tabs: TroupeWideItem,
    pub troupe_media_status: u8,
    pub troupe_autoplay: u8,
    pub troupe_volume_mode: TroupeWideItem,
    pub troupe_volume_default: u32,
    pub troupe_preview_engine: TroupeWideItem,
    pub troupe_timeline_order: TroupeWideItem,
    pub troupe_frame_pixels: u32,
    pub troupe_frame_delay: u32,
    pub troupe_wave_default: u8,
    pub troupe_section_palette: TroupeWideItem,
    pub troupe_retry_status: u8,
    pub troupe_retry_maximum: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct TroupeSnapshotItem {
    pub troupe_confirmation: u8,
    pub troupe_relay_emptying: u8,
    pub troupe_verbosity: u8,
    pub troupe_storage_mode: u8,
    pub troupe_overlap_allowance: u8,
    pub troupe_failure_suspension: u8,
    pub troupe_format_level: ConductStringItem,
    pub troupe_frame_level: ConductStringItem,
    pub troupe_wave_level: ConductStringItem,
    pub troupe_auto_activity: u8,
    pub troupe_cleanup_activity: u8,
    pub troupe_cleanup_days: u32,
    pub troupe_media_folder: ConductStringItem,
    pub troupe_list_sharing: u8,
    pub troupe_location_folder: ConductStringItem,
    pub troupe_layout_mode: ConductStringItem,
    pub troupe_wheel_mode: ConductStringItem,
    pub troupe_drag_mode: u8,
    pub troupe_developer_mode: u8,
    pub troupe_language: ConductStringItem,
    pub troupe_startup_mode: ConductStringItem,
    pub troupe_startup_tabs: ConductStringItem,
    pub troupe_media_status: u8,
    pub troupe_autoplay: u8,
    pub troupe_volume_mode: ConductStringItem,
    pub troupe_volume_default: u32,
    pub troupe_preview_engine: ConductStringItem,
    pub troupe_timeline_order: ConductStringItem,
    pub troupe_frame_pixels: u32,
    pub troupe_frame_delay: u32,
    pub troupe_wave_default: u8,
    pub troupe_section_palette: ConductStringItem,
    pub troupe_retry_status: u8,
    pub troupe_retry_maximum: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct TroupeCommitItem {
    pub troupe_apply_kind: u8,
    pub troupe_apply_detail: ConductStringItem,
}

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct TroupeLocationItem {
    pub troupe_default_root: ConductStringItem,
    pub troupe_effective_root: ConductStringItem,
    pub troupe_apply_status: u8,
    pub troupe_running_status: u8,
}

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct TroupeCleanupItem {
    pub troupe_result_verb: u8,
    pub troupe_removed_count: usize,
}

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct TroupeNoticeItem {
    pub troupe_notice_kind: u8,
    pub troupe_notice_detail: ConductStringItem,
}

pub type TroupeSnapshotSink = unsafe extern "system" fn(isize, *const TroupeSnapshotItem);
pub type TroupeCommitSink = unsafe extern "system" fn(isize, *const TroupeCommitItem);
pub type TroupeLocationSink = unsafe extern "system" fn(isize, *const TroupeLocationItem);
pub type TroupeCleanupSink = unsafe extern "system" fn(isize, *const TroupeCleanupItem);
pub type TroupeNoticeSink = unsafe extern "system" fn(isize, *const TroupeNoticeItem, usize);
