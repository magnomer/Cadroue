pub mod contract;

use alloc::{string::String, sync::Arc, vec::Vec};

use cadroue_domain::supply::DomainSupply;

use self::contract::LadingContract;

#[derive(Clone)]
pub struct LadingEntrance {
    lading_entrance_supply: Arc<DomainSupply>,
}

impl LadingEntrance {
    pub(crate) fn lading_entrance_create(domain_supply: Arc<DomainSupply>) -> Self {
        LadingEntrance {
            lading_entrance_supply: domain_supply,
        }
    }
}

impl LadingContract for LadingEntrance {
    fn lading_folder_read(&self, lading_path_list: &[String]) -> Vec<String> {
        self.lading_entrance_supply
            .lading_folder_port
            .lading_folder_read(lading_path_list)
    }
}
