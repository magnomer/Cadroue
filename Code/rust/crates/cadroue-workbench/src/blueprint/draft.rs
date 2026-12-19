use alloc::string::String;

use crate::blueprint::contract::{
    BlueprintCaseInput, BlueprintContent, BlueprintReading, BlueprintReason, BlueprintVerdict,
};
use crate::blueprint::registry::BlueprintRegistry;
use crate::formulary::contract::{
    FormularyContent, FormularyEntry, FormularyOrigin, FormularyRefusal,
};
use crate::roundsman::contract::{RoundsmanCaseOrder, RoundsmanCaseStream};

pub(super) struct BlueprintDraft {
    pub(super) blueprint_draft_tab: [u8; 16],
    pub(super) blueprint_draft_identifier: u64,
    blueprint_draft_name: String,
    pub(super) blueprint_draft_selection: FormularyEntry,
    blueprint_draft_origin: FormularyOrigin,
    blueprint_draft_source: FormularyEntry,
    pub(super) blueprint_draft_revision: u64,
    blueprint_draft_baseline: BlueprintContent,
    pub(super) blueprint_draft_current: BlueprintContent,
}

fn blueprint_content_build(formulary_entry: &FormularyEntry) -> BlueprintContent {
    let formulary_encoding = &formulary_entry
        .formulary_entry_content
        .formulary_entry_encoding;
    let mut blueprint_content = BlueprintContent {
        blueprint_content_container: formulary_encoding.formulary_encoding_container.clone(),
        blueprint_content_extension: formulary_encoding.formulary_encoding_extension.clone(),
        blueprint_content_pattern: formulary_encoding.formulary_encoding_pattern.clone(),
        blueprint_content_location: formulary_encoding.formulary_encoding_location.clone(),
        blueprint_content_folder: blueprint_folder_read(
            &formulary_entry.formulary_entry_content,
            &formulary_encoding.formulary_encoding_location,
        ),
        blueprint_content_collision: formulary_encoding.formulary_encoding_collision.clone(),
        blueprint_content_suffix: blueprint_suffix_read(
            &formulary_entry.formulary_entry_content,
            &formulary_encoding.formulary_encoding_collision,
        ),
        ..BlueprintContent::default()
    };
    super::stream::blueprint_stream_read(formulary_encoding, &mut blueprint_content);
    blueprint_content
}

fn blueprint_draft_create(
    blueprint_tab: [u8; 16],
    formulary_entry: FormularyEntry,
    formulary_source: FormularyEntry,
) -> BlueprintDraft {
    let blueprint_content = blueprint_content_build(&formulary_entry);
    BlueprintDraft {
        blueprint_draft_tab: blueprint_tab,
        blueprint_draft_identifier: formulary_entry.formulary_entry_identifier,
        blueprint_draft_name: formulary_entry.formulary_entry_name.clone(),
        blueprint_draft_origin: formulary_entry.formulary_entry_origin,
        blueprint_draft_source: formulary_source,
        blueprint_draft_selection: formulary_entry,
        blueprint_draft_revision: 0,
        blueprint_draft_baseline: blueprint_content.clone(),
        blueprint_draft_current: blueprint_content,
    }
}

pub(super) fn blueprint_reading_build(blueprint_draft: &BlueprintDraft) -> BlueprintReading {
    let blueprint_content = &blueprint_draft.blueprint_draft_current;
    let (blueprint_container_list, blueprint_extension_list, blueprint_format_issue) =
        super::blueprint_format_read(blueprint_content);
    let (blueprint_video_list, blueprint_audio_list) =
        super::blueprint_rate_read(blueprint_content);
    BlueprintReading {
        blueprint_video_list,
        blueprint_audio_list,
        blueprint_container_list,
        blueprint_extension_list,
        blueprint_format_issue,
        blueprint_reading_tab: blueprint_draft.blueprint_draft_tab,
        blueprint_reading_identifier: blueprint_draft.blueprint_draft_identifier,
        blueprint_reading_name: blueprint_draft.blueprint_draft_name.clone(),
        blueprint_reading_origin: blueprint_draft.blueprint_draft_origin,
        blueprint_reading_revision: blueprint_draft.blueprint_draft_revision,
        blueprint_reading_content: blueprint_draft.blueprint_draft_current.clone(),
    }
}

