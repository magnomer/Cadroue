use alloc::collections::BTreeMap;
use alloc::string::String;

use super::audio;
use super::contract::{
    ItineraryAudioPlan, ItineraryAudioRetention, ItineraryRefusal, ItinerarySnapshot,
};

pub(super) struct ItineraryState {
    itinerary_audio_tabs: BTreeMap<[u8; 16], ItineraryAudioTab>,
    itinerary_retention: BTreeMap<[u8; 16], ItineraryAudioRetention>,
}

pub(super) struct ItineraryAudioTab {
    pub(super) itinerary_audio_plan: ItineraryAudioPlan,
    pub(super) itinerary_audio_adoption: bool,
    pub(super) itinerary_audio_path: Option<String>,
    pub(super) itinerary_audio_guard: bool,
    pub(super) itinerary_audio_samplerate: Option<u32>,
}

fn itinerary_plan_build(
    itinerary_retention: Option<&ItineraryAudioRetention>,
) -> ItineraryAudioPlan {
    let mut itinerary_plan = audio::itinerary_plan_create();
    if let Some(itinerary_retention) = itinerary_retention {
        audio::itinerary_retention_apply(&mut itinerary_plan, itinerary_retention);
    }
    itinerary_plan
}

fn itinerary_tab_create(
    itinerary_retention: Option<&ItineraryAudioRetention>,
) -> ItineraryAudioTab {
    ItineraryAudioTab {
        itinerary_audio_plan: itinerary_plan_build(itinerary_retention),
        itinerary_audio_adoption: false,
        itinerary_audio_path: None,
        itinerary_audio_guard: false,
        itinerary_audio_samplerate: None,
    }
}

pub(super) fn itinerary_state_create() -> ItineraryState {
    ItineraryState {
        itinerary_audio_tabs: BTreeMap::new(),
        itinerary_retention: BTreeMap::new(),
    }
}

pub(super) fn itinerary_draft_attach(
    itinerary_session: &mut ItineraryState,
    itinerary_identity: [u8; 16],
) -> Result<(), ItineraryRefusal> {
    if itinerary_session
        .itinerary_audio_tabs
        .contains_key(&itinerary_identity)
    {
        return Err(ItineraryRefusal::ItineraryRefusalOccupancy);
    }
    let itinerary_retention = itinerary_session
        .itinerary_retention
        .get(&itinerary_identity);
    itinerary_session.itinerary_audio_tabs.insert(
        itinerary_identity,
        itinerary_tab_create(itinerary_retention),
    );
    Ok(())
}

pub(super) fn itinerary_draft_release(
    itinerary_session: &mut ItineraryState,
    itinerary_identity: [u8; 16],
) {
    itinerary_session
        .itinerary_audio_tabs
        .remove(&itinerary_identity);
}

pub(super) fn itinerary_tab_read(
    itinerary_session: &ItineraryState,
    itinerary_identity: [u8; 16],
) -> Option<&ItineraryAudioTab> {
    itinerary_session
        .itinerary_audio_tabs
        .get(&itinerary_identity)
}

fn itinerary_tab_prepare<'session>(
    itinerary_tabs: &'session mut BTreeMap<[u8; 16], ItineraryAudioTab>,
    itinerary_identity: [u8; 16],
    itinerary_retention: Option<&ItineraryAudioRetention>,
) -> &'session mut ItineraryAudioTab {
    itinerary_tabs
        .entry(itinerary_identity)
        .or_insert_with(|| itinerary_tab_create(itinerary_retention))
}

pub(super) fn itinerary_source_apply(
    itinerary_session: &mut ItineraryState,
    itinerary_identity: [u8; 16],
    itinerary_path: String,
    itinerary_access_flag: bool,
    itinerary_samplerate: Option<u32>,
    itinerary_loaded_plan: Option<ItineraryAudioPlan>,
) {
    let itinerary_retention = itinerary_session
        .itinerary_retention
        .get(&itinerary_identity);
    let itinerary_tab = itinerary_tab_prepare(
        &mut itinerary_session.itinerary_audio_tabs,
        itinerary_identity,
        itinerary_retention,
    );
    itinerary_tab.itinerary_audio_path = Some(itinerary_path);
    itinerary_tab.itinerary_audio_guard = itinerary_access_flag;
    itinerary_tab.itinerary_audio_samplerate = itinerary_samplerate;
    let mut itinerary_plan = match itinerary_loaded_plan {
        Some(itinerary_plan) => {
            itinerary_tab.itinerary_audio_adoption = true;
            itinerary_plan
        }
        None if !itinerary_tab.itinerary_audio_adoption => {
            itinerary_tab.itinerary_audio_adoption = true;
            core::mem::take(&mut itinerary_tab.itinerary_audio_plan)
        }
        None => audio::itinerary_plan_create(),
    };
    if let Some(itinerary_retention) = itinerary_retention {
        audio::itinerary_retention_apply(&mut itinerary_plan, itinerary_retention);
    }
    itinerary_tab.itinerary_audio_plan = itinerary_plan;
}

