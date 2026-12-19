use alloc::string::String;

#[allow(clippy::enum_variant_names)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum WayfinderBinary {
    WayfinderBinaryEncoder,
    WayfinderBinaryProbe,
}

pub trait WayfinderContract {
    fn wayfinder_leaf_read<'path>(&self, wayfinder_path: &'path str) -> &'path str;

    fn wayfinder_stem_read(&self, wayfinder_path: &str) -> String;

    fn wayfinder_extension_read(&self, wayfinder_path: &str) -> Option<String>;

    fn wayfinder_key_read(&self, wayfinder_path: &str) -> String;

    fn wayfinder_binary_resolve(
        &self,
        wayfinder_folder: &str,
        wayfinder_binary: WayfinderBinary,
    ) -> Option<String>;
}