fn blueprint_content_validate(blueprint_content: &BlueprintContent) -> Result<(), BlueprintReason> {
    blueprint_output_validate(blueprint_content)?;
    if blueprint_content
        .blueprint_content_container
        .trim()
        .is_empty()
    {
        return Err(BlueprintReason::BlueprintReasonContainer);
    }
    if super::blueprint_format_read(blueprint_content).2 {
        return Err(BlueprintReason::BlueprintReasonExtension);
    }
    let blueprint_video = &blueprint_content.blueprint_content_video;
    let blueprint_audio = &blueprint_content.blueprint_content_audio;
    if !matches!(
        (
            blueprint_video.blueprint_video_width,
            blueprint_video.blueprint_video_height
        ),
        (None, None) | (Some(1..=2_147_483_647), Some(1..=2_147_483_647))
    ) {
        return Err(BlueprintReason::BlueprintReasonSize);
    }
    if blueprint_audio.blueprint_audio_sample == Some(0) {
        return Err(BlueprintReason::BlueprintReasonSample);
    }
    Ok(())
}

fn blueprint_source_check(
    blueprint_draft: &BlueprintDraft,
    formulary_selection: &FormularyEntry,
    formulary_source: &FormularyEntry,
) -> Result<(), BlueprintReason> {
    if formulary_selection.formulary_entry_identifier != blueprint_draft.blueprint_draft_identifier
    {
        return Err(BlueprintReason::BlueprintReasonSelection);
    }
    for (blueprint_source, formulary_entry) in [
        (&blueprint_draft.blueprint_draft_source, formulary_source),
        (
            &blueprint_draft.blueprint_draft_selection,
            formulary_selection,
        ),
    ] {
        if blueprint_source.formulary_entry_origin != formulary_entry.formulary_entry_origin
            || blueprint_source.formulary_entry_content != formulary_entry.formulary_entry_content
        {
            return Err(BlueprintReason::BlueprintReasonStaleness);
        }
    }
    Ok(())
}

pub(super) fn blueprint_apply_prepare(
    blueprint_draft: &BlueprintDraft,
    formulary_selection: &FormularyEntry,
    formulary_source: &FormularyEntry,
) -> Result<FormularyEntry, BlueprintReason> {
    blueprint_source_check(blueprint_draft, formulary_selection, formulary_source)?;
    if formulary_source.formulary_entry_origin != FormularyOrigin::FormularyOriginUser {
        return Err(BlueprintReason::BlueprintReasonFixity);
    }
    let blueprint_content = &blueprint_draft.blueprint_draft_current;
    blueprint_content_validate(blueprint_content)?;
    let mut blueprint_entry = formulary_selection.clone();
    blueprint_entry.formulary_entry_name = formulary_source.formulary_entry_name.clone();
    blueprint_entry.formulary_entry_label = formulary_source.formulary_entry_label.clone();
    blueprint_output_apply(blueprint_content, &mut blueprint_entry);
    if blueprint_content_build(&blueprint_entry) != *blueprint_content {
        return Err(BlueprintReason::BlueprintReasonUnavailability);
    }
    Ok(blueprint_entry)
}

pub(super) fn blueprint_selection_record(
    blueprint_registry: &mut BlueprintRegistry,
    blueprint_key: [u8; 16],
    blueprint_entry: FormularyEntry,
) -> Result<(), BlueprintReason> {
    let blueprint_draft = blueprint_registry
        .blueprint_editor_write(blueprint_key)
        .ok_or(BlueprintReason::BlueprintReasonUnavailability)?;
    blueprint_draft.blueprint_draft_name = blueprint_entry.formulary_entry_name.clone();
    blueprint_draft.blueprint_draft_selection = blueprint_entry;
    Ok(())
}

