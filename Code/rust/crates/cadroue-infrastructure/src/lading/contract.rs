use alloc::{string::String, sync::Arc, vec::Vec};

pub trait LadingWorldPort: Send + Sync {
    fn lading_folder_read(&self, lading_path_list: &[String]) -> Vec<String>;
}

pub trait LadingContract: Sized {
    fn lading_entrance_create(lading_world: Arc<dyn LadingWorldPort>) -> Self;
}
