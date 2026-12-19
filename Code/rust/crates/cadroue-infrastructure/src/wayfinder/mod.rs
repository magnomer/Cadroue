pub mod contract;

use alloc::string::String;
use alloc::sync::Arc;

use cadroue_domain::nomenclator::contract::{
    NomenclatorBinary, NomenclatorLocation, NomenclatorPathPort, NomenclatorTargetRefusal,
};

use crate::wayfinder::contract::WayfinderContract;
use crate::wayfinder::contract::wayfinder_path::{
    WayfinderDestinationRefusal, WayfinderGrammarPort, WayfinderLocation,
};

pub struct WayfinderEntrance {
    wayfinder_entrance_grammar: Arc<dyn WayfinderGrammarPort>,
}

impl WayfinderContract for WayfinderEntrance {
    fn wayfinder_entrance_create(wayfinder_grammar: Arc<dyn WayfinderGrammarPort>) -> Self {
        WayfinderEntrance {
            wayfinder_entrance_grammar: wayfinder_grammar,
        }
    }
}

impl NomenclatorPathPort for WayfinderEntrance {
    fn nomenclator_path_read(
        &self,
        nomenclator_folder: &str,
        nomenclator_leaf: &str,
    ) -> Result<(String, String), NomenclatorTargetRefusal> {
        self.wayfinder_entrance_grammar
            .wayfinder_destination_read(nomenclator_folder, nomenclator_leaf)
            .map_err(wayfinder_refusal_convert)
    }

    fn nomenclator_path_split<'path>(
        &self,
        nomenclator_path: &'path str,
    ) -> Option<(&'path str, &'path str)> {
        self.wayfinder_entrance_grammar
            .wayfinder_destination_split(nomenclator_path)
    }

    fn nomenclator_folder_resolve(
        &self,
        nomenclator_source: &str,
        nomenclator_location: NomenclatorLocation,
        nomenclator_folder: &str,
    ) -> Result<String, NomenclatorTargetRefusal> {
        let wayfinder_location = match nomenclator_location {
            NomenclatorLocation::NomenclatorLocationSource => {
                WayfinderLocation::WayfinderLocationSource
            }
            NomenclatorLocation::NomenclatorLocationSubfolder => {
                WayfinderLocation::WayfinderLocationSubfolder
            }
            NomenclatorLocation::NomenclatorLocationSibling => {
                WayfinderLocation::WayfinderLocationSibling
            }
            NomenclatorLocation::NomenclatorLocationCustom => {
                WayfinderLocation::WayfinderLocationCustom
            }
        };
        self.wayfinder_entrance_grammar
            .wayfinder_folder_resolve(nomenclator_source, wayfinder_location, nomenclator_folder)
            .map_err(wayfinder_refusal_convert)
    }

    fn nomenclator_key_read(&self, nomenclator_path: &str) -> String {
        self.wayfinder_entrance_grammar
            .wayfinder_key_read(nomenclator_path)
    }

    fn nomenclator_binary_resolve(
        &self,
        nomenclator_folder: &str,
        nomenclator_binary: NomenclatorBinary,
    ) -> Option<String> {
        let wayfinder_folder = nomenclator_folder.trim();
        let wayfinder_stem = match nomenclator_binary {
            NomenclatorBinary::NomenclatorBinaryEncoder => "ffmpeg",
            NomenclatorBinary::NomenclatorBinaryProbe => "ffprobe",
        };
        let wayfinder_binary = self
            .wayfinder_entrance_grammar
            .wayfinder_binary_format(wayfinder_stem);
        if wayfinder_folder.is_empty() {
            return Some(wayfinder_binary);
        }
        Some(
            self.wayfinder_entrance_grammar
                .wayfinder_child_read(wayfinder_folder, &wayfinder_binary),
        )
    }
}

fn wayfinder_refusal_convert(
    wayfinder_refusal: WayfinderDestinationRefusal,
) -> NomenclatorTargetRefusal {
    match wayfinder_refusal {
        WayfinderDestinationRefusal::WayfinderDestinationCeiling => {
            NomenclatorTargetRefusal::NomenclatorTargetCeiling
        }
        WayfinderDestinationRefusal::WayfinderDestinationFolder => {
            NomenclatorTargetRefusal::NomenclatorTargetFolder
        }
        WayfinderDestinationRefusal::WayfinderDestinationLeaf => {
            NomenclatorTargetRefusal::NomenclatorTargetLeaf
        }
    }
}
