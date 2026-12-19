use alloc::{string::String, vec::Vec};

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

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CoveyGroup {
    pub covey_group_name: String,
    pub covey_group_path: Vec<String>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CoveyItem {
    pub covey_item_path: String,
    pub covey_item_stem: String,
}

pub trait CoveyContract {
    fn covey_groups_resolve(
        &self,
        covey_items: &[CoveyItem],
        covey_criterion: CoveyMatchMode,
        covey_naming: CoveyNaming,
    ) -> Vec<CoveyGroup>;

    fn covey_paths_sort(&self, covey_items: &[CoveyItem]) -> Vec<String>;
}
