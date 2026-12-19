use alloc::{
    collections::{BTreeMap, BTreeSet},
    string::String,
};

#[derive(Debug, Eq, PartialEq)]
pub enum CalligrapherRefusal {
    CalligrapherRefusalCeiling,
    CalligrapherRefusalToken,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum NomenclatorPolicy {
    NomenclatorPolicyOutput,
    NomenclatorPolicySequence,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct NomenclatorTarget<'target> {
    pub nomenclator_target_folder: &'target str,
    pub nomenclator_target_base: &'target str,
    pub nomenclator_target_extension: &'target str,
    pub nomenclator_target_policy: NomenclatorPolicy,
    pub nomenclator_target_suffix: &'target str,
    pub nomenclator_target_paths: &'target BTreeSet<String>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct NomenclatorResolution {
    pub nomenclator_resolution_output: String,
    pub nomenclator_resolution_key: Option<String>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum NomenclatorTargetRefusal {
    NomenclatorTargetOutput,
    NomenclatorTargetCeiling,
    NomenclatorTargetFolder,
    NomenclatorTargetLeaf,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum NomenclatorLocation {
    NomenclatorLocationSource,
    NomenclatorLocationSubfolder,
    NomenclatorLocationSibling,
    NomenclatorLocationCustom,
}

#[allow(clippy::enum_variant_names)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum NomenclatorBinary {
    NomenclatorBinaryEncoder,
    NomenclatorBinaryProbe,
}

pub trait NomenclatorPathPort: Send + Sync {
    fn nomenclator_path_read(
        &self,
        nomenclator_folder: &str,
        nomenclator_leaf: &str,
    ) -> Result<(String, String), NomenclatorTargetRefusal>;

    fn nomenclator_path_split<'path>(
        &self,
        nomenclator_path: &'path str,
    ) -> Option<(&'path str, &'path str)>;

    fn nomenclator_folder_resolve(
        &self,
        nomenclator_source: &str,
        nomenclator_location: NomenclatorLocation,
        nomenclator_folder: &str,
    ) -> Result<String, NomenclatorTargetRefusal>;

    fn nomenclator_key_read(&self, nomenclator_path: &str) -> String;

    fn nomenclator_binary_resolve(
        &self,
        nomenclator_folder: &str,
        nomenclator_binary: NomenclatorBinary,
    ) -> Option<String>;
}

pub struct NomenclatorPattern<'target> {
    pub nomenclator_pattern: &'target str,
    pub nomenclator_source: &'target str,
    pub nomenclator_number: Option<usize>,
    pub nomenclator_prefix: &'target str,
    pub nomenclator_suffix: &'target str,
    pub nomenclator_name: &'target str,
    pub nomenclator_origin: Option<u128>,
    pub nomenclator_end: Option<u128>,
    pub nomenclator_ticks: i64,
}

pub trait NomenclatorContract {
    fn nomenclator_span_read(
        nomenclator_pattern: &str,
    ) -> Option<(&str, &'static str, Option<u32>)>;

    fn nomenclator_token_format(
        nomenclator_token: &str,
        nomenclator_count: Option<u32>,
    ) -> Option<String>;

    fn nomenclator_pattern_format(
        nomenclator_pattern: &NomenclatorPattern<'_>,
    ) -> Result<String, CalligrapherRefusal>;

    fn nomenclator_target_resolve(
        nomenclator_target: &NomenclatorTarget<'_>,
        nomenclator_path_port: &dyn NomenclatorPathPort,
    ) -> Result<NomenclatorResolution, NomenclatorTargetRefusal>;

    fn nomenclator_sequence_resolve(
        nomenclator_target: &NomenclatorTarget<'_>,
        nomenclator_path_port: &dyn NomenclatorPathPort,
        nomenclator_sequence: &mut BTreeMap<String, usize>,
    ) -> Result<NomenclatorResolution, NomenclatorTargetRefusal>;

    fn nomenclator_source_check(
        nomenclator_output: &str,
        nomenclator_sources: &[String],
        nomenclator_path_port: &dyn NomenclatorPathPort,
    ) -> Result<bool, NomenclatorTargetRefusal>;

    fn nomenclator_staging_format(
        nomenclator_folder: &str,
        nomenclator_work: &[u8; 16],
        nomenclator_extension: &str,
        nomenclator_attempt: usize,
        nomenclator_path_port: &dyn NomenclatorPathPort,
    ) -> Result<String, NomenclatorTargetRefusal>;

    fn nomenclator_label_claim(
        nomenclator_base: &str,
        nomenclator_occupants: &[String],
        nomenclator_separator: char,
    ) -> Result<String, NomenclatorTargetRefusal>;

    fn nomenclator_stem_split(nomenclator_leaf: &str) -> (&str, &str);

    fn nomenclator_extension_normalize(nomenclator_extension: &str) -> &str;
}
