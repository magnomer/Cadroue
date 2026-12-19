mod chain;
mod codec;
pub mod contract;

use alloc::{string::String, sync::Arc, vec::Vec};

use cadroue_domain::cache::contract::{
    CacheBundle, CacheChain, CacheContract as _, CacheFailure, CacheKind, CachePeak, CachePlan,
    CacheStamp, CacheStorePort,
};

use crate::cache::contract::{CacheCategory, CacheContract, CacheSignature, CacheWorldPort};

pub struct CacheEntrance {
    cache_entrance_world: Arc<dyn CacheWorldPort>,
}

impl CacheContract for CacheEntrance {
    fn cache_entrance_create(cache_world: Arc<dyn CacheWorldPort>) -> Self {
        CacheEntrance {
            cache_entrance_world: cache_world,
        }
    }
}

impl CacheEntrance {
    fn cache_record_load<Record>(
        &self,
        cache_category: CacheCategory,
        cache_stamp: &CacheStamp,
        cache_reader: fn(&[u8]) -> Result<Record, CacheFailure>,
    ) -> Result<Option<Record>, CacheFailure> {
        cadroue_domain::cache::CacheEntrance::cache_path_check(&cache_stamp.cache_stamp_path)?;
        let cache_signature = cache_signature_convert(cache_stamp);
        let cache_bytes = self
            .cache_entrance_world
            .cache_entry_read(cache_category, &cache_signature)
            .map_err(CacheFailure::CacheStorageFailure)?;
        cache_bytes.as_deref().map(cache_reader).transpose()
    }

    fn cache_record_save(
        &self,
        cache_category: CacheCategory,
        cache_stamp: &CacheStamp,
        cache_bytes: &[u8],
    ) -> Result<(), CacheFailure> {
        let cache_signature = cache_signature_convert(cache_stamp);
        self.cache_entrance_world
            .cache_entry_save(cache_category, &cache_signature, cache_bytes)
            .map(|_| ())
            .map_err(CacheFailure::CacheStorageFailure)
    }
}

impl CacheStorePort for CacheEntrance {
    fn cache_stamp_read(
        &self,
        cache_path: &str,
        cache_duration: u64,
    ) -> Result<CacheStamp, String> {
        cadroue_domain::cache::CacheEntrance::cache_path_check(cache_path)
            .map_err(|_| String::from("cache path is invalid"))?;
        self.cache_entrance_world
            .cache_stamp_read(cache_path, cache_duration)
            .map(cache_stamp_convert)
    }

    fn cache_entry_read(
        &self,
        cache_kind: CacheKind,
        cache_stamp: &CacheStamp,
    ) -> Result<Option<Vec<u8>>, String> {
        let cache_signature = cache_signature_prepare(cache_stamp)?;
        self.cache_entrance_world
            .cache_entry_read(cache_category_convert(cache_kind), &cache_signature)
    }

    fn cache_entry_save(
        &self,
        cache_kind: CacheKind,
        cache_stamp: &CacheStamp,
        cache_payload: &[u8],
    ) -> Result<bool, String> {
        let cache_signature = cache_signature_prepare(cache_stamp)?;
        self.cache_entrance_world.cache_entry_save(
            cache_category_convert(cache_kind),
            &cache_signature,
            cache_payload,
        )
    }

    fn cache_plan_read(&self, cache_stamp: &CacheStamp) -> Result<Option<CachePlan>, CacheFailure> {
        self.cache_record_load(
            CacheCategory::CacheCategoryPlan,
            cache_stamp,
            codec::cache_plan_parse,
        )
    }

    fn cache_plan_save(
        &self,
        cache_stamp: &CacheStamp,
        cache_plan: &CachePlan,
    ) -> Result<(), CacheFailure> {
        cadroue_domain::cache::CacheEntrance::cache_path_check(&cache_stamp.cache_stamp_path)?;
        let cache_bytes = codec::cache_plan_format(cache_plan)?;
        self.cache_record_save(CacheCategory::CacheCategoryPlan, cache_stamp, &cache_bytes)
    }

