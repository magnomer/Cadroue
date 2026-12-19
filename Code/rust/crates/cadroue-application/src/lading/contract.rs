use alloc::{string::String, vec::Vec};

pub trait LadingContract {
    fn lading_folder_read(&self, lading_path_list: &[String]) -> Vec<String>;
}
