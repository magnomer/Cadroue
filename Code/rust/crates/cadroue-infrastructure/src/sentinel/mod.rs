pub mod contract;

use alloc::sync::Arc;

use cadroue_domain::sentinel::contract::{
    SentinelContract as _, SentinelEvidence, SentinelIdentity, SentinelProbePort,
};

use crate::sentinel::contract::{SentinelContract, SentinelObservation, SentinelWorldPort};

pub struct SentinelEntrance {
    sentinel_entrance_world: Arc<dyn SentinelWorldPort>,
}

impl SentinelContract for SentinelEntrance {
    fn sentinel_entrance_create(sentinel_world: Arc<dyn SentinelWorldPort>) -> Self {
        SentinelEntrance {
            sentinel_entrance_world: sentinel_world,
        }
    }
}

impl SentinelProbePort for SentinelEntrance {
    fn sentinel_pid_check(&self, sentinel_pid: i32) -> bool {
        if !cadroue_domain::sentinel::SentinelEntrance::sentinel_owner_check(sentinel_pid) {
            return false;
        }
        self.sentinel_entrance_world
            .sentinel_pid_check(sentinel_pid as u32)
    }

    fn sentinel_current_read(&self) -> i32 {
        self.sentinel_entrance_world
            .sentinel_current_read()
            .and_then(|sentinel_pid| i32::try_from(sentinel_pid).ok())
            .unwrap_or(0)
    }

    fn sentinel_instance_read(&self) -> Option<SentinelIdentity> {
        let sentinel_pid = self.sentinel_entrance_world.sentinel_current_read()?;
        let sentinel_owner = i32::try_from(sentinel_pid).ok()?;
        match self
            .sentinel_entrance_world
            .sentinel_observation_read(sentinel_pid)
        {
            SentinelObservation::SentinelPresence(sentinel_creation) => Some(SentinelIdentity {
                sentinel_pid: sentinel_owner,
                sentinel_creation: sentinel_creation.get(),
            }),
            _ => None,
        }
    }

    fn sentinel_instance_check(&self, sentinel_identity: SentinelIdentity) -> SentinelEvidence {
        if !cadroue_domain::sentinel::SentinelEntrance::sentinel_owner_check(
            sentinel_identity.sentinel_pid,
        ) || sentinel_identity.sentinel_creation == 0
        {
            return SentinelEvidence::SentinelUncertainty;
        }
        match self
            .sentinel_entrance_world
            .sentinel_observation_read(sentinel_identity.sentinel_pid as u32)
        {
            SentinelObservation::SentinelUncertainty => SentinelEvidence::SentinelUncertainty,
            SentinelObservation::SentinelPresence(sentinel_creation)
                if sentinel_creation.get() == sentinel_identity.sentinel_creation =>
            {
                SentinelEvidence::SentinelPresence
            }
            SentinelObservation::SentinelPresence(_) | SentinelObservation::SentinelAbsence => {
                SentinelEvidence::SentinelAbsence
            }
        }
    }
}
