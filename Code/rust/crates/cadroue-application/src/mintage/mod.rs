pub mod contract;

use alloc::{string::String, sync::Arc};

use cadroue_domain::supply::DomainSupply;

use self::contract::MintageContract;

#[derive(Clone)]
pub struct MintageEntrance {
    mintage_entrance_supply: Arc<DomainSupply>,
}

impl MintageEntrance {
    pub(crate) fn mintage_entrance_create(domain_supply: Arc<DomainSupply>) -> Self {
        MintageEntrance {
            mintage_entrance_supply: domain_supply,
        }
    }
}

impl MintageContract for MintageEntrance {
    fn mintage_id_create(&self) -> Result<[u8; 16], String> {
        self.mintage_entrance_supply
            .mintage_port
            .mintage_id_create()
    }
}
