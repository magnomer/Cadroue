pub mod contract;

use alloc::{string::String, sync::Arc};

use cadroue_domain::nomenclator::{
    NomenclatorEntrance as NomenclatorDomain,
    contract::{NomenclatorBinary, NomenclatorContract as _},
};
use cadroue_domain::supply::DomainSupply;

use self::contract::{WayfinderBinary, WayfinderContract};

#[derive(Clone)]
pub struct WayfinderEntrance {
    wayfinder_entrance_supply: Arc<DomainSupply>,
}

impl WayfinderEntrance {
    pub(crate) fn wayfinder_entrance_create(domain_supply: Arc<DomainSupply>) -> Self {
        WayfinderEntrance {
            wayfinder_entrance_supply: domain_supply,
        }
    }
}

impl WayfinderContract for WayfinderEntrance {
    fn wayfinder_leaf_read<'path>(&self, wayfinder_path: &'path str) -> &'path str {
        self.wayfinder_entrance_supply
            .nomenclator_path_port
            .nomenclator_path_split(wayfinder_path)
            .map_or(wayfinder_path, |(_, wayfinder_leaf)| wayfinder_leaf)
    }

    fn wayfinder_stem_read(&self, wayfinder_path: &str) -> String {
        let wayfinder_leaf = self.wayfinder_leaf_read(wayfinder_path);
        String::from(NomenclatorDomain::nomenclator_stem_split(wayfinder_leaf).0)
    }

    fn wayfinder_extension_read(&self, wayfinder_path: &str) -> Option<String> {
        let wayfinder_leaf = self.wayfinder_leaf_read(wayfinder_path);
        let wayfinder_extension = NomenclatorDomain::nomenclator_stem_split(wayfinder_leaf).1;
        (!wayfinder_extension.is_empty()).then(|| String::from(wayfinder_extension))
    }

    fn wayfinder_key_read(&self, wayfinder_path: &str) -> String {
        self.wayfinder_entrance_supply
            .nomenclator_path_port
            .nomenclator_key_read(wayfinder_path)
    }

    fn wayfinder_binary_resolve(
        &self,
        wayfinder_folder: &str,
        wayfinder_binary: WayfinderBinary,
    ) -> Option<String> {
        let nomenclator_binary = match wayfinder_binary {
            WayfinderBinary::WayfinderBinaryEncoder => NomenclatorBinary::NomenclatorBinaryEncoder,
            WayfinderBinary::WayfinderBinaryProbe => NomenclatorBinary::NomenclatorBinaryProbe,
        };
        self.wayfinder_entrance_supply
            .nomenclator_path_port
            .nomenclator_binary_resolve(wayfinder_folder, nomenclator_binary)
    }
}
