mod chain;
pub mod contract;
mod conversion;

use alloc::{string::String, sync::Arc};

use cadroue_domain::supply::DomainSupply;

use self::contract::{
    CacheBundle, CacheChain, CacheContract, CacheFailure, CachePeak, CachePlan, CacheStamp,
};

#[derive(Clone)]
pub struct CacheEntrance {
    cache_entrance_supply: Arc<DomainSupply>,
}

impl CacheEntrance {
    pub(crate) fn cache_entrance_create(domain_supply: Arc<DomainSupply>) -> Self {
        CacheEntrance {
            cache_entrance_supply: domain_supply,
        }
    }
}

macro_rules! cache_store_run {
    (@read $cache_method:ident, $cache_type:ty, $cache_build:path) => {
        fn $cache_method(
            &self,
            cache_stamp: &CacheStamp,
        ) -> Result<Option<$cache_type>, CacheFailure> {
            let domain_stamp = conversion::cache_stamp_build(cache_stamp);
            self.cache_entrance_supply
                .cache_store_port
                .$cache_method(&domain_stamp)
                .map(|cache_item| cache_item.map($cache_build))
                .map_err(conversion::cache_failure_convert)
        }
    };
    (@save $cache_method:ident, $cache_type:ty, $cache_convert:path) => {
        fn $cache_method(
            &self,
            cache_stamp: &CacheStamp,
            cache_item: &$cache_type,
        ) -> Result<(), CacheFailure> {
            let domain_stamp = conversion::cache_stamp_build(cache_stamp);
            let domain_item = $cache_convert(cache_item);
            self.cache_entrance_supply
                .cache_store_port
                .$cache_method(&domain_stamp, &domain_item)
                .map_err(conversion::cache_failure_convert)
        }
    };
}

impl CacheContract for CacheEntrance {
    fn cache_stamp_read(
        &self,
        cache_path: &str,
        cache_duration: u64,
    ) -> Result<CacheStamp, String> {
        self.cache_entrance_supply
            .cache_store_port
            .cache_stamp_read(cache_path, cache_duration)
            .map(conversion::cache_stamp_convert)
    }

    cache_store_run!(@read cache_plan_read, CachePlan, conversion::cache_plan_build);
    cache_store_run!(@save cache_plan_save, CachePlan, conversion::cache_plan_convert);
    cache_store_run!(@read cache_bundle_read, CacheBundle, conversion::cache_bundle_build);
    cache_store_run!(@save cache_bundle_save, CacheBundle, conversion::cache_bundle_convert);
    cache_store_run!(@read cache_peak_read, CachePeak, conversion::cache_peak_build);
    cache_store_run!(@save cache_peak_save, CachePeak, conversion::cache_peak_convert);

    fn cache_chain_read(&self, cache_batch: [u8; 16]) -> Result<Option<CacheChain>, CacheFailure> {
        self.cache_entrance_supply
            .cache_store_port
            .cache_chain_read(cache_batch)
            .map(|cache_chain| cache_chain.map(chain::cache_chain_build))
            .map_err(conversion::cache_failure_convert)
    }

    fn cache_chain_save(&self, cache_chain: &CacheChain) -> Result<(), CacheFailure> {
        let domain_chain = chain::cache_chain_convert(cache_chain);
        self.cache_entrance_supply
            .cache_store_port
            .cache_chain_save(&domain_chain)
            .map_err(conversion::cache_failure_convert)
    }

    fn cache_chain_delete(&self, cache_batch: [u8; 16]) -> Result<(), CacheFailure> {
        self.cache_entrance_supply
            .cache_store_port
            .cache_chain_delete(cache_batch)
            .map_err(conversion::cache_failure_convert)
    }
}
