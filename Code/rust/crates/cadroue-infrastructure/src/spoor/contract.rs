use alloc::sync::Arc;

use cadroue_domain::diary::contract::DiaryStorePort;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SpoorLevel {
    SpoorLevelInfo,
    SpoorLevelCaution,
    SpoorLevelFault,
}

pub trait SpoorWorldPort: Send + Sync {
    fn spoor_record(
        &self,
        spoor_level: SpoorLevel,
        spoor_summary: &str,
        spoor_detail: Option<&str>,
    );
}

pub trait SpoorContract: Sized {
    fn spoor_entrance_create(
        spoor_world: Arc<dyn SpoorWorldPort>,
        spoor_diary: Arc<dyn DiaryStorePort>,
    ) -> Self;
}
