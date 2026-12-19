use crate::lading::contract::LadingReading;
use alloc::{string::String, vec::Vec};

use cadroue_application::covey::CoveyEntrance as CoveyApplication;
use cadroue_application::mintage::MintageEntrance;
use cadroue_application::wayfinder::WayfinderEntrance;

pub use crate::covey::CoveySession;

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum CoveyMode {
    #[default]
    CoveyModeManual,
    CoveyModeAuto,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum CoveyMatchMode {
    #[default]
    CoveyStrictMode,
    CoveyLooseMode,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum CoveyNaming {
    CoveyFirstNaming,
    #[default]
    CoveyNamingBase,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CoveyReason {
    CoveyReasonAbsence,
    CoveyReasonUnsuitability,
    CoveyReasonEmptiness,
    CoveyReasonUnavailability,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CoveyGroup {
    pub covey_group_id: [u8; 16],
    pub covey_group_name: String,
    pub covey_group_path: Vec<String>,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct CoveyBoard {
    pub covey_board_group: Vec<CoveyGroup>,
    pub covey_board_mode: CoveyMode,
    pub covey_board_criterion: CoveyMatchMode,
    pub covey_board_naming: CoveyNaming,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CoveySkip {
    pub covey_skip_name: String,
    pub covey_skip_count: usize,
    pub covey_skip_total: usize,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct CoveyEvaluation {
    pub covey_evaluation_group: Vec<CoveyGroup>,
    pub covey_evaluation_skip: Vec<CoveySkip>,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct CoveyPlan {
    pub covey_plan_mode: CoveyMode,
    pub covey_plan_criterion: CoveyMatchMode,
    pub covey_plan_naming: CoveyNaming,
}

pub enum CoveyEdit<'edit> {
    CoveyInsertEdit {
        covey_edit_group: [u8; 16],
        covey_edit_index: usize,
        covey_edit_paths: &'edit [String],
    },
    CoveyMoveEdit {
        covey_edit_source: [u8; 16],
        covey_edit_target: [u8; 16],
        covey_edit_path: &'edit str,
        covey_edit_index: usize,
    },
    CoveyUpdateEdit {
        covey_edit_group: [u8; 16],
        covey_edit_name: &'edit str,
    },
    CoveyDeleteEdit {
        covey_edit_group: [u8; 16],
    },
    CoveyRemoveEdit {
        covey_edit_group: [u8; 16],
        covey_edit_path: &'edit str,
    },
    CoveySortEdit,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CoveySetting<'setting> {
    CoveyModeSetting(CoveyMode),
    CoveyCriterionSetting(CoveyMatchMode),
    CoveyNamingSetting(CoveyNaming),
    CoveyResolveSetting(CoveyMatchMode),
    CoveySyncSetting,
    CoveyClearSetting(&'setting [String]),
}

pub trait CoveyContract {
    fn covey_create(
        &self,
        covey_application: CoveyApplication,
        wayfinder_entrance: WayfinderEntrance,
        mintage_entrance: MintageEntrance,
    ) -> CoveySession;

    fn covey_read(&self, covey_session: &CoveySession, covey_tab: [u8; 16]) -> CoveyBoard;

    fn covey_group_create(
        &self,
        covey_session: &mut CoveySession,
        covey_tab: [u8; 16],
        covey_source: Option<[u8; 16]>,
        covey_name: &str,
        covey_paths: &[String],
    ) -> Result<CoveyGroup, CoveyReason>;

    fn covey_edit_apply(
        &self,
        covey_session: &mut CoveySession,
        covey_tab: [u8; 16],
        covey_edit: CoveyEdit<'_>,
    ) -> Result<bool, CoveyReason>;

    fn covey_setting_apply(
        &self,
        covey_session: &mut CoveySession,
        covey_tab: [u8; 16],
        covey_setting: CoveySetting<'_>,
        covey_reading: Option<&LadingReading>,
    ) -> Result<bool, CoveyReason>;

    fn covey_path_clear(
        &self,
        covey_session: &mut CoveySession,
        covey_tab: [u8; 16],
        covey_paths: &[String],
    ) -> bool;

    fn covey_tab_clear(&self, covey_session: &mut CoveySession, covey_tab: [u8; 16]);

    fn covey_group_filter(
        &self,
        covey_session: &CoveySession,
        covey_tab: [u8; 16],
        covey_seal_list: &[String],
        covey_cohort: Option<&[String]>,
    ) -> CoveyEvaluation;

    fn covey_plan_read(&self, covey_session: &CoveySession, covey_tab: [u8; 16]) -> CoveyPlan;

    fn covey_plan_write(
        &self,
        covey_session: &mut CoveySession,
        covey_tab: [u8; 16],
        covey_plan: CoveyPlan,
    );
}
