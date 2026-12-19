mod audio;
pub mod contract;
mod conversion;
mod session;

use alloc::string::String;

use cadroue_application::vault::VaultEntrance;
use cadroue_application::vault::contract::VaultContract;

use crate::itinerary::contract::{
    ItineraryAudioPlan, ItineraryAudioRetention, ItineraryAudioStage, ItineraryContract,
    ItineraryRefusal, ItinerarySection, ItinerarySnapshot, ItineraryStageKind,
};

pub struct ItinerarySession {
    itinerary_vault: VaultEntrance,
    itinerary_state: session::ItineraryState,
}

pub struct ItineraryEntrance;

fn itinerary_records_propagate(
    itinerary_retention: &ItineraryAudioRetention,
    itinerary_active_path: Option<&str>,
    itinerary_vault: &VaultEntrance,
    itinerary_file_paths: &[String],
) -> Result<(), String> {
    if !audio::itinerary_retention_check(itinerary_retention) {
        return Ok(());
    }
    for itinerary_path in itinerary_file_paths {
        if itinerary_active_path == Some(itinerary_path.as_str()) {
            continue;
        }
        let itinerary_item = VaultContract::vault_audio_read(itinerary_vault, itinerary_path)
            .map_err(conversion::itinerary_failure_format)?;
        let (mut itinerary_plan, itinerary_saved_retention) = match itinerary_item {
            Some(itinerary_entry) => (
                conversion::itinerary_plan_read(itinerary_entry.vault_audio_plan),
                itinerary_entry.vault_audio_retention,
            ),
            None => (audio::itinerary_plan_create(), None),
        };
        audio::itinerary_retention_apply(&mut itinerary_plan, itinerary_retention);
        let itinerary_entry =
            conversion::itinerary_entry_build(&itinerary_plan, itinerary_saved_retention);
        VaultContract::vault_audio_write(itinerary_vault, itinerary_path, &itinerary_entry)
            .map_err(conversion::itinerary_failure_format)?;
    }
    Ok(())
}

fn itinerary_edit_commit(
    itinerary_session: &mut ItinerarySession,
    itinerary_identity: [u8; 16],
    itinerary_file_paths: &[String],
    itinerary_mutation: impl FnOnce(&mut ItineraryAudioPlan, &mut ItineraryAudioRetention) -> bool,
) -> Result<bool, ItineraryRefusal> {
    let (itinerary_tab, mut itinerary_retention) =
        session::itinerary_edit_read(&mut itinerary_session.itinerary_state, itinerary_identity)?;
    let mut itinerary_plan = itinerary_tab.itinerary_audio_plan.clone();
    if !itinerary_mutation(&mut itinerary_plan, &mut itinerary_retention) {
        return Ok(false);
    }
    let itinerary_active_path = itinerary_tab.itinerary_audio_path.as_deref();
    if let Some(itinerary_path) = itinerary_active_path {
        let itinerary_entry = conversion::itinerary_entry_build(&itinerary_plan, None);
        VaultContract::vault_audio_write(
            &itinerary_session.itinerary_vault,
            itinerary_path,
            &itinerary_entry,
        )
        .map_err(|_| ItineraryRefusal::ItineraryRefusalIncompatibility)?;
    }
    let itinerary_result = itinerary_records_propagate(
        &itinerary_retention,
        itinerary_active_path,
        &itinerary_session.itinerary_vault,
        itinerary_file_paths,
    );
    if itinerary_result.is_err() && itinerary_active_path.is_none() {
        return Err(ItineraryRefusal::ItineraryRefusalIncompatibility);
    }
    itinerary_tab.itinerary_audio_plan = itinerary_plan;
    session::itinerary_retention_save(
        &mut itinerary_session.itinerary_state,
        itinerary_identity,
        itinerary_retention,
    );
    itinerary_result
        .map(|()| true)
        .map_err(|_| ItineraryRefusal::ItineraryRefusalPropagation)
}

macro_rules! itinerary_edit_run {
    ($(
        $itinerary_method:ident($itinerary_param:ident : $itinerary_type:ty) = $itinerary_fn:path;
    )+) => {$(
        fn $itinerary_method(
            &self,
            itinerary_session: &mut ItinerarySession,
            itinerary_file_paths: &[String],
            itinerary_identity: [u8; 16],
            $itinerary_param: $itinerary_type,
        ) -> Result<bool, ItineraryRefusal> {
            itinerary_edit_commit(
                itinerary_session,
                itinerary_identity,
                itinerary_file_paths,
                |itinerary_plan, itinerary_retention| {
                    $itinerary_fn(itinerary_plan, itinerary_retention, $itinerary_param)
                },
            )
        }
    )+};
}

