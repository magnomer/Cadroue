use cadroue_infrastructure::wayfinder::contract::wayfinder_path::{
    WayfinderDestinationRefusal, WayfinderGrammarPort, WayfinderLocation,
};

mod grammar;
mod prefix;

pub struct WayfinderEntrance;

impl WayfinderGrammarPort for WayfinderEntrance {
    fn wayfinder_child_read(&self, wayfinder_folder: &str, wayfinder_name: &str) -> String {
        grammar::wayfinder_child_read(wayfinder_folder, wayfinder_name)
    }

    fn wayfinder_key_read(&self, wayfinder_path: &str) -> String {
        grammar::wayfinder_key_read(wayfinder_path)
    }

    fn wayfinder_destination_split<'path>(
        &self,
        wayfinder_path: &'path str,
    ) -> Option<(&'path str, &'path str)> {
        grammar::wayfinder_destination_split(wayfinder_path)
    }

    fn wayfinder_destination_read(
        &self,
        wayfinder_folder: &str,
        wayfinder_leaf: &str,
    ) -> Result<(String, String), WayfinderDestinationRefusal> {
        grammar::wayfinder_destination_read(wayfinder_folder, wayfinder_leaf)
    }

    fn wayfinder_folder_resolve(
        &self,
        wayfinder_source: &str,
        wayfinder_location: WayfinderLocation,
        wayfinder_folder: &str,
    ) -> Result<String, WayfinderDestinationRefusal> {
        grammar::wayfinder_folder_resolve(wayfinder_source, wayfinder_location, wayfinder_folder)
    }

    fn wayfinder_binary_format(&self, wayfinder_name: &str) -> String {
        grammar::wayfinder_binary_format(wayfinder_name)
    }
}
