use alloc::{collections::BTreeMap, string::String};

use super::capability::regimen_capability_check;
use super::contract::{
    CropboxPlan, CropboxRetention, CropboxSource, RegimenBalance, RegimenCapability, RegimenColor,
    RegimenColorRetention, RegimenRefusal, RegimenRetention, RegimenSection, RegimenSnapshot,
    RegimenVerdict,
};
use super::conversion::RegimenLoadedEntry;
use super::course::{
    regimen_guard_check, regimen_parity_create, regimen_refusal_create, regimen_revision_create,
};

#[derive(Default)]
pub(super) struct RegimenState {
    regimen_tabs: BTreeMap<[u8; 16], RegimenTab>,
    pub(super) regimen_capability: RegimenCapability,
}

#[derive(Clone, Default)]
pub(super) struct RegimenTab {
    pub(super) regimen_path: Option<String>,
    pub(super) regimen_duration: Option<u128>,
    pub(super) regimen_source: CropboxSource,
    pub(super) regimen_access_guard: bool,
    pub(super) regimen_omission: bool,
    pub(super) regimen_plan: CropboxPlan,
    pub(super) regimen_balance: RegimenBalance,
    pub(super) regimen_color: RegimenColor,
    pub(super) regimen_capability: RegimenCapability,
    pub(super) regimen_retention: CropboxRetention,
    pub(super) regimen_balance_retention: Option<RegimenBalance>,
    pub(super) regimen_color_retention: RegimenColorRetention,
}

pub(super) fn regimen_tab_prepare<'session>(
    regimen_session: &'session mut RegimenState,
    regimen_tab: [u8; 16],
) -> &'session mut RegimenTab {
    let regimen_capability = regimen_session.regimen_capability;
    regimen_session
        .regimen_tabs
        .entry(regimen_tab)
        .or_insert_with(|| RegimenTab {
            regimen_capability,
            ..RegimenTab::default()
        })
}

pub(super) fn regimen_tab_read(
    regimen_session: &RegimenState,
    regimen_tab: [u8; 16],
) -> Option<&RegimenTab> {
    regimen_session.regimen_tabs.get(&regimen_tab)
}

pub(super) fn regimen_tab_remove(regimen_session: &mut RegimenState, regimen_tab: [u8; 16]) {
    regimen_session.regimen_tabs.remove(&regimen_tab);
}

pub(super) fn regimen_capability_sync(
    regimen_session: &mut RegimenState,
    regimen_capability: RegimenCapability,
) {
    regimen_session.regimen_capability = regimen_capability;
    for regimen_state in regimen_session.regimen_tabs.values_mut() {
        regimen_state.regimen_capability = regimen_capability;
    }
}

pub(super) fn regimen_source_set(
    regimen_tab: &mut RegimenTab,
    regimen_path: Option<String>,
    regimen_duration: Option<u128>,
    regimen_source: CropboxSource,
    regimen_access_flag: bool,
    regimen_entry: RegimenLoadedEntry,
) {
    let (
        regimen_loaded_plan,
        regimen_loaded_omission,
        regimen_loaded_balance,
        regimen_loaded_color,
    ) = regimen_entry;
    regimen_tab.regimen_path = regimen_path;
    regimen_tab.regimen_duration = regimen_duration;
    regimen_tab.regimen_source = regimen_source;
    regimen_tab.regimen_access_guard = regimen_access_flag;
    if !regimen_tab.regimen_retention.cropbox_crop_retention {
        regimen_tab.regimen_plan = regimen_loaded_plan.unwrap_or_default();
    }
    if !regimen_tab.regimen_retention.cropbox_skip_retention {
        regimen_tab.regimen_omission = regimen_loaded_omission.unwrap_or(false);
    }
    regimen_tab.regimen_balance = regimen_tab
        .regimen_balance_retention
        .or(regimen_loaded_balance)
        .unwrap_or_default();
    let mut regimen_color = regimen_loaded_color.unwrap_or_default();
    regimen_color_apply(&mut regimen_color, &regimen_tab.regimen_color_retention);
    regimen_tab.regimen_color = regimen_color;
}

fn regimen_slot_apply<Item: Clone>(regimen_target: &mut Item, regimen_source: &Option<Item>) {
    if let Some(regimen_value) = regimen_source {
        regimen_target.clone_from(regimen_value);
    }
}

fn regimen_slot_sync<Item: Clone>(regimen_retention: &mut Option<Item>, regimen_current: &Item) {
    if let Some(regimen_target) = regimen_retention {
        regimen_target.clone_from(regimen_current);
    }
}