impl ItineraryContract for ItineraryEntrance {
    fn itinerary_create(&self, itinerary_vault: VaultEntrance) -> ItinerarySession {
        ItinerarySession {
            itinerary_vault,
            itinerary_state: session::itinerary_state_create(),
        }
    }

    fn itinerary_draft_attach(
        &self,
        itinerary_session: &mut ItinerarySession,
        itinerary_identity: [u8; 16],
    ) -> Result<(), ItineraryRefusal> {
        session::itinerary_draft_attach(&mut itinerary_session.itinerary_state, itinerary_identity)
    }

    fn itinerary_draft_release(
        &self,
        itinerary_session: &mut ItinerarySession,
        itinerary_identity: [u8; 16],
    ) {
        session::itinerary_draft_release(
            &mut itinerary_session.itinerary_state,
            itinerary_identity,
        );
    }

    fn itinerary_source_sync(
        &self,
        itinerary_session: &mut ItinerarySession,
        itinerary_identity: [u8; 16],
        itinerary_path: Option<String>,
        itinerary_access_flag: bool,
        itinerary_samplerate: Option<u32>,
    ) -> Result<(), String> {
        let Some(itinerary_path) = itinerary_path else {
            session::itinerary_source_clear(
                &mut itinerary_session.itinerary_state,
                itinerary_identity,
            );
            return Ok(());
        };
        let itinerary_loaded_plan =
            VaultContract::vault_audio_read(&itinerary_session.itinerary_vault, &itinerary_path)
                .map_err(conversion::itinerary_failure_format)?
                .map(|itinerary_entry| {
                    conversion::itinerary_plan_read(itinerary_entry.vault_audio_plan)
                });
        session::itinerary_source_apply(
            &mut itinerary_session.itinerary_state,
            itinerary_identity,
            itinerary_path,
            itinerary_access_flag,
            itinerary_samplerate,
            itinerary_loaded_plan,
        );
        Ok(())
    }

    fn itinerary_snapshot_read(
        &self,
        itinerary_session: &ItinerarySession,
        itinerary_identity: [u8; 16],
    ) -> Option<ItinerarySnapshot> {
        session::itinerary_tab_read(&itinerary_session.itinerary_state, itinerary_identity)
            .map(session::itinerary_snapshot_build)
    }

    fn itinerary_audio_read(
        &self,
        itinerary_session: &ItinerarySession,
        itinerary_identity: [u8; 16],
    ) -> Option<ItineraryAudioPlan> {
        session::itinerary_tab_read(&itinerary_session.itinerary_state, itinerary_identity)
            .map(|itinerary_tab| itinerary_tab.itinerary_audio_plan.clone())
    }

    itinerary_edit_run! {
        itinerary_omission_set(itinerary_activity: bool) = session::itinerary_omission_apply;
        itinerary_stage_update(itinerary_stage: ItineraryAudioStage) =
            audio::itinerary_stage_update;
        itinerary_order_set(itinerary_order: &[ItineraryStageKind]) =
            audio::itinerary_order_apply;
    }

    fn itinerary_section_persist(
        &self,
        itinerary_session: &mut ItinerarySession,
        itinerary_file_paths: &[String],
        itinerary_identity: [u8; 16],
        itinerary_section: ItinerarySection,
        itinerary_flag: bool,
    ) -> Result<bool, ItineraryRefusal> {
        let (itinerary_tab, mut itinerary_retention) = session::itinerary_edit_read(
            &mut itinerary_session.itinerary_state,
            itinerary_identity,
        )?;
        let itinerary_alteration = audio::itinerary_section_persist(
            &mut itinerary_retention,
            &itinerary_tab.itinerary_audio_plan,
            itinerary_section,
            itinerary_flag,
        )?;
        if itinerary_alteration {
            itinerary_records_propagate(
                &itinerary_retention,
                itinerary_tab.itinerary_audio_path.as_deref(),
                &itinerary_session.itinerary_vault,
                itinerary_file_paths,
            )
            .map_err(|_| ItineraryRefusal::ItineraryRefusalIncompatibility)?;
            session::itinerary_retention_write(
                &mut itinerary_session.itinerary_state,
                itinerary_identity,
                itinerary_retention,
            );
        }
        Ok(itinerary_alteration)
    }

    fn itinerary_retention_read(
        &self,
        itinerary_session: &ItinerarySession,
        itinerary_identity: [u8; 16],
    ) -> ItineraryAudioRetention {
        session::itinerary_retention_read(&itinerary_session.itinerary_state, itinerary_identity)
    }

    fn itinerary_retention_write(
        &self,
        itinerary_session: &mut ItinerarySession,
        itinerary_identity: [u8; 16],
        itinerary_retention: ItineraryAudioRetention,
    ) {
        session::itinerary_retention_write(
            &mut itinerary_session.itinerary_state,
            itinerary_identity,
            itinerary_retention,
        );
    }
}
