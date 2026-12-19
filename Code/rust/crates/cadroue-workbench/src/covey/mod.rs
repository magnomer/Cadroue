pub mod contract;
mod session;

use crate::lading::contract::LadingReading;
use alloc::collections::{BTreeMap, BTreeSet};
use alloc::{string::String, vec::Vec};

use cadroue_application::covey::{CoveyEntrance as CoveyApplication, contract as covey_unit};
use cadroue_application::mintage::{MintageEntrance, contract::MintageContract};
use cadroue_application::wayfinder::{WayfinderEntrance, contract::WayfinderContract as _};

use crate::covey::contract::{
    CoveyBoard, CoveyContract, CoveyEdit, CoveyEvaluation, CoveyGroup, CoveyMatchMode, CoveyMode,
    CoveyNaming, CoveyPlan, CoveyReason, CoveySetting,
};

pub struct CoveySession {
    covey_application: CoveyApplication,
    wayfinder_entrance: WayfinderEntrance,
    mintage_entrance: MintageEntrance,
    pub(super) covey_board_table: BTreeMap<[u8; 16], CoveyBoard>,
    pub(super) covey_stamp_table: BTreeMap<[u8; 16], Vec<(String, bool)>>,
}

pub struct CoveyEntrance;

impl CoveyContract for CoveyEntrance {
    fn covey_create(
        &self,
        covey_application: CoveyApplication,
        wayfinder_entrance: WayfinderEntrance,
        mintage_entrance: MintageEntrance,
    ) -> CoveySession {
        CoveySession {
            covey_application,
            wayfinder_entrance,
            mintage_entrance,
            covey_board_table: BTreeMap::new(),
            covey_stamp_table: BTreeMap::new(),
        }
    }

    fn covey_read(&self, covey_session: &CoveySession, covey_tab: [u8; 16]) -> CoveyBoard {
        covey_session
            .covey_board_table
            .get(&covey_tab)
            .cloned()
            .unwrap_or_default()
    }

    fn covey_group_create(
        &self,
        covey_session: &mut CoveySession,
        covey_tab: [u8; 16],
        covey_source: Option<[u8; 16]>,
        covey_name: &str,
        covey_paths: &[String],
    ) -> Result<CoveyGroup, CoveyReason> {
        let covey_id = MintageContract::mintage_id_create(&covey_session.mintage_entrance)
            .map_err(|_| CoveyReason::CoveyReasonUnavailability)?;
        let wayfinder_entrance = &covey_session.wayfinder_entrance;
        let covey_board = covey_session
            .covey_board_table
            .entry(covey_tab)
            .or_default();
        session::covey_group_create(
            covey_board,
            covey_id,
            covey_source,
            String::from(covey_name),
            covey_pairs_read(covey_paths, wayfinder_entrance),
            &covey_keys_build(covey_board, wayfinder_entrance),
        )
    }

    fn covey_edit_apply(
        &self,
        covey_session: &mut CoveySession,
        covey_tab: [u8; 16],
        covey_edit: CoveyEdit<'_>,
    ) -> Result<bool, CoveyReason> {
        use CoveyEdit::*;
        let covey_application = &covey_session.covey_application;
        let wayfinder_entrance = &covey_session.wayfinder_entrance;
        let Some(covey_board) = covey_session.covey_board_table.get_mut(&covey_tab) else {
            return match covey_edit {
                CoveySortEdit => Ok(false),
                _ => Err(CoveyReason::CoveyReasonAbsence),
            };
        };
        let covey_key_table = match covey_edit {
            CoveyInsertEdit { .. } | CoveyMoveEdit { .. } | CoveyRemoveEdit { .. } => {
                covey_keys_build(covey_board, wayfinder_entrance)
            }
            _ => BTreeMap::new(),
        };
        match covey_edit {
            CoveyInsertEdit {
                covey_edit_group,
                covey_edit_index,
                covey_edit_paths,
            } => session::covey_group_insert(
                covey_board,
                covey_edit_group,
                covey_edit_index,
                covey_pairs_read(covey_edit_paths, wayfinder_entrance),
                &covey_key_table,
            ),
            CoveyMoveEdit {
                covey_edit_source,
                covey_edit_target,
                covey_edit_path,
                covey_edit_index,
            } => session::covey_group_move(
                covey_board,
                covey_edit_source,
                covey_edit_target,
                &wayfinder_entrance.wayfinder_key_read(covey_edit_path),
                covey_edit_index,
                &covey_key_table,
            ),
            CoveyUpdateEdit {
                covey_edit_group,
                covey_edit_name,
            } => session::covey_group_update(covey_board, covey_edit_group, covey_edit_name),
            CoveyDeleteEdit { covey_edit_group } => {
                session::covey_group_delete(covey_board, covey_edit_group)
            }
            CoveyRemoveEdit {
                covey_edit_group,
                covey_edit_path,
            } => session::covey_path_remove(
                covey_board,
                covey_edit_group,
                &wayfinder_entrance.wayfinder_key_read(covey_edit_path),
                &covey_key_table,
            ),
            CoveySortEdit => {
                let mut covey_flag = false;
                for covey_group in &mut covey_board.covey_board_group {
                    let covey_paths = covey_unit::CoveyContract::covey_paths_sort(
                        covey_application,
                        &covey_items_build(covey_group.covey_group_path.iter(), wayfinder_entrance),
                    );
                    if covey_paths != covey_group.covey_group_path {
                        covey_group.covey_group_path = covey_paths;
                        covey_flag = true;
                    }
                }
                Ok(covey_flag)
            }
        }
    }

