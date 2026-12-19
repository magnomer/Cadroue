use alloc::{string::String, sync::Arc};

use crate::courier::contract::CourierExecutablePort;
use crate::wayfinder::contract::wayfinder_path::WayfinderGrammarPort;

pub trait ManifestBundlePort: Send + Sync {
    fn manifest_bundle_read(&self) -> Option<String>;

    fn manifest_file_check(&self, manifest_path: &str) -> Option<String>;
}

pub struct ManifestContext {
    pub manifest_context_runner: Arc<dyn CourierExecutablePort>,
    pub manifest_context_folder: Arc<dyn ManifestBundlePort>,
    pub manifest_context_path: Arc<dyn WayfinderGrammarPort>,
}

pub trait ManifestContract: Sized {
    fn manifest_entrance_create(manifest_context: ManifestContext) -> Self;
}
