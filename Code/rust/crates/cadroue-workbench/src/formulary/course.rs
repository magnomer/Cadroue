use alloc::{format, vec, vec::Vec};

use crate::formulary::contract::{
    FormularyAbility, FormularyEncoding, FormularyEntry, FormularyGroup, FormularyMode,
    FormularyOrigin, FormularyPreset, FormularyReading, FormularyReason, FormularyRefusal,
    FormularySummary, FormularyTarget, FormularyVerdict,
};

use super::session::{
    self, FormularyState, FormularyTabState, formulary_admission_read, formulary_default_read,
    formulary_entry_find, formulary_scope_check,
};

pub(super) fn formulary_catalogue_apply(
    formulary_session: &mut FormularyState,
    mut formulary_defaults: Vec<FormularyEntry>,
    formulary_result: Result<Vec<FormularyEntry>, FormularyRefusal>,
) -> Result<(), FormularyRefusal> {
    if formulary_session.formulary_readiness {
        return Ok(());
    }
    let (mut formulary_entries, formulary_blockage) = match formulary_result {
        Ok(formulary_entries) => (formulary_entries, false),
        Err(
            FormularyRefusal::FormularyRefusalBlockage
            | FormularyRefusal::FormularyRefusalMalformation,
        ) => (Vec::new(), true),
        Err(formulary_refusal) => return Err(formulary_refusal),
    };
    let mut formulary_candidate = session::formulary_state_create();
    formulary_candidate.formulary_serial = formulary_session.formulary_serial;
    session::formulary_catalogue_prepare(
        &mut formulary_candidate,
        &mut formulary_defaults,
        FormularyOrigin::FormularyNativeOrigin,
    )?;
    session::formulary_catalogue_prepare(
        &mut formulary_candidate,
        &mut formulary_entries,
        FormularyOrigin::FormularyOriginUser,
    )?;
    formulary_candidate.formulary_defaults = formulary_defaults;
    formulary_candidate.formulary_baseline = formulary_entries.clone();
    formulary_candidate.formulary_entries = formulary_entries;
    formulary_candidate.formulary_blockage = formulary_blockage;
    formulary_candidate.formulary_readiness = true;
    formulary_tab_open(
        &mut formulary_candidate,
        [0; 16],
        None,
        FormularyMode::FormularyGeneralMode,
    )?;
    *formulary_session = formulary_candidate;
    Ok(())
}

pub(super) fn formulary_tab_open(
    formulary_session: &mut FormularyState,
    formulary_identity: [u8; 16],
    formulary_default: Option<&str>,
    formulary_mode: FormularyMode,
) -> Result<(), FormularyRefusal> {
    if !formulary_session.formulary_readiness {
        return Err(FormularyRefusal::FormularyRefusalAbsence);
    }
    let formulary_default_id = formulary_default_read(formulary_session, formulary_default)?;
    formulary_session
        .formulary_tabs
        .entry(formulary_identity)
        .or_insert(FormularyTabState {
            formulary_tab_selection: formulary_default_id,
            formulary_tab_draft: None,
            formulary_tab_mode: formulary_mode,
        });
    if formulary_identity != [0; 16]
        && !formulary_session
            .formulary_admission
            .contains(&formulary_identity)
    {
        formulary_session
            .formulary_admission
            .push(formulary_identity);
    }
    Ok(())
}

pub(super) fn formulary_reading_build(
    formulary_session: &FormularyState,
    formulary_identity: [u8; 16],
) -> Result<FormularyReading, FormularyRefusal> {
    let formulary_tab = formulary_session
        .formulary_tabs
        .get(&formulary_identity)
        .ok_or(FormularyRefusal::FormularyRefusalAbsence)?;
    let formulary_selection = formulary_entry_find(
        formulary_session,
        FormularyTarget::FormularyTargetIdentifier(formulary_tab.formulary_tab_selection),
    )
    .or_else(|| session::formulary_entries_read(formulary_session).next())
    .ok_or(FormularyRefusal::FormularyRefusalAbsence)?;
    let formulary_entry = formulary_tab
        .formulary_tab_draft
        .as_ref()
        .unwrap_or(formulary_selection);
    Ok(FormularyReading {
        formulary_reading_groups: formulary_groups_build(formulary_session, formulary_tab),
        formulary_reading_identifier: formulary_selection.formulary_entry_identifier,
        formulary_reading_selection: formulary_entry.formulary_entry_name.clone(),
        formulary_reading_summary: formulary_summary_build(
            &formulary_entry
                .formulary_entry_content
                .formulary_entry_encoding,
        ),
        formulary_reading_blockage: formulary_session.formulary_blockage,
    })
}

