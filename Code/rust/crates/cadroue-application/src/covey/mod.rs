pub mod contract;

use alloc::{string::String, vec::Vec};

use cadroue_domain::covey::CoveyEntrance as CoveyDomain;
use cadroue_domain::covey::contract::{self as domain, CoveyContract as _};

use self::contract::{CoveyContract, CoveyGroup, CoveyItem, CoveyMatchMode, CoveyNaming};

#[derive(Clone)]
pub struct CoveyEntrance;

impl CoveyEntrance {
    pub(crate) fn covey_entrance_create() -> Self {
        Self
    }
}

impl CoveyContract for CoveyEntrance {
    fn covey_groups_resolve(
        &self,
        covey_items: &[CoveyItem],
        covey_criterion: CoveyMatchMode,
        covey_naming: CoveyNaming,
    ) -> Vec<CoveyGroup> {
        CoveyDomain::covey_groups_resolve(
            &covey_item_convert(covey_items),
            match covey_criterion {
                CoveyMatchMode::CoveyStrictMode => domain::CoveyMatchMode::CoveyStrictMode,
                CoveyMatchMode::CoveyLooseMode => domain::CoveyMatchMode::CoveyLooseMode,
            },
            match covey_naming {
                CoveyNaming::CoveyFirstNaming => domain::CoveyNaming::CoveyFirstNaming,
                CoveyNaming::CoveyNamingBase => domain::CoveyNaming::CoveyNamingBase,
            },
        )
        .into_iter()
        .map(|covey_group| CoveyGroup {
            covey_group_name: covey_group.covey_group_name,
            covey_group_path: covey_group.covey_group_path,
        })
        .collect()
    }

    fn covey_paths_sort(&self, covey_items: &[CoveyItem]) -> Vec<String> {
        CoveyDomain::covey_paths_sort(&covey_item_convert(covey_items))
    }
}

fn covey_item_convert(covey_items: &[CoveyItem]) -> Vec<domain::CoveyItem> {
    covey_items
        .iter()
        .map(|covey_item| domain::CoveyItem {
            covey_item_path: covey_item.covey_item_path.clone(),
            covey_item_stem: covey_item.covey_item_stem.clone(),
        })
        .collect()
}
