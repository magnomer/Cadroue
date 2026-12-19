use alloc::{string::String, sync::Arc, vec::Vec};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CacheCategory {
    CacheCategoryFinding,
    CacheCategoryPlan,
    CacheCategoryAnchor,
    CacheCategoryPeak,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CacheSignature {
    pub cache_signature_path: String,
    pub cache_signature_size: u64,
    pub cache_signature_time: i64,
    pub cache_signature_duration: u64,
}

pub trait CacheWorldPort: Send + Sync {
    fn cache_stamp_read(
        &self,
        cache_path: &str,
        cache_duration: u64,
    ) -> Result<CacheSignature, String>;

    fn cache_entry_read(
        &self,
        cache_category: CacheCategory,
        cache_signature: &CacheSignature,
    ) -> Result<Option<Vec<u8>>, String>;

    fn cache_entry_save(
        &self,
        cache_category: CacheCategory,
        cache_signature: &CacheSignature,
        cache_payload: &[u8],
    ) -> Result<bool, String>;

    fn cache_chain_read(&self, cache_batch: [u8; 16]) -> Result<Option<Vec<u8>>, String>;

    fn cache_chain_save(&self, cache_batch: [u8; 16], cache_content: &str) -> Result<(), String>;

    fn cache_chain_delete(&self, cache_batch: [u8; 16]) -> Result<(), String>;
}

pub trait CacheContract: Sized {
    fn cache_entrance_create(cache_world: Arc<dyn CacheWorldPort>) -> Self;
}
