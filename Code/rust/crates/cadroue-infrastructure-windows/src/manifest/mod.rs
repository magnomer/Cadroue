use std::path::Path;

use cadroue_infrastructure::manifest::contract::ManifestBundlePort;

pub struct ManifestEntrance;

impl ManifestBundlePort for ManifestEntrance {
    fn manifest_bundle_read(&self) -> Option<String> {
        std::env::current_exe().ok().and_then(|manifest_path| {
            manifest_path
                .parent()
                .map(|manifest_folder| manifest_folder.to_string_lossy().into_owned())
        })
    }

    fn manifest_file_check(&self, manifest_path: &str) -> Option<String> {
        let manifest_executable = if Path::new(manifest_path)
            .extension()
            .is_some_and(|manifest_extension| manifest_extension.eq_ignore_ascii_case("exe"))
        {
            String::from(manifest_path)
        } else {
            format!("{manifest_path}.exe")
        };
        Path::new(&manifest_executable)
            .is_file()
            .then_some(manifest_executable)
    }
}
