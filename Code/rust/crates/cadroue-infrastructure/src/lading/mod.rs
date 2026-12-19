pub mod contract;

use alloc::{string::String, sync::Arc, vec::Vec};

use cadroue_domain::lading::contract::{LadingContract as _, LadingFolderPort};

use crate::lading::contract::{LadingContract, LadingWorldPort};

pub struct LadingEntrance {
    lading_entrance_world: Arc<dyn LadingWorldPort>,
}

impl LadingContract for LadingEntrance {
    fn lading_entrance_create(lading_world: Arc<dyn LadingWorldPort>) -> Self {
        LadingEntrance {
            lading_entrance_world: lading_world,
        }
    }
}

impl LadingFolderPort for LadingEntrance {
    fn lading_folder_read(&self, lading_path_list: &[String]) -> Vec<String> {
        let lading_valid_list: Vec<String> = lading_path_list
            .iter()
            .filter(|lading_path| {
                cadroue_domain::lading::LadingEntrance::lading_path_check(lading_path).is_ok()
            })
            .cloned()
            .collect();
        if lading_valid_list.is_empty() {
            return Vec::new();
        }
        self.lading_entrance_world
            .lading_folder_read(&lading_valid_list)
    }
}
