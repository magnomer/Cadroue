use cadroue_domain::cache::contract as domain;

use super::contract;

macro_rules! cache_kind_convert {
    (
        $cache_build:ident, $cache_convert:ident,
        $cache_domain:path, $cache_contract:path,
        $($cache_variant:ident),+ $(,)?
    ) => {
        fn $cache_build(cache_value: $cache_domain) -> $cache_contract {
            match cache_value {
                $(<$cache_domain>::$cache_variant => <$cache_contract>::$cache_variant,)+
            }
        }
        fn $cache_convert(cache_value: $cache_contract) -> $cache_domain {
            match cache_value {
                $(<$cache_contract>::$cache_variant => <$cache_domain>::$cache_variant,)+
            }
        }
    };
}

macro_rules! cache_form_convert {
    (
        $cache_vis:vis $cache_build:ident, $cache_convert:ident,
        $cache_domain:path, $cache_contract:path,
        copy: [$($cache_copy:ident),*],
        clone: [$($cache_clone:ident),*]
    ) => {
        $cache_vis fn $cache_build(cache_item: $cache_domain) -> $cache_contract {
            $cache_contract {
                $($cache_copy: cache_item.$cache_copy,)*
                $($cache_clone: cache_item.$cache_clone,)*
            }
        }
        $cache_vis fn $cache_convert(cache_item: &$cache_contract) -> $cache_domain {
            $cache_domain {
                $($cache_copy: cache_item.$cache_copy,)*
                $($cache_clone: cache_item.$cache_clone.clone(),)*
            }
        }
    };
}

cache_kind_convert!(
    cache_defect_build,
    cache_defect_convert,
    domain::CacheDefectKind,
    contract::CacheDefectKind,
    CacheDefectContainer,
    CacheDefectTruncation,
    CacheDefectTransport,
    CacheDefectMetadata,
    CacheDefectIndex,
    CacheDefectFraming,
    CacheDefectConfiguration,
    CacheDefectTiming,
    CacheSecondaryDefect,
    CacheSliceDefect,
    CacheCodedDefect,
);
cache_kind_convert!(
    cache_salvage_build,
    cache_salvage_convert,
    domain::CacheSalvageForm,
    contract::CacheSalvageForm,
    CacheSalvageReunion,
    CacheSalvageSeparation,
);
cache_kind_convert!(
    cache_basis_build,
    cache_basis_convert,
    domain::CacheSalvageBasis,
    contract::CacheSalvageBasis,
    CacheSalvageSource,
    CacheRepairedBasis,
);
cache_form_convert!(
    pub(super) cache_stamp_convert, cache_stamp_build,
    domain::CacheStamp, contract::CacheStamp,
    copy: [cache_stamp_size, cache_stamp_time, cache_stamp_duration],
    clone: [cache_stamp_path]
);
cache_form_convert!(
    pub(super) cache_bundle_build, cache_bundle_convert,
    domain::CacheBundle, contract::CacheBundle,
    copy: [cache_bundle_grid],
    clone: [cache_bundle_anchor, cache_bundle_span]
);
cache_form_convert!(
    pub(super) cache_peak_build, cache_peak_convert,
    domain::CachePeak, contract::CachePeak,
    copy: [cache_peak_millisecond],
    clone: [cache_peak_value]
);

pub(super) fn cache_failure_convert(cache_failure: domain::CacheFailure) -> contract::CacheFailure {
    match cache_failure {
        domain::CacheFailure::CachePathFailure(cache_error) => {
            contract::CacheFailure::CachePathFailure(cache_error)
        }
        domain::CacheFailure::CacheInvalidFailure => contract::CacheFailure::CacheInvalidFailure,
        domain::CacheFailure::CacheCorruptFailure => contract::CacheFailure::CacheCorruptFailure,
        domain::CacheFailure::CacheStorageFailure(cache_error) => {
            contract::CacheFailure::CacheStorageFailure(cache_error)
        }
    }
}

pub(super) fn cache_plan_build(cache_plan: domain::CachePlan) -> contract::CachePlan {
    let cache_salvage = cache_plan.cache_plan_salvage;
    contract::CachePlan {
        cache_plan_entry: cache_plan
            .cache_plan_entry
            .into_iter()
            .map(|cache_entry| contract::CachePlanEntry {
                cache_plan_kind: cache_defect_build(cache_entry.cache_plan_kind),
                cache_plan_repair: cache_entry.cache_plan_repair,
                cache_plan_persistence: cache_entry.cache_plan_persistence,
            })
            .collect(),
        cache_plan_salvage: contract::CachePlanSalvage {
            cache_plan_activity: cache_salvage.cache_plan_activity,
            cache_plan_persistence: cache_salvage.cache_plan_persistence,
            cache_plan_form: cache_salvage_build(cache_salvage.cache_plan_form),
            cache_plan_basis: cache_basis_build(cache_salvage.cache_plan_basis),
        },
    }
}

pub(super) fn cache_plan_convert(cache_plan: &contract::CachePlan) -> domain::CachePlan {
    let cache_salvage = cache_plan.cache_plan_salvage;
    domain::CachePlan {
        cache_plan_entry: cache_plan
            .cache_plan_entry
            .iter()
            .map(|cache_entry| domain::CachePlanEntry {
                cache_plan_kind: cache_defect_convert(cache_entry.cache_plan_kind),
                cache_plan_repair: cache_entry.cache_plan_repair,
                cache_plan_persistence: cache_entry.cache_plan_persistence,
            })
            .collect(),
        cache_plan_salvage: domain::CachePlanSalvage {
            cache_plan_activity: cache_salvage.cache_plan_activity,
            cache_plan_persistence: cache_salvage.cache_plan_persistence,
            cache_plan_form: cache_salvage_convert(cache_salvage.cache_plan_form),
            cache_plan_basis: cache_basis_convert(cache_salvage.cache_plan_basis),
        },
    }
}