fn formulary_summary_build(formulary_encoding: &FormularyEncoding) -> FormularySummary {
    let formulary_video = &formulary_encoding
        .formulary_encoding_video
        .formulary_video_stream;
    let formulary_audio = &formulary_encoding
        .formulary_encoding_audio
        .formulary_audio_stream;
    let formulary_audio_stream = match formulary_audio.formulary_stream_selection.as_str() {
        "Include first audio track" => "Include the first track",
        "Include all audio tracks" => "Include all tracks",
        formulary_selection => formulary_selection,
    };
    let formulary_extension = formulary_encoding.formulary_encoding_extension.trim();
    let formulary_pattern = &formulary_encoding.formulary_encoding_pattern;
    FormularySummary {
        formulary_summary_container: formulary_encoding.formulary_encoding_container.clone(),
        formulary_summary_output: if formulary_extension.is_empty() {
            formulary_pattern.clone()
        } else {
            format!("{formulary_pattern}.{formulary_extension}")
        },
        formulary_summary_video: format!(
            "{} ({})",
            formulary_video.formulary_stream_mode, formulary_video.formulary_stream_selection
        ),
        formulary_summary_audio: format!(
            "{} ({formulary_audio_stream})",
            formulary_audio.formulary_stream_mode
        ),
    }
}

pub(super) fn formulary_entry_resolve(
    formulary_session: &FormularyState,
    formulary_tab: [u8; 16],
    formulary_identity: Option<u64>,
) -> Result<FormularyEntry, FormularyRefusal> {
    let formulary_tab_state = formulary_session
        .formulary_tabs
        .get(&formulary_tab)
        .ok_or(FormularyRefusal::FormularyRefusalAbsence)?;
    if formulary_identity.is_none()
        && let Some(formulary_draft) = &formulary_tab_state.formulary_tab_draft
    {
        return Ok(formulary_draft.clone());
    }
    let formulary_target_id =
        formulary_identity.unwrap_or(formulary_tab_state.formulary_tab_selection);
    formulary_entry_find(
        formulary_session,
        FormularyTarget::FormularyTargetIdentifier(formulary_target_id),
    )
    .cloned()
    .ok_or(FormularyRefusal::FormularyRefusalAbsence)
}

pub(super) fn formulary_source_resolve(
    formulary_session: &FormularyState,
    formulary_tab: [u8; 16],
    formulary_identity: Option<u64>,
) -> Result<FormularyEntry, FormularyRefusal> {
    formulary_admission_read(formulary_session, formulary_tab)?;
    formulary_entry_resolve(formulary_session, formulary_tab, formulary_identity)
}

pub(super) fn formulary_selection_resolve(
    formulary_session: &FormularyState,
    formulary_tab: [u8; 16],
) -> Result<FormularyEntry, FormularyRefusal> {
    formulary_scope_check(formulary_session, formulary_tab)?;
    formulary_entry_resolve(formulary_session, formulary_tab, None)
}

pub(super) fn formulary_draft_apply(
    formulary_session: &mut FormularyState,
    formulary_tab: [u8; 16],
    formulary_draft: Option<FormularyEntry>,
) -> Result<FormularyReading, FormularyRefusal> {
    formulary_admission_read(formulary_session, formulary_tab)?;
    let formulary_draft = if let Some(formulary_entry) = formulary_draft {
        let formulary_id = formulary_entry.formulary_entry_identifier;
        if formulary_selection_check(formulary_session, formulary_tab, formulary_id)?.is_some() {
            return Err(FormularyRefusal::FormularyRefusalAbsence);
        }
        let formulary_source =
            formulary_entry_resolve(formulary_session, formulary_tab, Some(formulary_id))?;
        (formulary_entry != formulary_source).then_some(formulary_entry)
    } else {
        None
    };
    let formulary_tab_state = formulary_session
        .formulary_tabs
        .get_mut(&formulary_tab)
        .ok_or(FormularyRefusal::FormularyRefusalAbsence)?;
    formulary_tab_state.formulary_tab_draft = formulary_draft;
    formulary_reading_build(formulary_session, formulary_tab)
}

pub(super) fn formulary_select_apply(
    formulary_session: &mut FormularyState,
    formulary_identity: [u8; 16],
    formulary_target: FormularyTarget<'_>,
) -> Result<FormularyVerdict, FormularyRefusal> {
    let Some(formulary_entry) = formulary_entry_find(formulary_session, formulary_target) else {
        return Ok(FormularyVerdict::FormularyRejection(
            FormularyReason::FormularyReasonAbsence,
        ));
    };
    let formulary_selected_id = formulary_entry.formulary_entry_identifier;
    let formulary_tab = formulary_session
        .formulary_tabs
        .get_mut(&formulary_identity)
        .ok_or(FormularyRefusal::FormularyRefusalAbsence)?;
    if formulary_tab.formulary_tab_selection != formulary_selected_id {
        formulary_tab.formulary_tab_selection = formulary_selected_id;
        formulary_tab.formulary_tab_draft = None;
    }
    Ok(FormularyVerdict::FormularyAcceptance(
        formulary_reading_build(formulary_session, formulary_identity)?,
    ))
}

