use alloc::{collections::BTreeMap, string::String, vec::Vec};

use cadroue_application::marshal::contract::MarshalToken;

use super::contract::{WatchmanPersistence, WatchmanReply, WatchmanSetting, WatchmanSource};
use super::setting;

#[derive(Default)]
pub(super) struct WatchmanState {
    pub(super) watchman_tabs: BTreeMap<[u8; 16], WatchmanTab>,
    pub(super) watchman_barriers: Vec<MarshalToken>,
    pub(super) watchman_serial: u64,
}

#[derive(Default)]
pub(super) struct WatchmanTab {
    pub(super) watchman_source: Option<WatchmanSource>,
    pub(super) watchman_settings: Vec<WatchmanSetting>,
    pub(super) watchman_persistence: bool,
    pub(super) watchman_restriction: bool,
    pub(super) watchman_activity: Option<WatchmanActivity>,
}

pub(super) struct WatchmanActivity {
    pub(super) watchman_serial: u64,
    pub(super) watchman_token: MarshalToken,
    pub(super) watchman_fraction: f64,
}

pub(super) fn watchman_entry_open(
    watchman_tabs: &mut BTreeMap<[u8; 16], WatchmanTab>,
    watchman_tab: [u8; 16],
) -> &mut WatchmanTab {
    watchman_tabs
        .entry(watchman_tab)
        .or_insert_with(|| WatchmanTab {
            watchman_settings: setting::watchman_defaults_create(),
            ..WatchmanTab::default()
        })
}

pub(super) fn watchman_setting_apply(
    watchman_entry: &mut WatchmanTab,
    watchman_settings: Vec<WatchmanSetting>,
) {
    for mut watchman_setting in watchman_settings {
        setting::watchman_setting_normalize(&mut watchman_setting);
        watchman_setting_replace(watchman_entry, watchman_setting);
    }
}

pub(super) fn watchman_setting_find(
    watchman_entry: &mut WatchmanTab,
    watchman_kind: i32,
) -> Option<&mut WatchmanSetting> {
    if watchman_entry.watchman_activity.is_some() || watchman_entry.watchman_restriction {
        return None;
    }
    watchman_entry
        .watchman_settings
        .iter_mut()
        .find(|watchman_setting| watchman_setting.watchman_setting_kind == watchman_kind)
}

pub(super) fn watchman_work_stop(
    watchman_entry: &mut WatchmanTab,
    watchman_barriers: &mut Vec<MarshalToken>,
) -> Option<MarshalToken> {
    let watchman_activity = watchman_entry.watchman_activity.take()?;
    watchman_barriers.push(watchman_activity.watchman_token);
    Some(watchman_activity.watchman_token)
}

pub(super) fn watchman_setting_read(
    watchman_entry: &WatchmanTab,
    watchman_kind: Option<i32>,
) -> Option<&WatchmanSetting> {
    watchman_entry
        .watchman_settings
        .iter()
        .find(|watchman_setting| Some(watchman_setting.watchman_setting_kind) == watchman_kind)
}

fn watchman_setting_replace(watchman_entry: &mut WatchmanTab, watchman_setting: WatchmanSetting) {
    if let Some(watchman_current) =
        watchman_entry
            .watchman_settings
            .iter_mut()
            .find(|watchman_current| {
                watchman_current.watchman_setting_kind == watchman_setting.watchman_setting_kind
            })
    {
        *watchman_current = watchman_setting;
    }
}

pub(super) struct WatchmanSourcePlan {
    pub(super) watchman_token: Option<MarshalToken>,
    pub(super) watchman_absence: bool,
    pub(super) watchman_path: Option<String>,
    pub(super) watchman_opening: Option<u64>,
}

pub(super) fn watchman_source_update(
    watchman_entry: &mut WatchmanTab,
    watchman_source: Option<WatchmanSource>,
    watchman_restriction: bool,
    watchman_barriers: &mut Vec<MarshalToken>,
) -> Result<WatchmanSourcePlan, bool> {
    let watchman_difference = watchman_entry.watchman_restriction != watchman_restriction;
    watchman_entry.watchman_restriction = watchman_restriction;
    if watchman_entry.watchman_source == watchman_source {
        return Err(watchman_difference);
    }
    let watchman_token = watchman_work_stop(watchman_entry, watchman_barriers);
    watchman_entry.watchman_source = watchman_source;
    let watchman_absence = !watchman_entry.watchman_persistence;
    let watchman_path = watchman_absence
        .then(|| {
            watchman_entry
                .watchman_source
                .as_ref()
                .map(|watchman_source| watchman_source.watchman_source_path.clone())
        })
        .flatten();
    let watchman_opening = watchman_entry
        .watchman_source
        .as_ref()
        .filter(|_| !watchman_absence && !watchman_entry.watchman_restriction)
        .map(|watchman_source| watchman_source.watchman_source_opening);
    Ok(WatchmanSourcePlan {
        watchman_token,
        watchman_absence,
        watchman_path,
        watchman_opening,
    })
}

