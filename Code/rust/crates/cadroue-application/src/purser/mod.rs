pub mod contract;

use alloc::{sync::Arc, vec::Vec};

use cadroue_domain::supply::DomainSupply;

use self::contract::{PurserContract, PurserRelayEntry, PurserRelayStatus};

#[derive(Clone)]
pub struct PurserEntrance {
    purser_entrance_supply: Arc<DomainSupply>,
}

impl PurserEntrance {
    pub(crate) fn purser_entrance_create(domain_supply: Arc<DomainSupply>) -> Self {
        PurserEntrance {
            purser_entrance_supply: domain_supply,
        }
    }
}

impl PurserContract for PurserEntrance {
    fn purser_relay_check(&self, purser_entries: &[PurserRelayEntry]) -> Vec<PurserRelayStatus> {
        purser_entries
            .iter()
            .map(|purser_entry| {
                let purser_liveness = self
                    .purser_entrance_supply
                    .sentinel_probe_port
                    .sentinel_pid_check(purser_entry.purser_relay_pid);
                let purser_existence = self
                    .purser_entrance_supply
                    .depot_storage_port
                    .depot_file_exist(&purser_entry.purser_relay_output);
                PurserRelayStatus {
                    purser_status_absence: !purser_liveness,
                    purser_status_existence: purser_existence,
                }
            })
            .collect()
    }
}
