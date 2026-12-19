use alloc::{collections::BTreeMap, string::String, sync::Arc, vec::Vec};

use cadroue_application::marshal::contract::MarshalToken;
use cadroue_application::supply::ApplicationSupply;

use crate::formulary::contract::FormularyEntry;
use crate::lading::contract::LadingSnapshot;
use crate::sortie::contract::{
    SortieKind, SortiePendingNotice, SortieRefusal, SortieRelayOrder, SortieStartRefusal,
    SortieStartState, SortieTarget, SortieWorkRow, SortieWorkSummary,
};

use super::plan::{SortieDelivery, SortieMember};

pub struct SortieSession {
    pub(super) sortie_supply: Arc<ApplicationSupply>,
    pub(super) sortie_board_map: BTreeMap<[u8; 16], SortieBoard>,
    pub(super) sortie_serial: Option<u64>,
    pub(super) sortie_generation: u64,
    pub(super) sortie_reservation: Option<(u64, [u8; 16])>,
    pub(super) sortie_operation: Option<SortieActiveOperation>,
    pub(super) sortie_receipt: Option<SortieRetainedReceipt>,
    pub(super) sortie_barriers: Vec<MarshalToken>,
    pub(super) sortie_notices: Vec<SortiePendingNotice>,
}

pub(super) struct SortieActiveOperation {
    pub(super) sortie_active_serial: u64,
    pub(super) sortie_active_generation: u64,
    pub(super) sortie_active_tab: [u8; 16],
    pub(super) sortie_active_refusal: Option<SortieRefusal>,
    pub(super) sortie_active_token: MarshalToken,
}

pub(super) struct SortieRetainedReceipt {
    pub(super) sortie_retained_summary: SortieWorkSummary,
    pub(super) sortie_retained_rows: Vec<SortieWorkRow>,
    pub(super) sortie_receipt_generation: u64,
    pub(super) sortie_receipt_expiry: u64,
}

#[must_use]
pub struct SortieDrain {
    pub(super) sortie_drain_supply: Option<Arc<ApplicationSupply>>,
    pub(super) sortie_drain_tokens: Vec<MarshalToken>,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub(super) struct SortieBoard {
    pub(super) sortie_board_target: SortieTarget,
    pub(super) sortie_board_automation: bool,
}

pub(super) fn sortie_create(sortie_supply: Arc<ApplicationSupply>) -> SortieSession {
    SortieSession {
        sortie_supply,
        sortie_board_map: BTreeMap::new(),
        sortie_serial: Some(1),
        sortie_generation: 1,
        sortie_reservation: None,
        sortie_operation: None,
        sortie_receipt: None,
        sortie_barriers: Vec::new(),
        sortie_notices: Vec::new(),
    }
}

pub(super) fn sortie_notices_remove(
    sortie_session: &mut SortieSession,
) -> Vec<SortiePendingNotice> {
    core::mem::take(&mut sortie_session.sortie_notices)
}

pub(super) fn sortie_start_finish(
    sortie_session: &mut SortieSession,
    (sortie_entry_serial, sortie_entry_tab, sortie_entry_refusal): (
        u64,
        [u8; 16],
        Option<SortieRefusal>,
    ),
    sortie_entry_result: Result<MarshalToken, SortieRefusal>,
    sortie_entry_moment: u64,
) -> SortieStartState {
    super::work::sortie_receipt_clear(sortie_session, sortie_entry_moment);
    sortie_session.sortie_reservation = None;
    let Ok(sortie_token) = sortie_entry_result else {
        return super::work::sortie_rejection_build(SortieStartRefusal::SortieStartSpawn, None);
    };
    let sortie_generation = sortie_session.sortie_generation;
    sortie_session.sortie_serial = sortie_entry_serial.checked_add(1);
    sortie_session.sortie_operation = Some(SortieActiveOperation {
        sortie_active_serial: sortie_entry_serial,
        sortie_active_generation: sortie_generation,
        sortie_active_tab: sortie_entry_tab,
        sortie_active_refusal: sortie_entry_refusal,
        sortie_active_token: sortie_token,
    });
    SortieStartState::SortieStartAcceptance {
        sortie_start_serial: sortie_entry_serial,
        sortie_start_tab: sortie_entry_tab,
        sortie_start_generation: sortie_generation,
    }
}

pub(super) fn sortie_delivery_open(
    sortie_session: &mut SortieSession,
    (sortie_kind, sortie_origin, sortie_title): (SortieKind, [u8; 16], String),
    sortie_selection: Result<FormularyEntry, SortieRefusal>,
) -> Result<(u64, SortieDelivery, Option<SortieRefusal>), SortieStartState> {
    let sortie_relay_order =
        super::work::sortie_overlap_check(sortie_session, SortieRelayOrder::default())?;
    let (sortie_relay_source, sortie_relay_target) =
        super::plan::sortie_target_read(sortie_session, sortie_origin, None);
    let Some(sortie_serial) = sortie_session.sortie_serial else {
        return Err(super::work::sortie_rejection_build(
            SortieStartRefusal::SortieStartExhaustion,
            None,
        ));
    };
    let sortie_plan_refusal = sortie_selection.as_ref().err().copied();
    let sortie_delivery = super::plan::sortie_delivery_build(
        sortie_kind,
        sortie_selection.ok(),
        Some(sortie_relay_target),
        sortie_relay_source,
        sortie_title,
        &sortie_relay_order.sortie_relay_routes,
    );
    sortie_session.sortie_reservation = Some((0, sortie_relay_source));
    Ok((sortie_serial, sortie_delivery, sortie_plan_refusal))
}

pub(super) fn sortie_start_open(
    sortie_session: &mut SortieSession,
    sortie_header: (SortieKind, [u8; 16], String),
    sortie_sources: LadingSnapshot,
    sortie_selection: Result<FormularyEntry, SortieRefusal>,
) -> Result<
    (
        u64,
        Vec<SortieMember>,
        SortieDelivery,
        Option<SortieRefusal>,
    ),
    SortieStartState,
> {
    let (sortie_serial, sortie_delivery, sortie_plan_refusal) =
        sortie_delivery_open(sortie_session, sortie_header, sortie_selection)?;
    let sortie_members = super::plan::sortie_members_build(sortie_sources);
    Ok((
        sortie_serial,
        sortie_members,
        sortie_delivery,
        sortie_plan_refusal,
    ))
}
