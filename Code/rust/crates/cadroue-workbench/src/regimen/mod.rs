mod balance;
mod capability;
mod color;
pub mod contract;
mod conversion;
mod course;
mod session;

use alloc::{string::String, vec::Vec};

use cadroue_application::regimen::RegimenEntrance as RegimenUnit;
use cadroue_application::regimen::contract::RegimenContract as _;
use cadroue_application::vault::VaultEntrance;
use cadroue_application::vault::contract::VaultContract;
use cadroue_application::wayfinder::WayfinderEntrance;
use cadroue_application::wayfinder::contract::{WayfinderBinary, WayfinderContract as _};

use crate::regimen::contract::{
    CropboxGesture, CropboxSource, FramerIntent, RegimenBalance, RegimenBalanceAction,
    RegimenBalanceMethod, RegimenColorAction, RegimenColorRetention, RegimenContract, RegimenDraft,
    RegimenFlag, RegimenHistogram, RegimenOption, RegimenRetention, RegimenSection, RegimenSlot,
    RegimenSnapshot, RegimenStanding, RegimenVerdict,
};
use crate::regimen::session::{RegimenState, RegimenTab};

pub struct RegimenSession {
    regimen_unit: RegimenUnit,
    wayfinder_entrance: WayfinderEntrance,
    regimen_vault: VaultEntrance,
    regimen_tools: String,
    regimen_state: RegimenState,
}

pub struct RegimenEntrance;

macro_rules! regimen_edit_run {
    (@edit $($m:ident($($p:ident : $t:ty),+) = $h:path;)+) => {$(
        fn $m(
            &self, regimen_session: &mut RegimenSession, regimen_file_paths: &[String],
            regimen_tab: [u8; 16], $($p: $t),+
        ) -> Result<RegimenVerdict, String> {
            regimen_edit_run!(@body regimen_session, regimen_file_paths, regimen_tab, $h, $($p),+)
        }
    )+};
    (@action $($m:ident($p:ident : $t:ty) = $h:path;)+) => {$(
        fn $m(
            &self, regimen_session: &mut RegimenSession, regimen_tab: [u8; 16],
            $p: $t, regimen_file_paths: &[String],
        ) -> Result<RegimenVerdict, String> {
            regimen_edit_run!(@body regimen_session, regimen_file_paths, regimen_tab, $h, $p)
        }
    )+};
    (@body $s:ident, $f:ident, $t:ident, $h:path, $($p:ident),+) => {{
        let regimen_state = session::regimen_tab_prepare(&mut $s.regimen_state, $t);
        let mut regimen_candidate = regimen_state.clone();
        let mut regimen_verdict = $h(&mut regimen_candidate, $($p),+);
        if regimen_verdict.regimen_standing_kind == RegimenStanding::RegimenStandingRevision {
            regimen_record_save(&regimen_candidate, &$s.regimen_vault)?;
            if let Err(regimen_message) =
                regimen_records_propagate(&regimen_candidate, &$s.regimen_vault, $f)
            {
                if regimen_candidate.regimen_path.is_none() {
                    return Err(regimen_message);
                }
                regimen_verdict.regimen_standing_kind =
                    RegimenStanding::RegimenStandingPropagation(regimen_message);
            }
            *regimen_state = regimen_candidate;
        }
        Ok(regimen_verdict)
    }};
}

macro_rules! regimen_tab_read {
    ($($m:ident -> $t:ty = $f:expr;)+) => {$(
        fn $m(&self, regimen_session: &RegimenSession, regimen_tab: [u8; 16]) -> $t {
            session::regimen_tab_read(&regimen_session.regimen_state, regimen_tab)
                .map($f)
                .unwrap_or_default()
        }
    )+};
}

fn regimen_record_save(
    regimen_tab: &RegimenTab,
    regimen_vault: &VaultEntrance,
) -> Result<(), String> {
    if let Some(regimen_path) = regimen_tab.regimen_path.as_deref() {
        let regimen_entry = conversion::regimen_edit_build(regimen_tab);
        VaultContract::vault_edit_write(regimen_vault, regimen_path, &regimen_entry)
            .map_err(conversion::regimen_failure_format)?;
    }
    Ok(())
}

