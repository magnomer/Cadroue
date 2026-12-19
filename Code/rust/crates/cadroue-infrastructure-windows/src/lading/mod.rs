use std::fs;
use std::path::PathBuf;

use cadroue_infrastructure::lading::contract::LadingWorldPort;

pub struct LadingEntrance;

impl LadingWorldPort for LadingEntrance {
    fn lading_folder_read(&self, lading_path_list: &[String]) -> Vec<String> {
        let mut lading_output = Vec::new();
        let mut lading_stack: Vec<PathBuf> = lading_path_list
            .iter()
            .filter(|lading_entry| !lading_entry.trim().is_empty())
            .map(PathBuf::from)
            .collect();
        while let Some(lading_current) = lading_stack.pop() {
            let Ok(lading_metadata) = fs::metadata(&lading_current) else {
                continue;
            };
            if lading_metadata.is_file() {
                if let Some(lading_path) = lading_current.to_str() {
                    lading_output.push(lading_path.to_owned());
                }
                continue;
            }
            if !lading_metadata.is_dir() {
                continue;
            }
            let Ok(lading_reader) = fs::read_dir(&lading_current) else {
                continue;
            };
            for lading_item in lading_reader.flatten() {
                lading_stack.push(lading_item.path());
            }
        }
        lading_output.sort();
        lading_output
    }
}