    fn covey_setting_apply(
        &self,
        covey_session: &mut CoveySession,
        covey_tab: [u8; 16],
        covey_setting: CoveySetting<'_>,
        covey_reading: Option<&LadingReading>,
    ) -> Result<bool, CoveyReason> {
        use CoveySetting::*;
        let covey_flag = covey_session
            .covey_board_table
            .get(&covey_tab)
            .is_some_and(|covey_board| covey_board.covey_board_mode == CoveyMode::CoveyModeAuto);
        let (covey_mode, covey_pending_setting) = match covey_setting {
            CoveyResolveSetting(covey_criterion) => (Some((covey_criterion, None, false)), None),
            CoveySyncSetting | CoveyClearSetting(_) if covey_flag => (None, None),
            CoveyClearSetting(covey_clear_paths) => {
                return Ok(CoveyContract::covey_path_clear(
                    self,
                    covey_session,
                    covey_tab,
                    covey_clear_paths,
                ));
            }
            CoveySyncSetting => return Ok(false),
            _ => {
                let Some((covey_mode, covey_criterion, covey_naming)) =
                    session::covey_setting_resolve(covey_session, covey_tab, covey_setting)
                else {
                    return Ok(false);
                };
                if covey_mode == CoveyMode::CoveyModeManual {
                    let covey_board = covey_session
                        .covey_board_table
                        .entry(covey_tab)
                        .or_default();
                    session::covey_setting_update(covey_board, covey_setting);
                    covey_session.covey_stamp_table.remove(&covey_tab);
                    return Ok(true);
                }
                (
                    Some((covey_criterion, Some(covey_naming), true)),
                    Some(covey_setting),
                )
            }
        };
        covey_auto_apply(
            covey_session,
            covey_tab,
            covey_reading,
            covey_mode,
            covey_pending_setting,
        )
    }

    fn covey_path_clear(
        &self,
        covey_session: &mut CoveySession,
        covey_tab: [u8; 16],
        covey_paths: &[String],
    ) -> bool {
        if covey_paths.is_empty() {
            return false;
        }
        let wayfinder_entrance = &covey_session.wayfinder_entrance;
        let Some(covey_board) = covey_session.covey_board_table.get_mut(&covey_tab) else {
            return false;
        };
        session::covey_path_clear(
            covey_board,
            &covey_keys_read(covey_paths, wayfinder_entrance),
            &covey_keys_build(covey_board, wayfinder_entrance),
        )
    }

    fn covey_tab_clear(&self, covey_session: &mut CoveySession, covey_tab: [u8; 16]) {
        covey_session.covey_board_table.remove(&covey_tab);
        covey_session.covey_stamp_table.remove(&covey_tab);
    }

    fn covey_group_filter(
        &self,
        covey_session: &CoveySession,
        covey_tab: [u8; 16],
        covey_seal_list: &[String],
        covey_cohort: Option<&[String]>,
    ) -> CoveyEvaluation {
        let Some(covey_board) = covey_session.covey_board_table.get(&covey_tab) else {
            return CoveyEvaluation::default();
        };
        let wayfinder_entrance = &covey_session.wayfinder_entrance;
        session::covey_group_filter(
            covey_board,
            &covey_keys_read(covey_seal_list, wayfinder_entrance),
            covey_cohort
                .map(|covey_list| covey_keys_read(covey_list, wayfinder_entrance))
                .as_ref(),
            &covey_keys_build(covey_board, wayfinder_entrance),
        )
    }

    fn covey_plan_read(&self, covey_session: &CoveySession, covey_tab: [u8; 16]) -> CoveyPlan {
        session::covey_plan_read(covey_session, covey_tab)
    }