fn regimen_records_propagate(
    regimen_tab: &RegimenTab,
    regimen_vault: &VaultEntrance,
    regimen_file_paths: &[String],
) -> Result<(), String> {
    if !session::regimen_retention_check(regimen_tab) {
        return Ok(());
    }
    let regimen_color_flag =
        session::regimen_persistence_check(&regimen_tab.regimen_color_retention);
    for regimen_path in regimen_file_paths {
        if regimen_tab.regimen_path.as_deref() == Some(regimen_path.as_str()) {
            continue;
        }
        let regimen_color = regimen_color_flag
            .then(|| -> Result<_, String> {
                let mut regimen_current =
                    VaultContract::vault_edit_read(regimen_vault, regimen_path)
                        .map_err(conversion::regimen_failure_format)?
                        .and_then(|regimen_entry| regimen_entry.vault_edit_color)
                        .map(conversion::regimen_color_read)
                        .unwrap_or_default();
                session::regimen_color_apply(
                    &mut regimen_current,
                    &regimen_tab.regimen_color_retention,
                );
                Ok(regimen_current)
            })
            .transpose()?;
        let regimen_draft = conversion::regimen_draft_build(regimen_tab, regimen_color.as_ref());
        VaultContract::vault_edit_update(regimen_vault, regimen_path, &regimen_draft)
            .map_err(conversion::regimen_failure_format)?;
    }
    Ok(())
}

fn regimen_encoder_resolve(regimen_session: &RegimenSession) -> Option<String> {
    regimen_session.wayfinder_entrance.wayfinder_binary_resolve(
        &regimen_session.regimen_tools,
        WayfinderBinary::WayfinderBinaryEncoder,
    )
}

impl RegimenContract for RegimenEntrance {
    fn regimen_sample_read(
        &self,
        regimen_session: &RegimenSession,
        regimen_sample_source: &str,
        regimen_sample_cursor: f64,
        regimen_sample_region: Option<(f64, f64)>,
        regimen_sample_method: RegimenBalanceMethod,
        regimen_cancellation: &(dyn Fn() -> bool + Send + Sync),
    ) -> Option<[u8; 3]> {
        if regimen_sample_region.is_some()
            && !regimen_session
                .regimen_state
                .regimen_capability
                .regimen_sample_capability
        {
            return None;
        }
        let regimen_encoder = regimen_encoder_resolve(regimen_session)?;
        let regimen_order = conversion::regimen_order_build(
            &regimen_encoder,
            regimen_sample_source,
            regimen_sample_cursor,
            regimen_sample_region,
        );
        let regimen_method = conversion::regimen_method_convert(regimen_sample_method);
        let regimen_unit = &regimen_session.regimen_unit;
        regimen_unit.regimen_sample_read(&regimen_order, regimen_method, regimen_cancellation)
    }
    fn regimen_histogram_read(
        &self,
        regimen_session: &RegimenSession,
        regimen_sample_source: &str,
        regimen_sample_cursor: f64,
        regimen_cancellation: &(dyn Fn() -> bool + Send + Sync),
    ) -> Option<RegimenHistogram> {
        let regimen_encoder = regimen_encoder_resolve(regimen_session)?;
        let regimen_order = conversion::regimen_order_build(
            &regimen_encoder,
            regimen_sample_source,
            regimen_sample_cursor,
            None,
        );
        let regimen_unit = &regimen_session.regimen_unit;
        regimen_unit
            .regimen_histogram_read(&regimen_order, regimen_cancellation)
            .map(conversion::regimen_histogram_convert)
    }
    fn regimen_create(
        &self,
        regimen_unit: RegimenUnit,
        wayfinder_entrance: WayfinderEntrance,
        regimen_vault: VaultEntrance,
    ) -> RegimenSession {
        RegimenSession {
            regimen_unit,
            wayfinder_entrance,
            regimen_vault,
            regimen_tools: String::new(),
            regimen_state: RegimenState::default(),
        }
    }
    fn regimen_tools_set(&self, regimen_session: &mut RegimenSession, regimen_tools: String) {
        regimen_session.regimen_tools = regimen_tools;
    }
    fn regimen_tab_add(&self, regimen_session: &mut RegimenSession, regimen_tab: [u8; 16]) {
        let _ = session::regimen_tab_prepare(&mut regimen_session.regimen_state, regimen_tab);
    }
    fn regimen_tab_remove(&self, regimen_session: &mut RegimenSession, regimen_tab: [u8; 16]) {
        session::regimen_tab_remove(&mut regimen_session.regimen_state, regimen_tab);
    }
    fn regimen_source_sync(
        &self,
        regimen_session: &mut RegimenSession,
        regimen_tab: [u8; 16],
        regimen_path: Option<String>,
        regimen_duration: Option<u128>,
        regimen_source: CropboxSource,
        regimen_access_flag: bool,
    ) -> Result<(), String> {
        let regimen_entry = match &regimen_path {
            Some(regimen_path) => {
                VaultContract::vault_edit_read(&regimen_session.regimen_vault, regimen_path)
                    .map_err(conversion::regimen_failure_format)?
                    .map(conversion::regimen_edit_read)
                    .unwrap_or_default()
            }
            None => Default::default(),
        };
        let (regimen_duration, regimen_source, regimen_access_flag) = if regimen_path.is_some() {
            (regimen_duration, regimen_source, regimen_access_flag)
        } else {
            (None, CropboxSource::default(), false)
        };
        let regimen_state =
            session::regimen_tab_prepare(&mut regimen_session.regimen_state, regimen_tab);
        session::regimen_source_set(
            regimen_state,
            regimen_path,
            regimen_duration,
            regimen_source,
            regimen_access_flag,
            regimen_entry,
        );
        Ok(())
    }
    fn regimen_capability_sync(
        &self,
        regimen_session: &mut RegimenSession,
        roundsman_result: crate::roundsman::contract::RoundsmanResult,
    ) {
        let regimen_capability = capability::regimen_capability_build(roundsman_result);
        session::regimen_capability_sync(&mut regimen_session.regimen_state, regimen_capability);
    }

