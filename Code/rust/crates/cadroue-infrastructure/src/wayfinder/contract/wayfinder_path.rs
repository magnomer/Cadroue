use alloc::string::String;

pub const WAYFINDER_PATH_CEILING: usize = 1_048_576;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum WayfinderDestinationRefusal {
    WayfinderDestinationCeiling,
    WayfinderDestinationFolder,
    WayfinderDestinationLeaf,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum WayfinderLocation {
    WayfinderLocationSource,
    WayfinderLocationSubfolder,
    WayfinderLocationSibling,
    WayfinderLocationCustom,
}

pub trait WayfinderGrammarPort: Send + Sync {
    fn wayfinder_child_read(&self, wayfinder_folder: &str, wayfinder_name: &str) -> String;

    fn wayfinder_key_read(&self, wayfinder_path: &str) -> String;

    fn wayfinder_destination_split<'path>(
        &self,
        wayfinder_path: &'path str,
    ) -> Option<(&'path str, &'path str)>;

    fn wayfinder_destination_read(
        &self,
        wayfinder_folder: &str,
        wayfinder_leaf: &str,
    ) -> Result<(String, String), WayfinderDestinationRefusal>;

    fn wayfinder_folder_resolve(
        &self,
        wayfinder_source: &str,
        wayfinder_location: WayfinderLocation,
        wayfinder_folder: &str,
    ) -> Result<String, WayfinderDestinationRefusal>;

    fn wayfinder_binary_format(&self, wayfinder_name: &str) -> String;
}
