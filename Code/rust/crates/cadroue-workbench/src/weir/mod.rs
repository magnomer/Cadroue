pub mod contract;
mod conversion;
mod session;

use alloc::vec::Vec;
use cadroue_application::{
    docket::{DocketEntrance, contract::DocketContract},
    mintage::{MintageEntrance, contract::MintageContract},
};

use crate::weir::contract::{
    WeirAnswer, WeirBoard, WeirContent, WeirContract, WeirForm, WeirJoin, WeirKind, WeirReason,
    WeirRouteDecision, WeirRule, WeirTab,
};

pub struct WeirSession {
    weir_mintage: MintageEntrance,
    weir_docket: DocketEntrance,
    weir_boards: session::WeirBoardMap,
}

pub struct WeirEntrance;

impl WeirContract for WeirEntrance {
    fn weir_create(
        &self,
        weir_mintage: MintageEntrance,
        weir_docket: DocketEntrance,
    ) -> WeirSession {
        WeirSession {
            weir_mintage,
            weir_docket,
            weir_boards: session::WeirBoardMap::new(),
        }
    }

    fn weir_read(&self, weir_session: &WeirSession, weir_tab: [u8; 16]) -> WeirBoard {
        weir_session
            .weir_boards
            .get(&weir_tab)
            .cloned()
            .unwrap_or_default()
    }

    fn weir_add(
        &self,
        weir_session: &mut WeirSession,
        weir_tab: [u8; 16],
        weir_form: WeirForm,
    ) -> Result<[u8; 16], WeirReason> {
        if weir_form == WeirForm::WeirFormRemainder
            && session::weir_remainder_check(&weir_session.weir_boards, weir_tab)
        {
            return Err(WeirReason::WeirReasonDuplicate);
        }
        let Ok(weir_rule_id) = MintageContract::mintage_id_create(&weir_session.weir_mintage)
        else {
            return Err(WeirReason::WeirUnreachableReason);
        };
        session::weir_board_append(
            &mut weir_session.weir_boards,
            weir_tab,
            weir_rule_id,
            weir_form,
        );
        Ok(weir_rule_id)
    }

    fn weir_remove(
        &self,
        weir_session: &mut WeirSession,
        weir_tab: [u8; 16],
        weir_rule_id: [u8; 16],
    ) -> Result<(), WeirReason> {
        session::weir_rule_remove(&mut weir_session.weir_boards, weir_tab, weir_rule_id)
    }

    fn weir_select(
        &self,
        weir_session: &mut WeirSession,
        weir_tab: [u8; 16],
        weir_selection: Option<[u8; 16]>,
    ) -> Result<bool, WeirReason> {
        session::weir_rule_select(&mut weir_session.weir_boards, weir_tab, weir_selection)
    }

    fn weir_move(
        &self,
        weir_session: &mut WeirSession,
        weir_tab: [u8; 16],
        weir_rule_id: [u8; 16],
        weir_index: usize,
    ) -> Result<bool, WeirReason> {
        session::weir_rule_move(
            &mut weir_session.weir_boards,
            weir_tab,
            weir_rule_id,
            weir_index,
        )
    }

    fn weir_update(
        &self,
        weir_session: &mut WeirSession,
        weir_tab: [u8; 16],
        weir_rule_id: [u8; 16],
        weir_kind: WeirKind,
        weir_value: &str,
    ) -> Result<bool, WeirReason> {
        session::weir_clause_update(
            &mut weir_session.weir_boards,
            weir_tab,
            weir_rule_id,
            weir_kind,
            weir_value,
        )
    }

    fn weir_change(
        &self,
        weir_session: &mut WeirSession,
        weir_tab: [u8; 16],
        weir_rule_id: [u8; 16],
        weir_kind: WeirKind,
        weir_case: bool,
    ) -> Result<bool, WeirReason> {
        session::weir_clause_change(
            &mut weir_session.weir_boards,
            weir_tab,
            weir_rule_id,
            weir_kind,
            weir_case,
        )
    }

