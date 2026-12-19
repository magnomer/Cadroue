use alloc::{string::String, vec::Vec};

pub trait LadingFolderPort: Send + Sync {
    fn lading_folder_read(&self, lading_path_list: &[String]) -> Vec<String>;
}

pub trait LadingContract {
    fn lading_path_check(lading_path: &str) -> Result<(), String>;
}