pub(super) fn watchman_start_check(
    watchman_state: &WatchmanState,
    watchman_tab: [u8; 16],
) -> Option<(&WatchmanSource, &[WatchmanSetting])> {
    let watchman_entry = watchman_state.watchman_tabs.get(&watchman_tab)?;
    if watchman_entry.watchman_restriction || watchman_entry.watchman_activity.is_some() {
        return None;
    }
    Some((
        watchman_entry.watchman_source.as_ref()?,
        &watchman_entry.watchman_settings,
    ))
}

pub(super) fn watchman_activity_start(
    watchman_state: &mut WatchmanState,
    (watchman_tab, watchman_serial): ([u8; 16], u64),
    watchman_token: MarshalToken,
) {
    if let Some(watchman_entry) = watchman_state.watchman_tabs.get_mut(&watchman_tab) {
        watchman_entry.watchman_activity = Some(WatchmanActivity {
            watchman_serial,
            watchman_token,
            watchman_fraction: 0.0,
        });
    }
}

pub(super) fn watchman_activity_check(
    watchman_state: &WatchmanState,
    watchman_tab: [u8; 16],
) -> bool {
    watchman_state
        .watchman_tabs
        .get(&watchman_tab)
        .is_some_and(|watchman_entry| watchman_entry.watchman_activity.is_some())
}

pub(super) fn watchman_work_cancel(
    watchman_state: &mut WatchmanState,
    watchman_tab: [u8; 16],
) -> (Option<MarshalToken>, WatchmanReply) {
    match watchman_state.watchman_tabs.get_mut(&watchman_tab) {
        Some(watchman_entry) if watchman_entry.watchman_activity.is_some() => (
            watchman_work_stop(watchman_entry, &mut watchman_state.watchman_barriers),
            WatchmanReply::WatchmanAcceptance,
        ),
        _ => (None, WatchmanReply::WatchmanRejection),
    }
}

pub(super) fn watchman_persist_update(
    watchman_entry: &mut WatchmanTab,
    watchman_value: bool,
) -> Option<bool> {
    if watchman_entry.watchman_activity.is_some() || watchman_entry.watchman_restriction {
        return None;
    }
    let watchman_initiation = watchman_value && !watchman_entry.watchman_persistence;
    watchman_entry.watchman_persistence = watchman_value;
    Some(watchman_initiation)
}

pub(super) fn watchman_persistence_read(
    watchman_state: &WatchmanState,
    watchman_tab: [u8; 16],
) -> WatchmanPersistence {
    match watchman_state.watchman_tabs.get(&watchman_tab) {
        Some(watchman_entry) => WatchmanPersistence {
            watchman_persistence_items: watchman_entry.watchman_settings.clone(),
            watchman_persistence_flag: watchman_entry.watchman_persistence,
        },
        None => WatchmanPersistence {
            watchman_persistence_items: setting::watchman_defaults_create(),
            watchman_persistence_flag: false,
        },
    }
}

pub(super) fn watchman_persistence_write(
    watchman_state: &mut WatchmanState,
    watchman_tab: [u8; 16],
    watchman_persistence: WatchmanPersistence,
) {
    let watchman_entry = watchman_entry_open(&mut watchman_state.watchman_tabs, watchman_tab);
    watchman_setting_apply(
        watchman_entry,
        watchman_persistence.watchman_persistence_items,
    );
    watchman_entry.watchman_persistence = watchman_persistence.watchman_persistence_flag;
}

pub(super) fn watchman_tab_remove(
    watchman_state: &mut WatchmanState,
    watchman_tab: [u8; 16],
) -> Option<MarshalToken> {
    let mut watchman_entry = watchman_state.watchman_tabs.remove(&watchman_tab)?;
    watchman_work_stop(&mut watchman_entry, &mut watchman_state.watchman_barriers)
}

pub(super) fn watchman_tabs_clear(
    watchman_state: &mut WatchmanState,
) -> (Vec<MarshalToken>, Vec<MarshalToken>) {
    let mut watchman_tokens = Vec::new();
    for (_, mut watchman_entry) in core::mem::take(&mut watchman_state.watchman_tabs) {
        if let Some(watchman_token) =
            watchman_work_stop(&mut watchman_entry, &mut watchman_state.watchman_barriers)
        {
            watchman_tokens.push(watchman_token);
        }
    }
    (
        watchman_tokens,
        core::mem::take(&mut watchman_state.watchman_barriers),
    )
}
