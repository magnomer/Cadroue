use crate::conduct::ConductStringItem;
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct CoveyGroupItem {
    pub covey_group_id: [u8; 16],
    pub covey_name_bytes: *const u8,
    pub covey_name_length: usize,
    pub covey_group_paths: *const ConductStringItem,
    pub covey_path_count: usize,
}

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct CoveyBoardView {
    pub covey_board_mode: u8,
    pub covey_board_criterion: u8,
    pub covey_board_naming: u8,
    pub covey_board_groups: *const CoveyGroupItem,
    pub covey_group_count: usize,
}

pub type CoveyBoardSink = unsafe extern "system" fn(isize, *const CoveyBoardView);
pub type CoveyGroupSink = unsafe extern "system" fn(isize, *const CoveyGroupItem);
