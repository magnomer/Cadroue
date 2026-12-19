use cadroue_workbench::quire::contract::{QuireKind, QuireTitle};
use cadroue_workbench::weir::contract::{WeirBoard, WeirReason};

use crate::weir::contract::{WeirTarget, WeirView};

pub(super) fn weir_destination_check(
    weir_source: [u8; 16],
    weir_target: Option<[u8; 16]>,
    weir_target_kind: Option<QuireKind>,
) -> Result<Option<[u8; 16]>, WeirReason> {
    let Some(weir_key) = weir_target.filter(|weir_item| *weir_item != [0; 16]) else {
        return Ok(None);
    };
    if weir_key == weir_source {
        return Err(WeirReason::WeirReasonUnsuitability);
    }
    match weir_target_kind {
        None => Err(WeirReason::WeirReasonAbsence),
        Some(QuireKind::QuireKindBatch) => Err(WeirReason::WeirReasonUnsuitability),
        Some(_) => Ok(Some(weir_key)),
    }
}

pub(super) fn weir_view_build(
    weir_tab: [u8; 16],
    weir_board: WeirBoard,
    quire_titles: &[QuireTitle],
) -> WeirView {
    let weir_view_target = quire_titles
        .iter()
        .filter(|quire_title| {
            quire_title.quire_tab.quire_identity != weir_tab
                && quire_title.quire_tab.quire_kind != QuireKind::QuireKindBatch
        })
        .map(|quire_title| WeirTarget {
            weir_target_id: quire_title.quire_tab.quire_identity,
            weir_target_kind: quire_title.quire_tab.quire_kind,
            weir_target_name: quire_title.quire_tab.quire_name.clone(),
            weir_target_ordinal: quire_title.quire_ordinal,
        })
        .collect();
    WeirView {
        weir_view_rule: weir_board.weir_board_rule,
        weir_view_selection: weir_board.weir_board_selection,
        weir_view_target,
    }
}
