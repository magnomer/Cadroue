use cadroue_infrastructure::preference::contract::{PreferenceData, PreferenceReadNotice};

pub(super) fn preference_content_format(preference_data: &PreferenceData) -> String {
    format!(
        concat!(
            "confirmation={}\n",
            "relay_emptying={}\n",
            "verbosity={}\n",
            "workspace_storage={}\n",
            "overlap_allowance={}\n",
            "failure_suspension={}\n",
            "format_level={}\n",
            "frame_level={}\n",
            "wave_level={}\n",
            "auto_activity={}\n",
            "cleanup_activity={}\n",
            "cleanup_days={}\n",
            "media_folder={}\n",
            "list_sharing={}\n",
            "workspace_folder={}\n",
            "layout_mode={}\n",
            "wheel_mode={}\n",
            "drag_mode={}\n",
            "developer_mode={}\n",
            "language={}\n",
            "startup_mode={}\n",
            "startup_tabs={}\n",
            "media_status={}\n",
            "autoplay={}\n",
            "volume_mode={}\n",
            "volume_default={}\n",
            "preview_engine={}\n",
            "timeline_order={}\n",
            "frame_pixels={}\n",
            "frame_delay={}\n",
            "wave_default={}\n",
            "section_palette={}\n",
            "retry_status={}\n",
            "retry_maximum={}\n",
        ),
        preference_data.preference_confirmation,
        preference_data.preference_relay_emptying,
        preference_data.preference_verbosity,
        preference_data.preference_workspace_storage,
        preference_data.preference_overlap_allowance,
        preference_data.preference_failure_suspension,
        preference_data.preference_format_level,
        preference_data.preference_frame_level,
        preference_data.preference_wave_level,
        preference_data.preference_auto_activity,
        preference_data.preference_cleanup_activity,
        preference_data.preference_cleanup_days,
        preference_data.preference_media_folder,
        preference_data.preference_list_sharing,
        preference_data.preference_workspace_folder,
        preference_data.preference_layout_mode,
        preference_data.preference_wheel_mode,
        preference_data.preference_drag_mode,
        preference_data.preference_developer_mode,
        preference_data.preference_language,
        preference_data.preference_startup_mode,
        preference_data.preference_startup_tabs,
        preference_data.preference_media_status,
        preference_data.preference_autoplay,
        preference_data.preference_volume_mode,
        preference_data.preference_volume_default,
        preference_data.preference_preview_engine,
        preference_data.preference_timeline_order,
        preference_data.preference_frame_pixels,
        preference_data.preference_frame_delay,
        preference_data.preference_wave_default,
        preference_data.preference_section_palette,
        preference_data.preference_retry_status,
        preference_data.preference_retry_maximum,
    )
}

pub(super) fn preference_content_parse(
    preference_content: &str,
    mut preference_data: PreferenceData,
    preference_notes: &mut Vec<PreferenceReadNotice>,
) -> PreferenceData {
    for preference_line in preference_content.lines() {
        let Some((preference_key, preference_value)) = preference_line.split_once('=') else {
            continue;
        };
        let preference_field_value = preference_value.trim();
        match preference_key.trim() {
            "confirmation" => preference_field_parse(
                &mut preference_data.preference_confirmation,
                preference_field_value,
            ),
            "relay_emptying" => preference_field_parse(
                &mut preference_data.preference_relay_emptying,
                preference_field_value,
            ),
            "verbosity" => preference_field_parse(
                &mut preference_data.preference_verbosity,
                preference_field_value,
            ),
            "workspace_storage" => preference_field_parse(
                &mut preference_data.preference_workspace_storage,
                preference_field_value,
            ),
            "overlap_allowance" => preference_field_parse(
                &mut preference_data.preference_overlap_allowance,
                preference_field_value,
            ),
            "failure_suspension" => preference_field_parse(
                &mut preference_data.preference_failure_suspension,
                preference_field_value,
            ),
            "format_level" => {
                preference_data.preference_format_level = preference_field_value.to_owned();
            }
            "frame_level" => {
                preference_data.preference_frame_level = preference_field_value.to_owned();
            }
            "wave_level" => {
                preference_data.preference_wave_level = preference_field_value.to_owned();
            }
            "auto_activity" => preference_field_parse(
                &mut preference_data.preference_auto_activity,
                preference_field_value,
            ),
            "cleanup_activity" => preference_field_parse(
                &mut preference_data.preference_cleanup_activity,
                preference_field_value,
            ),
            "cleanup_days" => preference_field_parse(
                &mut preference_data.preference_cleanup_days,
                preference_field_value,
            ),
            "media_folder" => {
                preference_data.preference_media_folder = preference_field_value.to_owned();
            }
            "list_sharing" => preference_field_parse(
                &mut preference_data.preference_list_sharing,
                preference_field_value,
            ),
            "workspace_folder" => {
                preference_data.preference_workspace_folder = preference_field_value.to_owned();
            }
            "layout_mode" => {
                preference_data.preference_layout_mode = preference_field_value.to_owned();
            }
            "wheel_mode" => {
                preference_data.preference_wheel_mode = preference_field_value.to_owned();
            }
            "drag_mode" => preference_field_parse(
                &mut preference_data.preference_drag_mode,
                preference_field_value,
            ),
            "developer_mode" => preference_field_parse(
                &mut preference_data.preference_developer_mode,
                preference_field_value,
            ),
            "language" => {
                preference_data.preference_language = preference_field_value.to_owned();
            }
            "startup_mode" => {
                preference_data.preference_startup_mode = preference_field_value.to_owned();
            }
            "startup_tabs" => {
                preference_data.preference_startup_tabs = preference_field_value.to_owned();
            }
            "media_status" => preference_field_parse(
                &mut preference_data.preference_media_status,
                preference_field_value,
            ),
            "autoplay" => preference_field_parse(
                &mut preference_data.preference_autoplay,
                preference_field_value,
            ),
            "volume_mode" => {
                preference_data.preference_volume_mode = preference_field_value.to_owned();
            }
            "volume_default" => preference_field_parse(
                &mut preference_data.preference_volume_default,
                preference_field_value,
            ),
            "preview_engine" => {
                preference_data.preference_preview_engine = preference_field_value.to_owned();
            }
            "timeline_order" => {
                preference_data.preference_timeline_order = preference_field_value.to_owned();
            }
            "frame_pixels" => preference_field_parse(
                &mut preference_data.preference_frame_pixels,
                preference_field_value,
            ),
            "frame_delay" => preference_field_parse(
                &mut preference_data.preference_frame_delay,
                preference_field_value,
            ),
            "wave_default" => preference_field_parse(
                &mut preference_data.preference_wave_default,
                preference_field_value,
            ),
            "section_palette" => {
                preference_data.preference_section_palette = preference_field_value.to_owned();
            }
            "retry_status" => preference_field_parse(
                &mut preference_data.preference_retry_status,
                preference_field_value,
            ),
            "retry_maximum" => preference_field_parse(
                &mut preference_data.preference_retry_maximum,
                preference_field_value,
            ),
            preference_unknown_key => {
                preference_notes.push(PreferenceReadNotice::PreferenceNoticeAdjustment(format!(
                    "ignored unknown key {preference_unknown_key}"
                )));
            }
        }
    }
    preference_data
}

fn preference_field_parse<Value: std::str::FromStr>(
    preference_target: &mut Value,
    preference_value: &str,
) {
    if let Ok(preference_parsed_value) = preference_value.parse() {
        *preference_target = preference_parsed_value;
    }
}
