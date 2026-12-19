use alloc::string::String;

pub trait MintageContract {
    fn mintage_id_create(&self) -> Result<[u8; 16], String>;
}
