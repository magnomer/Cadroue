pub mod contract;
mod conversion;

use alloc::{sync::Arc, vec::Vec};

use cadroue_domain::preference::contract::PreferenceContract as _;
use cadroue_domain::preference::contract::{
    PreferenceActivationReading, PreferenceCleanupRefusal, PreferenceReadingNotice,
    PreferenceRefusal, PreferenceSnapshot, PreferenceStartupReading, PreferenceStorePort,
    PreferenceVersion, PreferenceWorkspaceSummary, PremisesOutcome, PremisesVerb,
};

use crate::preference::contract::{PreferenceContract, PreferenceData, PreferenceWorldPort};

pub struct PreferenceEntrance {
    preference_entrance_world: Arc<dyn PreferenceWorldPort>,
}

impl PreferenceContract for PreferenceEntrance {
    fn preference_entrance_create(preference_world: Arc<dyn PreferenceWorldPort>) -> Self {
        PreferenceEntrance {
            preference_entrance_world: preference_world,
        }
    }

    fn preference_default_read() -> PreferenceData {
        let preference_snapshot =
            cadroue_domain::preference::PreferenceEntrance::preference_default_read();
        conversion::preference_data_convert(&preference_snapshot)
    }
}

impl PreferenceStorePort for PreferenceEntrance {
    fn preference_store_read(
        &self,
    ) -> Result<(PreferenceVersion, Vec<PreferenceReadingNotice>), PreferenceRefusal> {
        self.preference_entrance_world
            .preference_store_read()
            .map(|(preference_state, preference_notes)| {
                (
                    conversion::preference_state_convert(preference_state),
                    preference_notes
                        .into_iter()
                        .map(conversion::preference_notice_convert)
                        .collect(),
                )
            })
            .map_err(conversion::preference_refusal_convert)
    }

    fn preference_store_save(
        &self,
        preference_revision: u64,
        preference_snapshot: &PreferenceSnapshot,
    ) -> Result<PreferenceVersion, PreferenceRefusal> {
        let preference_data = conversion::preference_data_convert(preference_snapshot);
        self.preference_entrance_world
            .preference_store_save(preference_revision, &preference_data)
            .map(conversion::preference_state_convert)
            .map_err(conversion::preference_refusal_convert)
    }

    fn preference_workspace_move(
        &self,
        preference_revision: u64,
        preference_snapshot: &PreferenceSnapshot,
    ) -> Result<PreferenceActivationReading, PreferenceRefusal> {
        let preference_data = conversion::preference_data_convert(preference_snapshot);
        self.preference_entrance_world
            .preference_workspace_move(preference_revision, &preference_data)
            .map(conversion::preference_activation_convert)
            .map_err(conversion::preference_refusal_convert)
    }

    fn preference_workspace_read(
        &self,
    ) -> Result<PreferenceWorkspaceSummary, PreferenceCleanupRefusal> {
        self.preference_entrance_world
            .preference_workspace_read()
            .map(conversion::preference_summary_convert)
            .map_err(conversion::preference_cleanup_convert)
    }

    fn preference_cleanup_run(
        &self,
        premises_verb: PremisesVerb,
    ) -> Result<PremisesOutcome, PreferenceCleanupRefusal> {
        self.preference_entrance_world
            .preference_cleanup_run(conversion::premises_action_convert(premises_verb))
            .map(conversion::premises_summary_convert)
            .map_err(conversion::preference_cleanup_convert)
    }

    fn preference_startup_run(&self) -> Result<PreferenceStartupReading, PreferenceRefusal> {
        self.preference_entrance_world
            .preference_startup_run()
            .map(conversion::preference_startup_convert)
            .map_err(conversion::preference_refusal_convert)
    }
}
