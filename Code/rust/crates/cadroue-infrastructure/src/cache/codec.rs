use alloc::{string::String, vec::Vec};

use cadroue_domain::cache::contract::{
    CacheBundle, CacheDefectKind, CacheFailure, CachePeak, CachePlan, CachePlanEntry,
    CachePlanSalvage, CacheSalvageBasis, CacheSalvageForm,
};
use serde::{Deserialize, Serialize, de::DeserializeOwned};

#[derive(Serialize, Deserialize)]
struct CachePlanItem {
    cache_plan_kind: u8,
    cache_plan_repair: bool,
    cache_plan_persistence: bool,
}

#[derive(Serialize, Deserialize)]
struct CachePlanData {
    cache_plan_tag: String,
    cache_plan_revision: u32,
    cache_plan_entry: Vec<CachePlanItem>,
    cache_plan_activity: bool,
    cache_plan_persistence: bool,
    cache_plan_form: u8,
    cache_plan_basis: u8,
}

#[derive(Serialize, Deserialize)]
struct CacheBundleData {
    cache_bundle_tag: String,
    cache_bundle_revision: u32,
    cache_bundle_anchor: Vec<u64>,
    cache_bundle_span: Vec<u32>,
    cache_bundle_grid: u64,
}

#[derive(Serialize, Deserialize)]
struct CachePeakData {
    cache_peak_tag: String,
    cache_peak_revision: u32,
    cache_peak_value: Vec<u8>,
    cache_peak_millisecond: u64,
}

fn cache_json_format<Payload: Serialize>(cache_data: &Payload) -> Result<Vec<u8>, CacheFailure> {
    serde_json::to_vec(cache_data).map_err(|_| CacheFailure::CacheInvalidFailure)
}

fn cache_json_parse<Payload: DeserializeOwned>(
    cache_bytes: &[u8],
) -> Result<Payload, CacheFailure> {
    serde_json::from_slice(cache_bytes).map_err(|_| CacheFailure::CacheCorruptFailure)
}

pub(super) fn cache_plan_format(cache_plan: &CachePlan) -> Result<Vec<u8>, CacheFailure> {
    let cache_data = CachePlanData {
        cache_plan_tag: String::from("Cadroue.Cache.Plan"),
        cache_plan_revision: 1,
        cache_plan_entry: cache_plan
            .cache_plan_entry
            .iter()
            .map(|cache_entry| CachePlanItem {
                cache_plan_kind: cache_defect_format(cache_entry.cache_plan_kind),
                cache_plan_repair: cache_entry.cache_plan_repair,
                cache_plan_persistence: cache_entry.cache_plan_persistence,
            })
            .collect(),
        cache_plan_activity: cache_plan.cache_plan_salvage.cache_plan_activity,
        cache_plan_persistence: cache_plan.cache_plan_salvage.cache_plan_persistence,
        cache_plan_form: match cache_plan.cache_plan_salvage.cache_plan_form {
            CacheSalvageForm::CacheSalvageReunion => 0,
            CacheSalvageForm::CacheSalvageSeparation => 1,
        },
        cache_plan_basis: match cache_plan.cache_plan_salvage.cache_plan_basis {
            CacheSalvageBasis::CacheSalvageSource => 0,
            CacheSalvageBasis::CacheRepairedBasis => 1,
        },
    };
    cache_json_format(&cache_data)
}

pub(super) fn cache_plan_parse(cache_bytes: &[u8]) -> Result<CachePlan, CacheFailure> {
    let cache_data: CachePlanData = cache_json_parse(cache_bytes)?;
    if cache_data.cache_plan_tag != "Cadroue.Cache.Plan" || cache_data.cache_plan_revision != 1 {
        return Err(CacheFailure::CacheCorruptFailure);
    }
    let cache_form = match cache_data.cache_plan_form {
        0 => CacheSalvageForm::CacheSalvageReunion,
        1 => CacheSalvageForm::CacheSalvageSeparation,
        _ => return Err(CacheFailure::CacheCorruptFailure),
    };
    let cache_basis = match cache_data.cache_plan_basis {
        0 => CacheSalvageBasis::CacheSalvageSource,
        1 => CacheSalvageBasis::CacheRepairedBasis,
        _ => return Err(CacheFailure::CacheCorruptFailure),
    };
    let cache_entries = cache_data
        .cache_plan_entry
        .into_iter()
        .map(|cache_entry| {
            Ok(CachePlanEntry {
                cache_plan_kind: cache_defect_parse(cache_entry.cache_plan_kind)?,
                cache_plan_repair: cache_entry.cache_plan_repair,
                cache_plan_persistence: cache_entry.cache_plan_persistence,
            })
        })
        .collect::<Result<Vec<_>, CacheFailure>>()?;
    Ok(CachePlan {
        cache_plan_entry: cache_entries,
        cache_plan_salvage: CachePlanSalvage {
            cache_plan_activity: cache_data.cache_plan_activity,
            cache_plan_persistence: cache_data.cache_plan_persistence,
            cache_plan_form: cache_form,
            cache_plan_basis: cache_basis,
        },
    })
}