fn blueprint_encoder_read(
    blueprint_draft: &BlueprintDraft,
    blueprint_stream: RoundsmanCaseStream,
) -> Option<String> {
    let blueprint_content = &blueprint_draft.blueprint_draft_current;
    let blueprint_encoder = match blueprint_stream {
        RoundsmanCaseStream::RoundsmanCasePicture => {
            &blueprint_content
                .blueprint_content_video
                .blueprint_video_encoder
        }
        RoundsmanCaseStream::RoundsmanCaseSound => {
            &blueprint_content
                .blueprint_content_audio
                .blueprint_audio_encoder
        }
    };
    let blueprint_value = blueprint_encoder.trim();
    (!blueprint_value.is_empty()).then(|| String::from(blueprint_value))
}

pub(super) fn blueprint_order_build(
    blueprint_draft: &BlueprintDraft,
    blueprint_case: BlueprintCaseInput<'_>,
) -> RoundsmanCaseOrder {
    let blueprint_stream = blueprint_case.blueprint_case_stream;
    let blueprint_folder = blueprint_case.blueprint_case_folder.map_or("", str::trim);
    RoundsmanCaseOrder {
        roundsman_order_folder: String::from(blueprint_folder),
        roundsman_order_revision: blueprint_draft.blueprint_draft_revision,
        roundsman_order_stream: blueprint_stream,
        roundsman_order_encoder: blueprint_encoder_read(blueprint_draft, blueprint_stream),
    }
}

pub(super) fn blueprint_draft_attach(
    blueprint_registry: &mut BlueprintRegistry,
    blueprint_tab: [u8; 16],
    formulary_entry: FormularyEntry,
    formulary_source: FormularyEntry,
) -> Result<([u8; 16], BlueprintReading), BlueprintReason> {
    let blueprint_key = blueprint_registry.blueprint_key_create()?;
    let blueprint_draft = blueprint_draft_create(blueprint_tab, formulary_entry, formulary_source);
    let blueprint_reading = blueprint_reading_build(&blueprint_draft);
    blueprint_registry.blueprint_scope_attach(blueprint_key, blueprint_tab, blueprint_draft);
    Ok((blueprint_key, blueprint_reading))
}

pub(super) fn blueprint_revision_prepare(
    blueprint_draft: &BlueprintDraft,
) -> Result<u64, BlueprintReason> {
    blueprint_draft
        .blueprint_draft_revision
        .checked_add(1)
        .ok_or(BlueprintReason::BlueprintReasonUnavailability)
}

pub(super) fn blueprint_close_finish(blueprint_draft: Option<&BlueprintDraft>) -> BlueprintVerdict {
    match blueprint_draft {
        Some(blueprint_draft) => BlueprintVerdict::VerdictAcceptance(BlueprintReading {
            blueprint_reading_content: blueprint_draft.blueprint_draft_baseline.clone(),
            ..blueprint_reading_build(blueprint_draft)
        }),
        None => BlueprintVerdict::VerdictRejection(BlueprintReason::BlueprintReasonUnavailability),
    }
}

pub(super) fn blueprint_reason_convert(formulary_refusal: FormularyRefusal) -> BlueprintReason {
    match formulary_refusal {
        FormularyRefusal::FormularyRefusalAbsence => BlueprintReason::BlueprintReasonAbsence,
        FormularyRefusal::FormularyRefusalEmptiness => BlueprintReason::BlueprintReasonEmptiness,
        FormularyRefusal::FormularyRefusalBlockage => BlueprintReason::BlueprintReasonCatalogue,
        FormularyRefusal::FormularyRefusalName | FormularyRefusal::FormularyRefusalCollision => {
            BlueprintReason::BlueprintReasonFixity
        }
        FormularyRefusal::FormularyRefusalPort(_)
        | FormularyRefusal::FormularyRefusalMalformation => BlueprintReason::BlueprintReasonStorage,
    }
}