pub(super) fn regimen_color_apply(
    regimen_color: &mut RegimenColor,
    regimen_retention: &RegimenColorRetention,
) {
    regimen_slot_apply(
        &mut regimen_color.regimen_color_exposure,
        &regimen_retention.regimen_exposure_retention,
    );
    regimen_slot_apply(
        &mut regimen_color.regimen_color_brightness,
        &regimen_retention.regimen_brightness_retention,
    );
    regimen_slot_apply(
        &mut regimen_color.regimen_color_contrast,
        &regimen_retention.regimen_contrast_retention,
    );
    regimen_slot_apply(
        &mut regimen_color.regimen_color_gamma,
        &regimen_retention.regimen_gamma_retention,
    );
    regimen_slot_apply(
        &mut regimen_color.regimen_color_saturation,
        &regimen_retention.regimen_saturation_retention,
    );
    regimen_slot_apply(
        &mut regimen_color.regimen_color_curve,
        &regimen_retention.regimen_curve_retention,
    );
}

pub(super) fn regimen_snapshot_build(regimen_tab: &RegimenTab) -> RegimenSnapshot {
    RegimenSnapshot {
        regimen_path: regimen_tab.regimen_path.clone(),
        regimen_duration: regimen_tab.regimen_duration,
        regimen_source: regimen_tab.regimen_source,
        regimen_access_guard: regimen_tab.regimen_access_guard,
        regimen_omission: regimen_tab.regimen_omission,
        regimen_plan: regimen_tab.regimen_plan,
        regimen_balance: regimen_tab.regimen_balance,
        regimen_color: regimen_tab.regimen_color.clone(),
        regimen_capability: regimen_tab.regimen_capability,
        regimen_retention: regimen_tab.regimen_retention,
        regimen_balance_retention: regimen_tab.regimen_balance_retention,
        regimen_color_retention: regimen_tab.regimen_color_retention.clone(),
    }
}

pub(super) fn regimen_section_persist(
    regimen_tab: &mut RegimenTab,
    regimen_section: RegimenSection,
    regimen_flag: bool,
) -> RegimenVerdict {
    if let Some(regimen_verdict) = regimen_guard_check(regimen_tab) {
        return regimen_verdict;
    }
    if regimen_flag && !regimen_capability_check(regimen_tab, regimen_section) {
        return regimen_refusal_create(RegimenRefusal::RegimenRefusalCapability);
    }
    let regimen_color = &regimen_tab.regimen_color;
    let regimen_retention = &mut regimen_tab.regimen_color_retention;
    let regimen_alteration = match regimen_section {
        RegimenSection::RegimenSectionCrop => regimen_value_update(
            &mut regimen_tab.regimen_retention.cropbox_crop_retention,
            regimen_flag,
        ),
        RegimenSection::RegimenSectionSkip => regimen_value_update(
            &mut regimen_tab.regimen_retention.cropbox_skip_retention,
            regimen_flag,
        ),
        RegimenSection::RegimenSectionBalance => regimen_value_update(
            &mut regimen_tab.regimen_balance_retention,
            regimen_flag.then_some(regimen_tab.regimen_balance),
        ),
        RegimenSection::RegimenSectionExposure => regimen_value_update(
            &mut regimen_retention.regimen_exposure_retention,
            regimen_flag.then_some(regimen_color.regimen_color_exposure),
        ),
        RegimenSection::RegimenSectionBrightness => regimen_value_update(
            &mut regimen_retention.regimen_brightness_retention,
            regimen_flag.then_some(regimen_color.regimen_color_brightness),
        ),
        RegimenSection::RegimenSectionContrast => regimen_value_update(
            &mut regimen_retention.regimen_contrast_retention,
            regimen_flag.then_some(regimen_color.regimen_color_contrast),
        ),
        RegimenSection::RegimenSectionGamma => regimen_value_update(
            &mut regimen_retention.regimen_gamma_retention,
            regimen_flag.then_some(regimen_color.regimen_color_gamma),
        ),
        RegimenSection::RegimenSectionSaturation => regimen_value_update(
            &mut regimen_retention.regimen_saturation_retention,
            regimen_flag.then_some(regimen_color.regimen_color_saturation),
        ),
        RegimenSection::RegimenSectionCurve => regimen_value_update(
            &mut regimen_retention.regimen_curve_retention,
            regimen_flag.then(|| regimen_color.regimen_color_curve.clone()),
        ),
    };
    if regimen_alteration {
        regimen_revision_create(None)
    } else {
        regimen_parity_create()
    }
}