pub(super) fn cache_bundle_format(cache_bundle: &CacheBundle) -> Result<Vec<u8>, CacheFailure> {
    let cache_data = CacheBundleData {
        cache_bundle_tag: String::from("Cadroue.Cache.Bundle"),
        cache_bundle_revision: 1,
        cache_bundle_anchor: cache_bundle.cache_bundle_anchor.clone(),
        cache_bundle_span: cache_bundle.cache_bundle_span.clone(),
        cache_bundle_grid: cache_bundle.cache_bundle_grid,
    };
    cache_json_format(&cache_data)
}

pub(super) fn cache_bundle_parse(cache_bytes: &[u8]) -> Result<CacheBundle, CacheFailure> {
    let cache_data: CacheBundleData = cache_json_parse(cache_bytes)?;
    if cache_data.cache_bundle_tag != "Cadroue.Cache.Bundle"
        || cache_data.cache_bundle_revision != 1
    {
        return Err(CacheFailure::CacheCorruptFailure);
    }
    Ok(CacheBundle {
        cache_bundle_anchor: cache_data.cache_bundle_anchor,
        cache_bundle_span: cache_data.cache_bundle_span,
        cache_bundle_grid: cache_data.cache_bundle_grid,
    })
}

pub(super) fn cache_peak_format(cache_peak: &CachePeak) -> Result<Vec<u8>, CacheFailure> {
    let cache_data = CachePeakData {
        cache_peak_tag: String::from("Cadroue.Cache.Peak"),
        cache_peak_revision: 1,
        cache_peak_value: cache_peak.cache_peak_value.clone(),
        cache_peak_millisecond: cache_peak.cache_peak_millisecond,
    };
    cache_json_format(&cache_data)
}

pub(super) fn cache_peak_parse(cache_bytes: &[u8]) -> Result<CachePeak, CacheFailure> {
    let cache_data: CachePeakData = cache_json_parse(cache_bytes)?;
    if cache_data.cache_peak_tag != "Cadroue.Cache.Peak" || cache_data.cache_peak_revision != 1 {
        return Err(CacheFailure::CacheCorruptFailure);
    }
    Ok(CachePeak {
        cache_peak_value: cache_data.cache_peak_value,
        cache_peak_millisecond: cache_data.cache_peak_millisecond,
    })
}

fn cache_defect_format(cache_kind: CacheDefectKind) -> u8 {
    match cache_kind {
        CacheDefectKind::CacheDefectContainer => 0,
        CacheDefectKind::CacheDefectTruncation => 1,
        CacheDefectKind::CacheDefectTransport => 2,
        CacheDefectKind::CacheDefectMetadata => 3,
        CacheDefectKind::CacheDefectIndex => 4,
        CacheDefectKind::CacheDefectFraming => 5,
        CacheDefectKind::CacheDefectConfiguration => 6,
        CacheDefectKind::CacheDefectTiming => 7,
        CacheDefectKind::CacheSecondaryDefect => 8,
        CacheDefectKind::CacheSliceDefect => 9,
        CacheDefectKind::CacheCodedDefect => 10,
    }
}

fn cache_defect_parse(cache_code: u8) -> Result<CacheDefectKind, CacheFailure> {
    match cache_code {
        0 => Ok(CacheDefectKind::CacheDefectContainer),
        1 => Ok(CacheDefectKind::CacheDefectTruncation),
        2 => Ok(CacheDefectKind::CacheDefectTransport),
        3 => Ok(CacheDefectKind::CacheDefectMetadata),
        4 => Ok(CacheDefectKind::CacheDefectIndex),
        5 => Ok(CacheDefectKind::CacheDefectFraming),
        6 => Ok(CacheDefectKind::CacheDefectConfiguration),
        7 => Ok(CacheDefectKind::CacheDefectTiming),
        8 => Ok(CacheDefectKind::CacheSecondaryDefect),
        9 => Ok(CacheDefectKind::CacheSliceDefect),
        10 => Ok(CacheDefectKind::CacheCodedDefect),
        _ => Err(CacheFailure::CacheCorruptFailure),
    }
}