    fn cache_bundle_read(
        &self,
        cache_stamp: &CacheStamp,
    ) -> Result<Option<CacheBundle>, CacheFailure> {
        self.cache_record_load(
            CacheCategory::CacheCategoryAnchor,
            cache_stamp,
            codec::cache_bundle_parse,
        )
    }

    fn cache_bundle_save(
        &self,
        cache_stamp: &CacheStamp,
        cache_bundle: &CacheBundle,
    ) -> Result<(), CacheFailure> {
        cadroue_domain::cache::CacheEntrance::cache_path_check(&cache_stamp.cache_stamp_path)?;
        let cache_bytes = codec::cache_bundle_format(cache_bundle)?;
        self.cache_record_save(
            CacheCategory::CacheCategoryAnchor,
            cache_stamp,
            &cache_bytes,
        )
    }

    fn cache_peak_read(&self, cache_stamp: &CacheStamp) -> Result<Option<CachePeak>, CacheFailure> {
        self.cache_record_load(
            CacheCategory::CacheCategoryPeak,
            cache_stamp,
            codec::cache_peak_parse,
        )
    }

    fn cache_peak_save(
        &self,
        cache_stamp: &CacheStamp,
        cache_peak: &CachePeak,
    ) -> Result<(), CacheFailure> {
        cadroue_domain::cache::CacheEntrance::cache_path_check(&cache_stamp.cache_stamp_path)?;
        let cache_bytes = codec::cache_peak_format(cache_peak)?;
        self.cache_record_save(CacheCategory::CacheCategoryPeak, cache_stamp, &cache_bytes)
    }

    fn cache_chain_read(&self, cache_batch: [u8; 16]) -> Result<Option<CacheChain>, CacheFailure> {
        let cache_content = self
            .cache_entrance_world
            .cache_chain_read(cache_batch)
            .map_err(CacheFailure::CacheStorageFailure)?;
        cache_content
            .as_deref()
            .map(chain::cache_chain_parse)
            .transpose()
    }

    fn cache_chain_save(&self, cache_chain: &CacheChain) -> Result<(), CacheFailure> {
        let cache_content = chain::cache_chain_format(cache_chain)?;
        self.cache_entrance_world
            .cache_chain_save(cache_chain.cache_chain_batch, &cache_content)
            .map_err(CacheFailure::CacheStorageFailure)
    }

    fn cache_chain_delete(&self, cache_batch: [u8; 16]) -> Result<(), CacheFailure> {
        self.cache_entrance_world
            .cache_chain_delete(cache_batch)
            .map_err(CacheFailure::CacheStorageFailure)
    }
}

fn cache_signature_prepare(cache_stamp: &CacheStamp) -> Result<CacheSignature, String> {
    if !cadroue_domain::cache::CacheEntrance::cache_stamp_check(cache_stamp) {
        return Err(String::from("cache stamp path is invalid"));
    }
    Ok(cache_signature_convert(cache_stamp))
}

fn cache_category_convert(cache_kind: CacheKind) -> CacheCategory {
    match cache_kind {
        CacheKind::CacheKindFinding => CacheCategory::CacheCategoryFinding,
    }
}

fn cache_signature_convert(cache_stamp: &CacheStamp) -> CacheSignature {
    CacheSignature {
        cache_signature_path: cache_stamp.cache_stamp_path.clone(),
        cache_signature_size: cache_stamp.cache_stamp_size,
        cache_signature_time: cache_stamp.cache_stamp_time,
        cache_signature_duration: cache_stamp.cache_stamp_duration,
    }
}

fn cache_stamp_convert(cache_signature: CacheSignature) -> CacheStamp {
    CacheStamp {
        cache_stamp_path: cache_signature.cache_signature_path,
        cache_stamp_size: cache_signature.cache_signature_size,
        cache_stamp_time: cache_signature.cache_signature_time,
        cache_stamp_duration: cache_signature.cache_signature_duration,
    }
}