pub(super) fn itinerary_source_clear(
    itinerary_session: &mut ItineraryState,
    itinerary_identity: [u8; 16],
) {
    let itinerary_retention = itinerary_session
        .itinerary_retention
        .get(&itinerary_identity);
    let itinerary_tab = itinerary_tab_prepare(
        &mut itinerary_session.itinerary_audio_tabs,
        itinerary_identity,
        itinerary_retention,
    );
    itinerary_tab.itinerary_audio_path = None;
    itinerary_tab.itinerary_audio_guard = false;
    itinerary_tab.itinerary_audio_samplerate = None;
    itinerary_tab.itinerary_audio_plan = itinerary_plan_build(itinerary_retention);
}

pub(super) fn itinerary_retention_read(
    itinerary_session: &ItineraryState,
    itinerary_identity: [u8; 16],
) -> ItineraryAudioRetention {
    itinerary_session
        .itinerary_retention
        .get(&itinerary_identity)
        .cloned()
        .unwrap_or_default()
}

pub(super) fn itinerary_retention_save(
    itinerary_session: &mut ItineraryState,
    itinerary_identity: [u8; 16],
    itinerary_retention: ItineraryAudioRetention,
) {
    if !audio::itinerary_retention_check(&itinerary_retention) {
        itinerary_session
            .itinerary_retention
            .remove(&itinerary_identity);
        return;
    }
    itinerary_session
        .itinerary_retention
        .insert(itinerary_identity, itinerary_retention);
}

pub(super) fn itinerary_retention_write(
    itinerary_session: &mut ItineraryState,
    itinerary_identity: [u8; 16],
    itinerary_retention: ItineraryAudioRetention,
) {
    if audio::itinerary_retention_check(&itinerary_retention)
        && let Some(itinerary_tab) = itinerary_session
            .itinerary_audio_tabs
            .get_mut(&itinerary_identity)
    {
        audio::itinerary_retention_apply(
            &mut itinerary_tab.itinerary_audio_plan,
            &itinerary_retention,
        );
    }
    itinerary_retention_save(itinerary_session, itinerary_identity, itinerary_retention);
}

pub(super) fn itinerary_snapshot_build(itinerary_tab: &ItineraryAudioTab) -> ItinerarySnapshot {
    ItinerarySnapshot {
        itinerary_audio_plan: itinerary_tab.itinerary_audio_plan.clone(),
        itinerary_audio_adoption: itinerary_tab.itinerary_audio_adoption,
        itinerary_audio_path: itinerary_tab.itinerary_audio_path.clone(),
        itinerary_audio_guard: itinerary_tab.itinerary_audio_guard,
        itinerary_audio_samplerate: itinerary_tab.itinerary_audio_samplerate,
    }
}

pub(super) fn itinerary_edit_read(
    itinerary_session: &mut ItineraryState,
    itinerary_identity: [u8; 16],
) -> Result<(&mut ItineraryAudioTab, ItineraryAudioRetention), ItineraryRefusal> {
    let itinerary_retention = itinerary_retention_read(itinerary_session, itinerary_identity);
    let itinerary_tab = itinerary_session
        .itinerary_audio_tabs
        .get_mut(&itinerary_identity)
        .ok_or(ItineraryRefusal::ItineraryRefusalIdentifier)?;
    if itinerary_tab.itinerary_audio_guard {
        return Err(ItineraryRefusal::ItineraryRefusalDisablement);
    }
    Ok((itinerary_tab, itinerary_retention))
}

pub(super) fn itinerary_omission_apply(
    itinerary_plan: &mut ItineraryAudioPlan,
    itinerary_retention: &mut ItineraryAudioRetention,
    itinerary_activity: bool,
) -> bool {
    if itinerary_plan.itinerary_audio_skip == itinerary_activity {
        return false;
    }
    itinerary_plan.itinerary_audio_skip = itinerary_activity;
    if itinerary_retention.itinerary_retention_skip.is_some() {
        itinerary_retention.itinerary_retention_skip = Some(itinerary_activity);
    }
    true
}
