pub mod contract;

use alloc::{string::String, sync::Arc};

use cadroue_domain::mintage::contract::MintagePort;

use crate::mintage::contract::{MintageContract, MintageWorldPort};

pub struct MintageEntrance {
    mintage_entrance_world: Arc<dyn MintageWorldPort>,
}

impl MintageContract for MintageEntrance {
    fn mintage_entrance_create(mintage_world: Arc<dyn MintageWorldPort>) -> Self {
        MintageEntrance {
            mintage_entrance_world: mintage_world,
        }
    }
}

impl MintagePort for MintageEntrance {
    fn mintage_id_create(&self) -> Result<[u8; 16], String> {
        let mut mintage_bytes = self.mintage_entrance_world.mintage_bytes_read()?;
        let [.., mintage_version, _, mintage_variant, _, _, _, _, _, _, _] = &mut mintage_bytes;
        *mintage_version = (*mintage_version & 0x0F) | 0x40;
        *mintage_variant = (*mintage_variant & 0x3F) | 0x80;
        Ok(mintage_bytes)
    }
}
