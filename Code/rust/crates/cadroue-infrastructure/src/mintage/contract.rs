use alloc::{string::String, sync::Arc};

pub trait MintageWorldPort: Send + Sync {
    fn mintage_bytes_read(&self) -> Result<[u8; 16], String>;
}

pub trait MintageContract: Sized {
    fn mintage_entrance_create(mintage_world: Arc<dyn MintageWorldPort>) -> Self;
}
