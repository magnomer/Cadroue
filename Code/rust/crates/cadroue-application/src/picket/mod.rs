pub mod contract;

use alloc::sync::Arc;

use cadroue_domain::supply::DomainSupply;

use self::contract::{PicketAction, PicketContract, PicketHold};

#[derive(Clone)]
pub struct PicketEntrance {
    picket_entrance_supply: Arc<DomainSupply>,
}

impl PicketEntrance {
    pub(crate) fn picket_entrance_create(domain_supply: Arc<DomainSupply>) -> Self {
        PicketEntrance {
            picket_entrance_supply: domain_supply,
        }
    }
}

impl PicketContract for PicketEntrance {
    fn picket_start(
        &self,
        picket_interval: u64,
        picket_action: PicketAction,
    ) -> Option<PicketHold> {
        self.picket_entrance_supply
            .picket_port
            .picket_start(picket_interval, picket_action)
    }

    fn picket_revision_read(&self) -> u64 {
        self.picket_entrance_supply
            .picket_port
            .picket_revision_read()
    }
}
