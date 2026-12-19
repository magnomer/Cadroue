pub mod contract;
mod map;

use alloc::{sync::Arc, vec::Vec};

use cadroue_domain::supply::DomainSupply;

use self::contract::{
    PreferenceActivationReading, PreferenceCleanupRefusal, PreferenceContract,
    PreferenceReadingNotice, PreferenceRefusal, PreferenceSnapshot, PreferenceStartupReading,
    PreferenceVersion, PreferenceWorkspaceSummary, PremisesOutcome, PremisesVerb,
};

#[derive(Clone)]
pub struct PreferenceEntrance {
    preference_entrance_supply: Arc<DomainSupply>,
}

impl PreferenceEntrance {
    pub(crate) fn preference_entrance_create(domain_supply: Arc<DomainSupply>) -> Self {
        PreferenceEntrance {
            preference_entrance_supply: domain_supply,
        }
    }
}

impl PreferenceContract for PreferenceEntrance {
    fn preference_store_read(
        &self,
    ) -> Result<(PreferenceVersion, Vec<PreferenceReadingNotice>), PreferenceRefusal> {
        self.preference_entrance_supply
            .preference_store_port
            .preference_store_read()
            .map(|(preference_version, preference_notices)| {
                let preference_list = preference_notices
                    .into_iter()
                    .map(map::preference_notice_convert)
                    .collect();
                (
                    map::preference_revision_convert(preference_version),
                    preference_list,
                )
            })
            .map_err(map::preference_refusal_convert)
    }

    fn preference_store_save(
        &self,
        preference_revision: u64,
        preference_snapshot: &PreferenceSnapshot,
    ) -> Result<PreferenceVersion, PreferenceRefusal> {
        let domain_snapshot = map::preference_snapshot_build(preference_snapshot);
        self.preference_entrance_supply
            .preference_store_port
            .preference_store_save(preference_revision, &domain_snapshot)
            .map(map::preference_revision_convert)
            .map_err(map::preference_refusal_convert)
    }

    fn preference_workspace_move(
        &self,
        preference_revision: u64,
        preference_snapshot: &PreferenceSnapshot,
    ) -> Result<PreferenceActivationReading, PreferenceRefusal> {
        let domain_snapshot = map::preference_snapshot_build(preference_snapshot);
        self.preference_entrance_supply
            .preference_store_port
            .preference_workspace_move(preference_revision, &domain_snapshot)
            .map(map::preference_activation_convert)
            .map_err(map::preference_refusal_convert)
    }

    fn preference_workspace_read(
        &self,
    ) -> Result<PreferenceWorkspaceSummary, PreferenceCleanupRefusal> {
        self.preference_entrance_supply
            .preference_store_port
            .preference_workspace_read()
            .map(map::preference_summary_convert)
            .map_err(map::preference_cleanup_convert)
    }

    fn preference_cleanup_run(
        &self,
        premises_verb: PremisesVerb,
    ) -> Result<PremisesOutcome, PreferenceCleanupRefusal> {
        self.preference_entrance_supply
            .preference_store_port
            .preference_cleanup_run(map::premises_verb_build(premises_verb))
            .map(map::premises_result_convert)
            .map_err(map::preference_cleanup_convert)
    }

    fn preference_startup_run(&self) -> Result<PreferenceStartupReading, PreferenceRefusal> {
        self.preference_entrance_supply
            .preference_store_port
            .preference_startup_run()
            .map(map::preference_startup_convert)
            .map_err(map::preference_refusal_convert)
    }
}
