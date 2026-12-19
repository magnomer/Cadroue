use crate::conduct::{ConductOptionItem, ConductStringItem};

#[repr(C)]
pub struct ChandlerStatusItem {
    pub chandler_installed_flag: u8,
    pub chandler_running_flag: u8,
    pub chandler_ratio: f64,
    pub chandler_library_folder: ConductOptionItem<ConductStringItem>,
}

pub type ChandlerStatusSink = unsafe extern "system" fn(isize, *const ChandlerStatusItem);