pub(super) fn regimen_retention_sync(
    regimen_tab: &mut RegimenTab,
    regimen_section: RegimenSection,
) {
    match regimen_section {
        RegimenSection::RegimenSectionBalance => {
            if regimen_tab.regimen_balance_retention.is_some() {
                regimen_tab.regimen_balance_retention = Some(regimen_tab.regimen_balance);
            }
        }
        RegimenSection::RegimenSectionExposure
        | RegimenSection::RegimenSectionBrightness
        | RegimenSection::RegimenSectionContrast
        | RegimenSection::RegimenSectionGamma
        | RegimenSection::RegimenSectionSaturation
        | RegimenSection::RegimenSectionCurve => regimen_persistence_sync(regimen_tab),
        RegimenSection::RegimenSectionCrop | RegimenSection::RegimenSectionSkip => {}
    }
}

pub(super) fn regimen_persistence_sync(regimen_tab: &mut RegimenTab) {
    let regimen_retention = &mut regimen_tab.regimen_color_retention;
    let regimen_color = &regimen_tab.regimen_color;
    regimen_slot_sync(
        &mut regimen_retention.regimen_exposure_retention,
        &regimen_color.regimen_color_exposure,
    );
    regimen_slot_sync(
        &mut regimen_retention.regimen_brightness_retention,
        &regimen_color.regimen_color_brightness,
    );
    regimen_slot_sync(
        &mut regimen_retention.regimen_contrast_retention,
        &regimen_color.regimen_color_contrast,
    );
    regimen_slot_sync(
        &mut regimen_retention.regimen_gamma_retention,
        &regimen_color.regimen_color_gamma,
    );
    regimen_slot_sync(
        &mut regimen_retention.regimen_saturation_retention,
        &regimen_color.regimen_color_saturation,
    );
    regimen_slot_sync(
        &mut regimen_retention.regimen_curve_retention,
        &regimen_color.regimen_color_curve,
    );
}

pub(super) fn regimen_persistence_check(regimen_color: &RegimenColorRetention) -> bool {
    regimen_color.regimen_exposure_retention.is_some()
        || regimen_color.regimen_brightness_retention.is_some()
        || regimen_color.regimen_contrast_retention.is_some()
        || regimen_color.regimen_gamma_retention.is_some()
        || regimen_color.regimen_saturation_retention.is_some()
        || regimen_color.regimen_curve_retention.is_some()
}

pub(super) fn regimen_retention_check(regimen_tab: &RegimenTab) -> bool {
    regimen_tab.regimen_retention.cropbox_crop_retention
        || regimen_tab.regimen_retention.cropbox_skip_retention
        || regimen_tab.regimen_balance_retention.is_some()
        || regimen_persistence_check(&regimen_tab.regimen_color_retention)
}

pub(super) fn regimen_value_update<Item: PartialEq>(
    regimen_target: &mut Item,
    regimen_value: Item,
) -> bool {
    if *regimen_target == regimen_value {
        return false;
    }
    *regimen_target = regimen_value;
    true
}

pub(super) fn regimen_retention_read(
    regimen_tab: &RegimenTab,
) -> (Option<RegimenRetention>, Option<RegimenColorRetention>) {
    let regimen_edit = (regimen_tab.regimen_retention.cropbox_crop_retention
        || regimen_tab.regimen_retention.cropbox_skip_retention
        || regimen_tab.regimen_balance_retention.is_some())
    .then(|| {
        let regimen_plan = if regimen_tab.regimen_retention.cropbox_crop_retention {
            regimen_tab.regimen_plan
        } else {
            CropboxPlan::default()
        };
        (
            regimen_plan,
            regimen_tab.regimen_retention,
            regimen_tab.regimen_balance_retention,
        )
    });
    let regimen_color = regimen_persistence_check(&regimen_tab.regimen_color_retention)
        .then(|| regimen_tab.regimen_color_retention.clone());
    (regimen_edit, regimen_color)
}

pub(super) fn regimen_retention_write(
    regimen_tab: &mut RegimenTab,
    regimen_edit: Option<RegimenRetention>,
    regimen_color: Option<RegimenColorRetention>,
) {
    if let Some((regimen_plan, regimen_retention, regimen_balance_retention)) = regimen_edit {
        regimen_tab.regimen_retention = regimen_retention;
        if regimen_retention.cropbox_crop_retention {
            regimen_tab.regimen_plan = regimen_plan;
        }
        regimen_tab.regimen_balance_retention = regimen_balance_retention;
        if let Some(regimen_balance) = regimen_balance_retention {
            regimen_tab.regimen_balance = regimen_balance;
        }
    }
    if let Some(regimen_color_retention) = regimen_color {
        regimen_tab.regimen_color_retention = regimen_color_retention;
        regimen_color_apply(
            &mut regimen_tab.regimen_color,
            &regimen_tab.regimen_color_retention,
        );
    }
}