    fn covey_plan_write(
        &self,
        covey_session: &mut CoveySession,
        covey_tab: [u8; 16],
        covey_plan: CoveyPlan,
    ) {
        session::covey_plan_write(covey_session, covey_tab, covey_plan);
    }
}

fn covey_keys_read(
    covey_paths: &[String],
    wayfinder_entrance: &WayfinderEntrance,
) -> BTreeSet<String> {
    covey_paths
        .iter()
        .map(|covey_path| wayfinder_entrance.wayfinder_key_read(covey_path))
        .collect()
}

fn covey_pairs_read(
    covey_paths: &[String],
    wayfinder_entrance: &WayfinderEntrance,
) -> Vec<(String, String)> {
    covey_paths
        .iter()
        .map(|covey_path| {
            (
                covey_path.clone(),
                wayfinder_entrance.wayfinder_key_read(covey_path),
            )
        })
        .collect()
}

fn covey_keys_build(
    covey_board: &CoveyBoard,
    wayfinder_entrance: &WayfinderEntrance,
) -> BTreeMap<String, String> {
    covey_board
        .covey_board_group
        .iter()
        .flat_map(|covey_group| covey_pairs_read(&covey_group.covey_group_path, wayfinder_entrance))
        .collect()
}

fn covey_items_build<'covey>(
    covey_paths: impl Iterator<Item = &'covey String>,
    wayfinder_entrance: &WayfinderEntrance,
) -> Vec<covey_unit::CoveyItem> {
    covey_paths
        .map(|covey_path| covey_unit::CoveyItem {
            covey_item_path: covey_path.clone(),
            covey_item_stem: wayfinder_entrance.wayfinder_stem_read(covey_path),
        })
        .collect()
}

fn covey_auto_apply(
    covey_session: &mut CoveySession,
    covey_tab: [u8; 16],
    covey_reading: Option<&LadingReading>,
    covey_mode: Option<(CoveyMatchMode, Option<CoveyNaming>, bool)>,
    covey_pending_setting: Option<CoveySetting<'_>>,
) -> Result<bool, CoveyReason> {
    let covey_stamp = covey_reading
        .into_iter()
        .flat_map(|covey_data| &covey_data.lading_reading_entries)
        .map(|covey_entry| {
            (
                &covey_entry.lading_entry_path,
                covey_entry.lading_entry_seal,
            )
        });
    let Some((covey_criterion, covey_naming, covey_stamp_flag)) =
        session::covey_mode_read(covey_session, covey_tab, covey_stamp.clone(), covey_mode)
    else {
        return Ok(false);
    };
    let covey_list = covey_unit::CoveyContract::covey_groups_resolve(
        &covey_session.covey_application,
        &covey_items_build(
            covey_stamp
                .clone()
                .filter_map(|(covey_path, covey_seal)| (!covey_seal).then_some(covey_path)),
            &covey_session.wayfinder_entrance,
        ),
        match covey_criterion {
            CoveyMatchMode::CoveyStrictMode => covey_unit::CoveyMatchMode::CoveyStrictMode,
            CoveyMatchMode::CoveyLooseMode => covey_unit::CoveyMatchMode::CoveyLooseMode,
        },
        match covey_naming {
            CoveyNaming::CoveyFirstNaming => covey_unit::CoveyNaming::CoveyFirstNaming,
            CoveyNaming::CoveyNamingBase => covey_unit::CoveyNaming::CoveyNamingBase,
        },
    );
    let covey_match_flag =
        covey_session
            .covey_board_table
            .get(&covey_tab)
            .is_some_and(|covey_board| {
                covey_board
                    .covey_board_group
                    .iter()
                    .map(|covey_group| {
                        (&covey_group.covey_group_name, &covey_group.covey_group_path)
                    })
                    .eq(covey_list.iter().map(|covey_group| {
                        (&covey_group.covey_group_name, &covey_group.covey_group_path)
                    }))
            });
    let mut covey_groups = Vec::new();
    if !covey_match_flag {
        for covey_group in covey_list {
            covey_groups.push(CoveyGroup {
                covey_group_id: MintageContract::mintage_id_create(&covey_session.mintage_entrance)
                    .map_err(|_| CoveyReason::CoveyReasonUnavailability)?,
                covey_group_name: covey_group.covey_group_name,
                covey_group_path: covey_group.covey_group_path,
            });
        }
    }
    Ok(session::covey_board_update(
        covey_session,
        covey_tab,
        covey_pending_setting,
        (!covey_match_flag).then_some(covey_groups),
        covey_stamp_flag.then(|| {
            covey_stamp
                .map(|(covey_path, covey_seal)| (covey_path.clone(), covey_seal))
                .collect()
        }),
    ))
}