    regimen_tab_read! {
        regimen_snapshot_read -> Option<RegimenSnapshot> =
            |regimen_state| Some(session::regimen_snapshot_build(regimen_state));
        regimen_work_resolve -> (FramerIntent, Option<RegimenBalance>) =
            color::regimen_work_resolve;
        regimen_color_resolve -> Vec<RegimenDraft> = color::regimen_color_resolve;
        regimen_retention_read -> (Option<RegimenRetention>, Option<RegimenColorRetention>) =
            session::regimen_retention_read;
    }

    regimen_edit_run! {
        @edit
        regimen_section_enable(regimen_section: RegimenSection, regimen_flag: bool) =
            course::regimen_section_enable;
        regimen_inset_set(regimen_slot: RegimenSlot, regimen_value: u32) =
            course::regimen_inset_set;
        regimen_ratio_set(regimen_width: u32, regimen_height: u32) = course::regimen_ratio_set;
        regimen_option_select(regimen_option: RegimenOption) = course::regimen_option_select;
        regimen_flag_change(regimen_flag: RegimenFlag, regimen_value: bool) =
            course::regimen_flag_change;
        regimen_crop_draw(regimen_gesture: CropboxGesture) = course::regimen_crop_draw;
    }

    regimen_edit_run! {
        @action
        regimen_balance_apply(regimen_balance_action: RegimenBalanceAction) =
            balance::regimen_balance_apply;
        regimen_color_apply(regimen_color_action: RegimenColorAction) = color::regimen_color_apply;
    }

    fn regimen_section_persist(
        &self,
        regimen_session: &mut RegimenSession,
        regimen_file_paths: &[String],
        regimen_tab: [u8; 16],
        regimen_section: RegimenSection,
        regimen_flag: bool,
    ) -> Result<RegimenVerdict, String> {
        let regimen_state =
            session::regimen_tab_prepare(&mut regimen_session.regimen_state, regimen_tab);
        let mut regimen_candidate = regimen_state.clone();
        let regimen_verdict =
            session::regimen_section_persist(&mut regimen_candidate, regimen_section, regimen_flag);
        if regimen_verdict.regimen_standing_kind == RegimenStanding::RegimenStandingRevision {
            regimen_records_propagate(
                &regimen_candidate,
                &regimen_session.regimen_vault,
                regimen_file_paths,
            )?;
            *regimen_state = regimen_candidate;
        }
        Ok(regimen_verdict)
    }

    fn regimen_retention_write(
        &self,
        regimen_session: &mut RegimenSession,
        regimen_tab: [u8; 16],
        regimen_edit: Option<RegimenRetention>,
        regimen_color: Option<RegimenColorRetention>,
    ) {
        let regimen_state =
            session::regimen_tab_prepare(&mut regimen_session.regimen_state, regimen_tab);
        session::regimen_retention_write(regimen_state, regimen_edit, regimen_color);
    }
}
