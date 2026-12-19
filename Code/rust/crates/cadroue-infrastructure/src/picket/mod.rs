pub mod contract;

use alloc::sync::Arc;

use cadroue_domain::picket::contract::{PicketAction, PicketContract as _, PicketHold, PicketPort};

use crate::picket::contract::{PicketContract, PicketWorldPort};

pub struct PicketEntrance {
    picket_entrance_world: Arc<dyn PicketWorldPort>,
}

impl PicketContract for PicketEntrance {
    fn picket_entrance_create(picket_world: Arc<dyn PicketWorldPort>) -> Self {
        PicketEntrance {
            picket_entrance_world: picket_world,
        }
    }
}

impl PicketPort for PicketEntrance {
    fn picket_start(
        &self,
        picket_interval: u64,
        picket_action: PicketAction,
    ) -> Option<PicketHold> {
        if !cadroue_domain::picket::PicketEntrance::picket_interval_check(picket_interval) {
            return None;
        }
        self.picket_entrance_world
            .picket_start(picket_interval, picket_action)
    }

    fn picket_revision_read(&self) -> u64 {
        self.picket_entrance_world.picket_revision_read()
    }
}