pub(super) fn formulary_selection_check(
    formulary_session: &FormularyState,
    formulary_identity: [u8; 16],
    formulary_target: u64,
) -> Result<Option<FormularyVerdict>, FormularyRefusal> {
    let formulary_tab = formulary_session
        .formulary_tabs
        .get(&formulary_identity)
        .ok_or(FormularyRefusal::FormularyRefusalAbsence)?;
    if formulary_tab.formulary_tab_selection != formulary_target {
        return Ok(Some(FormularyVerdict::FormularyRejection(
            FormularyReason::FormularyReasonSelection,
        )));
    }
    Ok(None)
}

fn formulary_groups_build(
    formulary_session: &FormularyState,
    formulary_tab: &FormularyTabState,
) -> Vec<FormularyGroup> {
    let mut formulary_group_list: Vec<FormularyGroup> = Vec::new();
    for formulary_entry in &formulary_session.formulary_defaults {
        let formulary_preset = formulary_preset_build(
            formulary_entry,
            formulary_tab,
            formulary_session.formulary_blockage,
        );
        let formulary_group_key = formulary_entry.formulary_entry_group.as_deref();
        if let Some(formulary_group) = formulary_group_list.iter_mut().find(|formulary_group| {
            formulary_group.formulary_group_name.as_deref() == formulary_group_key
        }) {
            formulary_group
                .formulary_group_presets
                .push(formulary_preset);
        } else {
            formulary_group_list.push(FormularyGroup {
                formulary_group_name: formulary_entry.formulary_entry_group.clone(),
                formulary_group_origin: FormularyOrigin::FormularyNativeOrigin,
                formulary_group_presets: vec![formulary_preset],
            });
        }
    }
    formulary_group_list.push(FormularyGroup {
        formulary_group_name: None,
        formulary_group_origin: FormularyOrigin::FormularyOriginUser,
        formulary_group_presets: formulary_session
            .formulary_entries
            .iter()
            .map(|formulary_entry| {
                formulary_preset_build(
                    formulary_entry,
                    formulary_tab,
                    formulary_session.formulary_blockage,
                )
            })
            .collect(),
    });
    formulary_group_list
}

fn formulary_support_check(
    formulary_mode: FormularyMode,
    formulary_encoding: &FormularyEncoding,
) -> bool {
    match formulary_mode {
        FormularyMode::FormularyEditMode => !formulary_encoding
            .formulary_encoding_video
            .formulary_video_stream
            .formulary_stream_mode
            .eq_ignore_ascii_case("Copy"),
        FormularyMode::FormularyAudioMode => {
            let formulary_audio = &formulary_encoding
                .formulary_encoding_audio
                .formulary_audio_stream;
            !formulary_audio
                .formulary_stream_mode
                .eq_ignore_ascii_case("Copy")
                && !formulary_audio
                    .formulary_stream_mode
                    .eq_ignore_ascii_case("Exclude")
                && !formulary_audio
                    .formulary_stream_selection
                    .eq_ignore_ascii_case("Exclude")
        }
        FormularyMode::FormularyGeneralMode => true,
    }
}

fn formulary_preset_build(
    formulary_entry: &FormularyEntry,
    formulary_tab: &FormularyTabState,
    formulary_blockage: bool,
) -> FormularyPreset {
    let formulary_selection =
        formulary_tab.formulary_tab_selection == formulary_entry.formulary_entry_identifier;
    let formulary_modification = formulary_selection && formulary_tab.formulary_tab_draft.is_some();
    let formulary_hindrance = formulary_entry.formulary_entry_origin
        == FormularyOrigin::FormularyNativeOrigin
        || formulary_blockage;
    let mut formulary_abilities = if !formulary_hindrance {
        vec![
            FormularyAbility::FormularyAbilityDeletion,
            FormularyAbility::FormularyAbilityNaming,
            FormularyAbility::FormularyAbilityPlacement,
        ]
    } else {
        Vec::new()
    };
    if formulary_modification {
        if !formulary_hindrance {
            formulary_abilities.push(FormularyAbility::FormularyAbilityAcceptance);
        }
        formulary_abilities.push(FormularyAbility::FormularyAbilityReversion);
    }
    let formulary_summary_source = formulary_tab
        .formulary_tab_draft
        .as_ref()
        .filter(|_| formulary_selection)
        .unwrap_or(formulary_entry);
    let formulary_preset_support = formulary_support_check(
        formulary_tab.formulary_tab_mode,
        &formulary_summary_source
            .formulary_entry_content
            .formulary_entry_encoding,
    );
    FormularyPreset {
        formulary_preset_identifier: formulary_entry.formulary_entry_identifier,
        formulary_preset_name: formulary_summary_source.formulary_entry_name.clone(),
        formulary_preset_label: formulary_summary_source.formulary_entry_label.clone(),
        formulary_preset_origin: formulary_entry.formulary_entry_origin,
        formulary_preset_modification: formulary_modification,
        formulary_preset_support,
        formulary_preset_abilities: formulary_abilities,
        formulary_preset_hindrance: formulary_hindrance,
    }
}