    fn weir_attach(
        &self,
        weir_session: &mut WeirSession,
        weir_tab: [u8; 16],
        weir_rule_id: [u8; 16],
        weir_kind: WeirKind,
        weir_join: WeirJoin,
    ) -> Result<bool, WeirReason> {
        session::weir_clause_attach(
            &mut weir_session.weir_boards,
            weir_tab,
            weir_rule_id,
            weir_kind,
            weir_join,
        )
    }

    fn weir_parse(
        &self,
        weir_session: &mut WeirSession,
        weir_tab: [u8; 16],
        weir_rule_id: [u8; 16],
        weir_pattern: &str,
    ) -> Result<bool, WeirReason> {
        session::weir_pattern_parse(
            &mut weir_session.weir_boards,
            weir_tab,
            weir_rule_id,
            weir_pattern,
        )
    }

    fn weir_match(
        &self,
        weir_session: &mut WeirSession,
        weir_tab: [u8; 16],
        weir_rule_id: [u8; 16],
        weir_whole_filename: bool,
    ) -> Result<bool, WeirReason> {
        session::weir_pattern_match(
            &mut weir_session.weir_boards,
            weir_tab,
            weir_rule_id,
            weir_whole_filename,
        )
    }

    fn weir_send(
        &self,
        weir_session: &mut WeirSession,
        weir_tab: [u8; 16],
        weir_rule_id: [u8; 16],
        weir_target: Option<[u8; 16]>,
    ) -> Result<bool, WeirReason> {
        session::weir_target_send(
            &mut weir_session.weir_boards,
            weir_tab,
            weir_rule_id,
            weir_target,
        )
    }

    fn weir_tab_clear(&self, weir_session: &mut WeirSession, weir_tab: [u8; 16]) -> Vec<[u8; 16]> {
        session::weir_board_clear(&mut weir_session.weir_boards, weir_tab)
    }

    fn weir_rule_read(&self, weir_session: &WeirSession, weir_tab: [u8; 16]) -> Vec<WeirRule> {
        weir_session
            .weir_boards
            .get(&weir_tab)
            .map(|weir_board| weir_board.weir_board_rule.clone())
            .unwrap_or_default()
    }

    fn weir_rule_replace(
        &self,
        weir_session: &mut WeirSession,
        weir_tab: [u8; 16],
        mut weir_rules: Vec<WeirRule>,
    ) -> Result<(), WeirReason> {
        for weir_rule in &mut weir_rules {
            if weir_rule.weir_rule_id == [0; 16] {
                let Ok(weir_rule_id) =
                    MintageContract::mintage_id_create(&weir_session.weir_mintage)
                else {
                    return Err(WeirReason::WeirUnreachableReason);
                };
                weir_rule.weir_rule_id = weir_rule_id;
            }
        }
        session::weir_board_replace(&mut weir_session.weir_boards, weir_tab, weir_rules);
        Ok(())
    }

    fn weir_route_read(&self, weir_session: &WeirSession) -> Vec<([u8; 16], [u8; 16])> {
        session::weir_routes_read(&weir_session.weir_boards)
    }

    fn weir_route_resolve(
        &self,
        weir_session: &WeirSession,
        weir_source: [u8; 16],
        weir_rules: &[WeirRule],
        weir_tabs: &[WeirTab],
        weir_targets: &[[u8; 16]],
        weir_name: &str,
    ) -> WeirRouteDecision {
        let docket_rules = conversion::weir_rules_convert(weir_rules);
        let docket_tabs = conversion::weir_tabs_convert(weir_tabs);
        let docket_decision = DocketContract::docket_route_resolve(
            &weir_session.weir_docket,
            weir_source,
            &docket_rules,
            &docket_tabs,
            weir_targets,
            weir_name,
        );
        conversion::weir_decision_convert(docket_decision)
    }

    fn weir_stage_resolve(
        &self,
        weir_session: &WeirSession,
        weir_rules: &[([u8; 16], WeirContent)],
        weir_targets: &[[u8; 16]],
        weir_name: &str,
    ) -> WeirAnswer {
        let docket_rules = conversion::weir_stage_convert(weir_rules);
        let docket_answer = DocketContract::docket_stage_resolve(
            &weir_session.weir_docket,
            &docket_rules,
            weir_targets,
            weir_name,
        );
        conversion::weir_answer_convert(docket_answer)
    }
}
