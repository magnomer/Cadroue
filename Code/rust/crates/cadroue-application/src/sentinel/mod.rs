pub mod contract;

use alloc::sync::Arc;

use cadroue_domain::supply::DomainSupply;

use self::contract::{SentinelContract, SentinelEvidence, SentinelIdentity};
use cadroue_domain::sentinel::contract as sentinel_domain;

#[derive(Clone)]
pub struct SentinelEntrance {
    sentinel_entrance_supply: Arc<DomainSupply>,
}

impl SentinelEntrance {
    pub(crate) fn sentinel_entrance_create(domain_supply: Arc<DomainSupply>) -> Self {
        SentinelEntrance {
            sentinel_entrance_supply: domain_supply,
        }
    }
}

impl SentinelContract for SentinelEntrance {
    fn sentinel_pid_check(&self, sentinel_pid: i32) -> bool {
        self.sentinel_entrance_supply
            .sentinel_probe_port
            .sentinel_pid_check(sentinel_pid)
    }

    fn sentinel_current_read(&self) -> i32 {
        self.sentinel_entrance_supply
            .sentinel_probe_port
            .sentinel_current_read()
    }

    fn sentinel_instance_read(&self) -> Option<SentinelIdentity> {
        let sentinel_identity = self
            .sentinel_entrance_supply
            .sentinel_probe_port
            .sentinel_instance_read()?;
        Some(SentinelIdentity {
            sentinel_pid: sentinel_identity.sentinel_pid,
            sentinel_creation: sentinel_identity.sentinel_creation,
        })
    }

    fn sentinel_instance_check(&self, sentinel_identity: SentinelIdentity) -> SentinelEvidence {
        let sentinel_instance = sentinel_domain::SentinelIdentity {
            sentinel_pid: sentinel_identity.sentinel_pid,
            sentinel_creation: sentinel_identity.sentinel_creation,
        };
        match self
            .sentinel_entrance_supply
            .sentinel_probe_port
            .sentinel_instance_check(sentinel_instance)
        {
            sentinel_domain::SentinelEvidence::SentinelPresence => {
                SentinelEvidence::SentinelPresence
            }
            sentinel_domain::SentinelEvidence::SentinelAbsence => SentinelEvidence::SentinelAbsence,
            sentinel_domain::SentinelEvidence::SentinelUncertainty => {
                SentinelEvidence::SentinelUncertainty
            }
        }
    }
}
