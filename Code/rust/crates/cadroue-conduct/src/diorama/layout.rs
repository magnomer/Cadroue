use alloc::vec::Vec;

use cadroue_workbench::diorama::contract::{DioramaLayout, DioramaTabPlan};

use crate::diorama::contract::DioramaLayoutItem;

pub(super) fn diorama_layout_read(
    diorama_item: &DioramaLayoutItem,
    diorama_width: &[f64],
    diorama_fold: &[usize],
) -> ([u8; 16], DioramaLayout) {
    let diorama_layout = DioramaLayout {
        diorama_panel_width: diorama_width.to_vec(),
        diorama_panel_fold: diorama_fold.to_vec(),
        diorama_export_hiding: diorama_item.diorama_export_hiding != 0,
    };
    (diorama_item.diorama_identity, diorama_layout)
}

pub(super) fn diorama_layout_build(diorama_list: &[DioramaTabPlan]) -> Vec<DioramaLayoutItem> {
    diorama_list
        .iter()
        .map(|diorama_plan| {
            let diorama_layout = &diorama_plan.diorama_plan_layout.diorama_layout;
            DioramaLayoutItem {
                diorama_identity: diorama_plan.diorama_plan_layout.diorama_tab_id,
                diorama_width_pointer: diorama_layout.diorama_panel_width.as_ptr(),
                diorama_width_count: diorama_layout.diorama_panel_width.len(),
                diorama_fold_pointer: diorama_layout.diorama_panel_fold.as_ptr(),
                diorama_fold_count: diorama_layout.diorama_panel_fold.len(),
                diorama_export_hiding: u8::from(diorama_layout.diorama_export_hiding),
            }
        })
        .collect()
}