pub(super) fn blueprint_folder_read(
    formulary_content: &FormularyContent,
    blueprint_location: &str,
) -> String {
    let formulary_folder = &formulary_content.formulary_entry_folder;
    match blueprint_location {
        "Subfolder" => formulary_folder.formulary_folder_subfolder.clone(),
        "Sibling" => formulary_folder.formulary_folder_sibling.clone(),
        "Custom location" | "Custom folder" => formulary_folder.formulary_folder_custom.clone(),
        _ => String::new(),
    }
}

pub(super) fn blueprint_suffix_read(
    formulary_content: &FormularyContent,
    blueprint_collision: &str,
) -> Option<String> {
    let formulary_suffix = match blueprint_collision {
        "Rename output" => &formulary_content.formulary_output_suffix,
        "Rename existing" => &formulary_content.formulary_source_suffix,
        _ => return None,
    };
    (!formulary_suffix.is_empty()).then(|| formulary_suffix.clone())
}

fn blueprint_output_validate(blueprint_content: &BlueprintContent) -> Result<(), BlueprintReason> {
    match blueprint_content.blueprint_content_location.as_str() {
        "Same as source" | "Source folder" => Ok(()),
        "Subfolder" | "Sibling" | "Custom location" | "Custom folder"
            if !blueprint_content.blueprint_content_folder.trim().is_empty() =>
        {
            Ok(())
        }
        _ => Err(BlueprintReason::BlueprintReasonLocation),
    }
}

fn blueprint_output_apply(
    blueprint_content: &BlueprintContent,
    blueprint_entry: &mut FormularyEntry,
) {
    let formulary_encoding = &mut blueprint_entry
        .formulary_entry_content
        .formulary_entry_encoding;
    formulary_encoding
        .formulary_encoding_container
        .clone_from(&blueprint_content.blueprint_content_container);
    formulary_encoding
        .formulary_encoding_pattern
        .clone_from(&blueprint_content.blueprint_content_pattern);
    formulary_encoding
        .formulary_encoding_extension
        .clone_from(&blueprint_content.blueprint_content_extension);
    formulary_encoding
        .formulary_encoding_location
        .clone_from(&blueprint_content.blueprint_content_location);
    formulary_encoding
        .formulary_encoding_folder
        .clone_from(&blueprint_content.blueprint_content_folder);
    formulary_encoding
        .formulary_encoding_collision
        .clone_from(&blueprint_content.blueprint_content_collision);
    formulary_encoding.formulary_encoding_suffix = blueprint_content
        .blueprint_content_suffix
        .clone()
        .unwrap_or_default();
    super::stream::blueprint_stream_apply(blueprint_content, formulary_encoding);
    let formulary_content = &mut blueprint_entry.formulary_entry_content;
    let formulary_folder = &mut formulary_content.formulary_entry_folder;
    match blueprint_content.blueprint_content_location.as_str() {
        "Subfolder" => formulary_folder
            .formulary_folder_subfolder
            .clone_from(&blueprint_content.blueprint_content_folder),
        "Sibling" => formulary_folder
            .formulary_folder_sibling
            .clone_from(&blueprint_content.blueprint_content_folder),
        "Custom location" | "Custom folder" => formulary_folder
            .formulary_folder_custom
            .clone_from(&blueprint_content.blueprint_content_folder),
        _ => {}
    }
    match blueprint_content.blueprint_content_collision.as_str() {
        "Rename output" => formulary_content.formulary_output_suffix.clone_from(
            &formulary_content
                .formulary_entry_encoding
                .formulary_encoding_suffix,
        ),
        "Rename existing" => formulary_content.formulary_source_suffix.clone_from(
            &formulary_content
                .formulary_entry_encoding
                .formulary_encoding_suffix,
        ),
        _ => {}
    }
}
