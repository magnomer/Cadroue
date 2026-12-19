use alloc::string::String;

pub trait MintagePort: Send + Sync {
    fn mintage_id_create(&self) -> Result<[u8; 16], String>;
}

pub trait MintageContract {}
